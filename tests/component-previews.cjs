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
      await page.goto(base + "/components/" + path + "/source", { waitUntil: "domcontentloaded" });
      const ref = await (await reference).json();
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
          const content = blocks.join("\n").toLowerCase();
          assert(content.includes(name) && /\w+\s*\(/.test(content), "Missing usage for " + name);

          const text = await panel(tab).innerText();
          assert.doesNotMatch(text, /Use conversation and message for history|Use bars for categories|Compose a report|Collaborate on a board|Review documents/);
          if (lib !== "foundations") {
            const commands = content.split("\n").filter(line => line.startsWith("topcoat-blocks add "));
            assert(commands.some(line => line.split(" ").includes(id)), "Missing install command for " + id);
            if (id !== "copy_button") assert.equal(commands.length, 1, "Unrelated install commands");
          }
          if (["graph", "prompt", "select"].includes(lib)) {
            assert(blocks.includes(ref.usage), "Missing component example");
            assert.doesNotMatch(text, /Check the integration/);
          }
        } else {
          assert.deepEqual(blocks, ref.api);
          assert(blocks.every(s => /^pub (async )?fn /.test(s)), "Missing API signatures");
        }
        views++;
      }
    }
    async function checkPreview(page, path) {
      await page.goto(base + "/components/" + path + "/preview", { waitUntil: "domcontentloaded" });
      const panel = page.locator('#reader [data-view="preview"]');
      const frame = panel.locator("iframe");
      await frame.waitFor();
      const nav = page.getByRole("navigation", {name:"See also"});
      await nav.waitFor();
      const links = await nav.getByRole("link").evaluateAll(nodes =>
        nodes.map(a => [a.textContent.trim(), a.getAttribute("href")]));
      const targets = new Set();
      for (const [label, href] of links) {
        assert(label && href, "Empty related link");
        const target = href.slice("/components/".length, -"/preview".length);
        assert.equal(href, "/components/" + target + "/preview");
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
        views++;
      }
    }
    let files = 0;
    async function checkTemplate(page, path) {
      const target = base + path;
      await page.goto(target + "/preview", { waitUntil: "domcontentloaded" });
      const demo = await page.locator("#reader .open-original").getAttribute("href");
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
      assert.equal(await preview.getAttribute("src"), demo);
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
