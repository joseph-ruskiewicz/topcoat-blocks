const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const context = await browser.newContext(process.argv.includes("--mobile")
      ? { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }
      : {});
    const catalog = await context.newPage();
    const templates = process.argv.includes("--templates");
    await catalog.goto(base + (templates ? "/templates" : "/components"), { waitUntil: "domcontentloaded" });
    if (templates && new URL(catalog.url()).pathname === "/components") {
      assert.equal(await catalog.locator('a[href*="/templates"], [data-category="templates"]').count(), 0);
      for (const path of ["/templates/studio-ide", "/docs/templates", "/category/templates", "/#templates"]) {
        await catalog.goto(base + path);
        await catalog.waitForURL(base + "/components");
        await catalog.locator("#cards .sample").first().waitFor();
      }
      console.log("Template browsing is paused. All template routes tested returned to Components.");
      return;
    }
    const blocks = await catalog.evaluate(() => Object.keys(JSON.parse(document.getElementById("navigation-data").textContent).blockExamples));
    const routeFor = path => (blocks.includes(path.split("/")[0]) ? "/blocks/" : "/components/") + path;
    const routes = templates
      ? await catalog.locator("#cards .catalog-caption a:first-child").evaluateAll(links => links.map(a => a.pathname))
      : await catalog.evaluate(() => {
      const paths = new Set();
      for (const [lib, ids] of Object.entries(registry)) {
        for (const id of ids)
          paths.add(lib + "/" + (lib === "foundations" ? id.replace(/^foundation_/, "") : id));
      }
      for (const id of document.querySelector("#catalog").dataset.builtins.split(" "))
        if (id) paths.add("foundations/" + id);
      return [...paths];
    });
    if (templates) {
      const count = parseInt(await catalog.locator(".catalog-info h2").innerText(), 10);
      assert.equal(new Set(routes).size, count);
    }
    if (!templates && process.argv.includes("--tabs")) {
      for (const lib of new Set(routes.map(route => route.split("/")[0]))) {
        const response = await context.request.get(base + "/" + lib, { maxRedirects: 0 });
        assert.equal(response.status(), 307, lib);
        const target = response.headers().location;
        if (lib === "foundations") assert.equal(target, "/category/foundations");
        else assert(routes.some(route => route.startsWith(lib + "/") && target === routeFor(route) + "/preview"), target);
      }
    }
    await catalog.close();
    const queue = [...routes];
    const failures = [];
    const related = new Map();
    let views = 0;
    const tabs = process.argv.includes("--tabs");
    let languageViews = 0;
    async function checkTabs(page, path) {
      const [lib, id] = path.split("/");
      const reference = page.waitForResponse(base + "/modules/" + path + ".json");
      await page.goto(base + routeFor(path) + "/source", { waitUntil: "domcontentloaded" });
      const ref = await (await reference).json();
      const demo = page.locator("#reader .view-tabs .open-original");
      assert.equal(await demo.count(), 0, "Open demo visibility for " + path);
      const name = id === "prompt_file_upload" ? "file_upload" : id;
      const panel = tab => page.locator('#reader [data-view="' + tab + '"]');
      const snippets = tab => panel(tab).locator("[data-slot=code-block] code:visible");
      for (const tab of ["source", "usage", "api"]) {
        const link = page.locator('#reader .view-tabs a[href$="/' + tab + '"]');
        if (tab !== "source") await link.click();
        await snippets(tab).first().waitFor();
        assert.equal(await link.getAttribute("aria-current"), "page", tab);
        assert.equal(await page.locator("#reader .panels > :visible").count(), 1);
        const blocks = await snippets(tab).allTextContents();
        assert(blocks.every(s => s.trim()), tab + " empty code");
        if (lib === "graph" && tab !== "source") {
          assert.match(await panel(tab).innerText(), /data table automatically/, path);
          if (tab === "usage") {
            const examples = blocks.filter(block => block.includes("fn example("));
            assert(examples.length, path);
            for (const code of examples) {
              assert.match(code, /use crate::components::chart::/, path);
              assert.doesNotMatch(code, /\b(chart_table|topcoat_graph)\b/, path);
            }
          } else assert.match(await panel(tab).innerText(), /crate::components::chart::/, path);
        }
        assert.equal(await panel(tab).getByText("Retry", { exact: true }).count(), 0);
        if (tab === "source") {
          assert(blocks[0] === ref.source && ref.api.every(signature => blocks[0].includes(signature)), "Wrong Rust source");
          for (const button of await panel(tab).locator(".source-languages button").all()) {
            const label = await button.innerText();
            if (label === "Rust") continue;
            await button.click();
            const code = await snippets(tab).first().textContent();
            assert(code.trim() && code !== ref.source, "Missing " + label);
            languageViews++;
          }
        } else if (tab === "usage") {
          if (process.env.USAGE_DIR) {
            const rust = await snippets(tab).evaluateAll(nodes => nodes
              .filter(node => node.closest("[data-slot=code-block]").firstElementChild.firstElementChild.textContent === "rust")
              .map(node => node.textContent));
            assert(rust.length, "No Rust usage for " + path);
            require("node:fs").writeFileSync(
              require("node:path").join(process.env.USAGE_DIR, lib + "-" + id + ".json"), JSON.stringify(rust));
          }
          const examples = [ref.usage, ...(ref.usageExamples || []).map(([, code]) => code)];
          for (const code of examples)
            assert.doesNotMatch(code, /(?:^|\s)(?:autofocus|checked|disabled|hidden|inert|open|required)=""/m);
          // Foundations shares imports across variants. Other Rust examples stand alone.
          const scopes = lib === "foundations" ? [blocks.join("\n")] : blocks;
          for (const block of scopes) {
            const rust = block.replace(/"(?:\\[\s\S]|[^"\\])*"|\/\/[^\n]*/g, "");
            const imports = /^\s*use\s+[^;]+;/gm;
            const body = rust.replace(imports, "");
            for (const [statement] of rust.matchAll(imports)) {
              assert.doesNotMatch(statement, /\*/, "Wildcard import in " + path);
              for (const [name] of statement.trimStart().slice(3).matchAll(/\b\w+\b(?!\s*::)/g)) {
                assert.match(body, new RegExp("\\b" + name + "\\b"), "Unused import " + name + " in " + path);
              }
              assert.doesNotMatch(statement, /::\{\s*[\w:*]+(?:\{[^{}]+\})?\s*,?\s*\}/,
                "Redundant import braces in " + path + ": " + statement);
            }
          }
          const content = blocks.join("\n").toLowerCase();
          assert(content.includes(name) && /\w+\s*\(/.test(content), "Missing usage for " + name);

          const text = await panel(tab).innerText();
          const intro = await panel(tab).locator(":scope > h2:first-child + p").innerText();
          assert(intro.trim().length > 25, "Missing usage introduction for " + path);
          assert.doesNotMatch(intro, /^(Installation|Load crate|Keep the imports|undefined)/);
          assert.doesNotMatch(text, /Check the integration|^description: |^# topcoat-/m);
          if (ref.install) {
            assert(blocks.includes(ref.usage) && blocks.includes(ref.install), "Wrong guide for " + path);
          }
          if (lib === "foundations" && ref.examples?.length)
            assert.deepEqual(await panel(tab).locator("h3").allTextContents(), ref.examples.map(example => example[1]));
          if (path === "foundations/floating") assert.match(text, /topcoat-blocks add foundation_popover/);
          if (path === "checkout/checkout_review") assert.match(intro, /checkoutpreview/);
          assert.doesNotMatch(text, /Use conversation and message for history|Use bars for categories|Compose a report|Collaborate on a board|Review documents/);
          if (lib !== "foundations") {
            const commands = content.split("\n").filter(line => line.startsWith("topcoat-blocks add "));
            assert(commands.some(line => line.split(" ").includes(id)), "Missing install command for " + id);
            if (id !== "copy_button") assert.equal(commands.length, 1, "Unrelated install commands");
          }
          if (["graph", "prompt", "select"].includes(lib) || ref.componentsUsed) {
            assert(blocks.includes(ref.usage), "Missing component example");
            if (lib !== "select") assert.equal(ref.usageExamples.length + 1, ref.examples.length);
            for (const [title, code] of ref.usageExamples || [])
              assert(text.includes(title) && blocks.includes(code), "Missing example " + title);
          }
        } else {
          const api = panel(tab);
          const intro = await api.locator(":scope > h2 + p:not(.api-signature-help)").textContent();
          assert(intro.trim().length > 35, "Missing component API notes for " + path);
          assert.doesNotMatch(intro, /undefined|Arguments marked|Check the integration|`/);
          if (ref.apiNote) assert.equal(intro, ref.apiNote.replaceAll("`", ""));
          const help = await api.locator(".api-signature-help").allTextContents();
          assert.equal(help.join("").includes("#[default"), ref.api.some(fn => fn.includes("#[default")));
          assert.equal(help.join("").includes("view!"), ref.api.some(fn => fn.includes("cx: &Cx")));
          if (path === "foundations/tabs") assert.match(intro, /event\.target/);
          if (path === "tabs/tab_group") assert.match(intro, /event\.detail/);
          if (path === "checkout/checkout_review") assert.match(intro, /checkoutpreview/);
          const declarations = /^pub (?:async )?fn (\w+)/gm;
          const names = [...ref.source.matchAll(declarations)].map(match => match[1]);
          assert.deepEqual(blocks.map(block => block.match(/^pub (?:async )?fn (\w+)/)[1]), names,
            "API must list every public function in " + path);
          assert.deepEqual(blocks, ref.api);
          assert(blocks.every(s => /^pub (async )?fn /.test(s)), "Missing API signatures");
        }
        views++;
      }
    }
    async function checkPreview(page, path) {
      await page.goto(base + routeFor(path) + "/preview", { waitUntil: "domcontentloaded" });
      const panel = page.locator('#reader [data-view="preview"]');
      assert.equal(await page.getByRole("link", { name: "Open demo" }).count(), 0);
      const frame = panel.locator("iframe");
      await frame.waitFor();
      const nav = page.getByRole("navigation", {name:"See also"});
      await nav.waitFor();
      const links = await nav.getByRole("link").evaluateAll(nodes =>
        nodes.map(a => [a.textContent.trim(), a.getAttribute("href")]));
      const targets = new Set();
      for (const [label, href] of links) {
        assert(label && href, "Empty related link");
        const target = href.split("/").slice(2,4).join("/");
        assert.equal(href, routeFor(target) + "/preview");
        assert(routes.includes(target) && target !== path && !targets.has(target), href);
        targets.add(target);
      }
      assert(targets.size > 0);
      assert(await nav.evaluate(el => el.scrollWidth <= el.clientWidth + 1), "Related links overflow");
      related.set(path, targets);
      const doc = await (await frame.elementHandle()).contentFrame();
      await doc.locator("body > *:visible").first().waitFor();
      await doc.waitForLoadState("load");
      const picker = panel.locator('select[aria-label="Example"]');
      const keys = await picker.locator("option").evaluateAll(options => options.map(o => o.value));
      if (routeFor(path).startsWith("/blocks/")) {
        assert.equal(keys.length, 3, path);
        await panel.getByRole("navigation", {name:"Components used"}).getByRole("link").first().waitFor();
      }
      if (!keys.length) keys.push(null);
      for (const key of keys) {
        if (key) await picker.selectOption(key);
        const content = doc.locator(key ? "#" + key : "body");
        await content.waitFor();
        const rendered = await content.evaluate(root => {
          const text = root.innerText.trim();
          if (/^(Not Found|Error response|Internal Server Error|This reference couldn’t load)/i.test(text))
            return false;
          return [...root.querySelectorAll("*")].some(el => {
            const rect = el.getBoundingClientRect();
            return rect.width > 0 && rect.height > 0 && rect.top < innerHeight &&
              rect.bottom > 0 && rect.left < innerWidth && rect.right > 0 &&
              getComputedStyle(el).visibility === "visible";
          });
        });
        assert(rendered, "Blank preview " + (key || doc.url()));
        if (path.startsWith("graph/")) {
          const figures = await content.locator('[role="figure"]').all();
          assert(figures.length, key);
          for (const figure of figures) {
            const table = figure.locator("table.sr-only");
            const empty = await figure.locator('[data-chart="empty"]').count();
            if (empty && !(await table.count())) continue;
            assert.equal(await table.count(), 1, key);
            assert.equal(await table.locator("caption").textContent(), await figure.getAttribute("aria-label"), key);
            if (!empty) assert(await table.locator("tbody tr").count(), key);
          }
        }
        if (key === "sources_chips") {
          const favicon = content.locator("a img").first();
          await favicon.waitFor();
          await favicon.evaluate(img => img.decode());
        }
        if (["accordion-open", "reasoning_open", "sources_open", "tool_call_open"].includes(key)) {
          const details = content.locator("details").first();
          const expanded = () => details.evaluate(node => node.open);
          assert(await expanded(), key + " should start open");
          if (key === "accordion-open") assert.equal(await content.locator("details[open]").count(), 1);
          const trigger = details.locator("summary").first();
          await trigger.click();
          assert.equal(await expanded(), false, key + " should close");
          await trigger.click();
          assert(await expanded(), key + " should reopen");
        }
        if (key === "textarea-disabled") assert(await content.locator("textarea").isDisabled());
        if (key === "textarea-submit")
          assert(await content.locator("textarea").evaluate(el => el.required && el.validity.valueMissing));
        views++;
      }
      if (path === "grid/data_grid" || path === "calendar/date_range_picker") {
        const grid = path === "grid/data_grid";
        if (grid) await doc.locator('input[name=q]').fill("Atlas");
        else await doc.locator('button[name=preset]').first().click();
        await doc.waitForURL(url => url.searchParams.has(grid ? "q" : "preset"));
        assert.equal(new URL(doc.url()).searchParams.get("embed"), "1");
        await doc.locator("body.embed").waitFor();
        assert.equal(await doc.locator("body > header, main > article").count(), 0);
      }
    }
    let files = 0;
    async function checkTemplate(page, path) {
      const target = base + path;
      await page.goto(target + "/preview", { waitUntil: "domcontentloaded" });
      const frame = tab => page.locator('#reader [data-view="' + tab + '"] iframe');
      const switchTo = async tab => {
        const link = page.locator('#reader .view-tabs a[href$="/' + tab + '"]');
        await link.click();
        await frame(tab).waitFor();
        assert.equal(await link.getAttribute("aria-current"), "page");
        assert.equal(page.url(), target + "/" + tab);
      };
      const preview = frame("preview");
      await preview.waitFor();
      const demo = await preview.getAttribute("src");
      assert(demo);
      const app = page.frameLocator('#reader [data-view="preview"] iframe');
      await app.locator("body").filter({ hasText: /\S/ }).waitFor();
      const body = await app.locator("body").innerText();
      assert(body.trim().length > 30 && !/^(not found|error response|internal server error)/i.test(body.trim()),
        "Unexpected preview: " + body.slice(0, 80));
      views++;
      await switchTo("source");
      const source = page.frameLocator('#reader [data-view="source"] iframe');
      const blocks = source.locator("section [data-slot=code-block] code:visible");
      await blocks.first().waitFor();
      const count = await source.locator("section h2").count();
      assert(count > 0);
      assert.equal(await source.locator("body > a").first().getAttribute("href"), demo);
      const code = await blocks.allTextContents();
      assert.equal(code.length, count);
      assert(code.every(text => text.trim()) && code.some(text => /fn \w+/.test(text)));
      files += count;
      await page.reload({ waitUntil: "domcontentloaded" });
      await blocks.first().waitFor();
      assert.equal(await blocks.count(), count);
      views++;
      await switchTo("preview");
      await app.locator("body").filter({ hasText: /\S/ }).waitFor();
    }
    async function check(path) {
      const page = await context.newPage();
      page.setDefaultTimeout(10000);
      const errors = new Set();
      page.on("pageerror", e => errors.add(e.message));
      page.on("response", r => {
        if (r.status() >= 400) errors.add(r.status() + " " + r.url());
      });
      page.on("requestfailed", r => {
        const message = r.failure().errorText;
        if (message !== "net::ERR_ABORTED") errors.add(message + " " + r.url());
      });
      try {
        if (templates) await checkTemplate(page, path);
        else if (tabs) await checkTabs(page, path);
        else await checkPreview(page, path);
      } catch (error) {
        errors.add(error.message.slice(0, 250));
      } finally {
        await page.close();
      }
      if (errors.size) {
        failures.push(path);
        console.error(path, [...errors]);
      }
    }
    async function worker() {
      while (queue.length) await check(queue.shift());
    }
    await Promise.all(Array.from({ length: 4 }, worker));
    if (!templates && !tabs && !failures.length) {
      let count = 0;
      for (const [path, targets] of related) {
        for (const target of targets) {
          assert(related.get(target)?.has(path), "Missing return link from " + target + " to " + path);
          count++;
        }
      }
      console.log(count, "reciprocal See also links verified");
    }
    if (templates) console.log(routes.length, "templates,", views, "tabs,", files, "source files,", failures.length, "with errors");
    else console.log(routes.length, "components,", views, tabs ? "tabs, " + languageViews + " additional source views," : "views,", failures.length, "with errors");
    assert(routes.length > 0 && !failures.length, failures.join(", "));
  } finally {
    await browser.close();
  }
})();
