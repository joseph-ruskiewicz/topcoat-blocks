const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const page = await browser.newPage({
      permissions: ["clipboard-read", "clipboard-write"],
    });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.setDefaultTimeout(4000);
    const el = (selector) => page.locator(selector);
    await page.goto(process.argv[2] || "https://topcoat-blocks.dev", {
      waitUntil: "domcontentloaded",
    });
    const find = el("#find");
    const category = async (name) => {
      const button = el('[data-category="' + name + '"]');
      await button.click();
      await el('[data-category="' + name + '"][aria-pressed=true]').waitFor();
    };
    async function checkCopy(selector) {
      const block = el(selector + " [data-slot=code-block]").first();
      const copy = block.getByRole("button", { name: "Copy code", exact: true });
      await copy.locator("svg:visible").waitFor();
      await copy.click();
      await block.getByRole("button", { name: "Copied" }).waitFor();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()),
        await block.locator("code").textContent());
    }
    const count = () => el(".catalog-info h2").textContent();
    const commands = () =>
      el("#cards .install").evaluateAll((nodes) =>
        nodes.map((n) => n.title).sort(),
      );
    const expand = async () => {
      const total = parseInt(await count(), 10);
      const cards = el("#cards > article");
      while (await cards.count() < total) {
        const loaded = await cards.count();
        await cards.last().scrollIntoViewIfNeeded();
        await cards.nth(loaded).waitFor();
      }
      assert.equal(await cards.count(), total);
    };
    const base = new URL(page.url()).origin;
    await page.goto(base + "/");
    const samples = el("#cards .sample");
    await samples.first().waitFor();
    const backToTop = page.getByRole("button", { name: "Back to top" });
    assert(await backToTop.isHidden());
    assert.equal(await el("#next-page").count(), 0);
    const initial = await samples.count();
    assert(initial < 188);
    await samples.first().focus();
    await samples.last().scrollIntoViewIfNeeded();
    await samples.nth(initial).waitFor();
    assert(await samples.first().evaluate(el => document.activeElement === el));
    await samples.nth(initial).scrollIntoViewIfNeeded();
    const position = await page.evaluate(() => scrollY);
    await samples.nth(initial).click();
    await el("#reader").waitFor();
    await page.goBack();
    await samples.nth(initial).waitFor();
    assert.equal(await page.evaluate(() => scrollY), position);
    const loaded = await samples.count();
    await backToTop.click();
    await page.waitForFunction(() => scrollY === 0);
    assert(await backToTop.isHidden());
    assert.equal(await samples.count(), loaded);
    assert(await el("#catalog h1").evaluate(el => document.activeElement === el));
    await page.goto(base + "/components/prompt/prompt_input");
    const example = el('#reader select[aria-label="Example"]');
    await example.selectOption({label: "Request status"});
    assert(await example.evaluate(el => {
      const css = getComputedStyle(el);
      return css.paddingInlineStart === "12px" && css.paddingInlineEnd === "34px" &&
        css.backgroundImage !== "none" && el.scrollWidth <= el.clientWidth;
    }));
    await page.goto(base + "/components/foundations/carousel/usage");
    const usagePanel = el('#reader [data-view="usage"]');
    await usagePanel.getByText("Installation", { exact: true }).waitFor();
    assert.match(await usagePanel.innerText(), /Wildflower walk/);
    assert.match(await usagePanel.innerText(), /\/\/ \(view! \{/);
    assert.doesNotMatch(await usagePanel.innerText(), /slider|toast|password_toggle/i);
    await page.goto(base + "/components/tabs/tab_group/usage");
    await el('#reader [data-view="usage"]').getByText(/Tabs::views/).first().waitFor();
    await page.goto(base + "/components/datepicker/date_picker");
    await page.frameLocator("#reader iframe").getByRole("heading", {
      name: "Schedule a release",
    }).waitFor();
    await page.goto(base + "/#components");
    await page.waitForURL(base + "/components");
    for (const path of ["/templates", "/templates/sales-dashboard", "/docs/templates"]) {
      await page.goto(base + path);
      await page.waitForURL(base + "/components");
      assert.equal(await el('a[href*="/templates"], [data-category="templates"]').count(), 0);
    }
    await el("#cards .sample").first().waitFor();
    assert.equal(await count(), "188 components");
    await expand();
    assert(await el("#cards article").evaluateAll(cards => cards.every(card =>
      card.querySelector(".catalog-caption a").getBoundingClientRect().bottom <=
      card.querySelector(".sample").getBoundingClientRect().top
    )), "Every card title should appear above its preview");
    assert(await samples.evaluateAll(items => items.every(item => {
      const css = getComputedStyle(item);
      return css.backgroundImage.includes("radial-gradient") && css.placeItems === "center";
    })), "All preview cards share the centered dotted background");
    const badge = el('#cards iframe[title^="Badge"]');
    await badge.scrollIntoViewIfNeeded();
    await badge.contentFrame().locator(".fb-gallery[data-thumbnail]").waitFor();
    for (const theme of ["dark", "light"]) {
      await el("#theme").click();
      assert(await badge.evaluate((frame, theme) => {
        const doc = frame.contentDocument;
        const rect = doc.querySelector("[data-example] > span").getBoundingClientRect();
        const inner = doc.querySelector(".fb-preview").getBoundingClientRect();
        if (inner.width <= rect.width || inner.width >= frame.clientWidth ||
            inner.height <= rect.height || inner.height >= frame.clientHeight) return false;
        return doc.documentElement.style.colorScheme === theme &&
          doc.querySelector(".fb-gallery").style.background === "transparent" &&
          Math.abs(rect.x + rect.width / 2 - frame.clientWidth / 2) < 1 &&
          Math.abs(rect.y + rect.height / 2 - frame.clientHeight / 2) < 1;
      }, theme));
    }
    const all = await commands();
    assert.equal(new Set(all).size, 188);
    const sections = await el("#cards .catalog-section").allTextContents();
    const categories = await el("[data-category]:not([hidden])").evaluateAll(nodes =>
      nodes.slice(1).map(el => el.textContent.trim()));
    assert.deepEqual(sections, categories);
    await page.setViewportSize({width:390, height:820});
    assert.equal(await el("#browse").getAttribute("aria-expanded"), "false");
    assert(await el('[data-category="foundations"]').isHidden());
    const grouped = await el("#cards").evaluate(grid => {
      const byHeading = {};
      let current;
      for (const node of grid.children) {
        if (node.matches("h3")) current = byHeading[node.textContent] = [];
        else current.push(node.querySelector(".catalog-caption a").pathname);
      }
      return byHeading;
    });
    assert.deepEqual(Object.keys(grouped), categories);
    const charts = categories.indexOf("Charts");
    assert.deepEqual(categories.slice(charts, charts + 3), ["Charts", "Chart Components", "Chart Utilities"]);
    const graphIds = label => grouped[label].filter(path => path.startsWith("/components/graph/"))
      .map(path => path.split("/")[3]);
    assert.equal(graphIds("Charts").length, 19);
    assert.deepEqual(graphIds("Chart Components"),
      ["chart", "chart_axis", "chart_label", "chart_legend", "chart_plot", "chart_reference", "chart_tooltip"]);
    assert.deepEqual(graphIds("Chart Utilities"), ["chart_controls", "chart_export"]);
    const aiGroups = {
      "AI Conversation": "branch_picker checkpoint conversation feedback_bar message message_edit open_in_chat system_message",
      "AI Input": "attachment model_selector prompt_file_upload prompt_input questionnaire suggestion",
      "AI Output": "artifact code_block copy_button diff image markdown sources",
      "AI Agents & Tools": "plan queue steps subagent task tool_approval tool_call trace",
      "AI Reasoning": "chain_of_thought loader reasoning text_shimmer thinking_bar",
      "AI Diagnostics": "context_meter stack_trace test_results token_usage",
      "AI Development": "agent_terminal environment_variables file_changes package_info sandbox schema_display snippet web_preview",
      "AI Voice & Audio": "audio_player mic_selector speech_input transcription voice_selector",
      "AI Workflows": "workflow_canvas workflow_connection workflow_controls workflow_edge workflow_node workflow_panel workflow_toolbar",
    };
    const ai = categories.indexOf("AI Conversation");
    assert.deepEqual(categories.slice(ai, ai + 9), Object.keys(aiGroups));
    for (const [label, ids] of Object.entries(aiGroups)) {
      assert.deepEqual(grouped[label].map(path => path.split("/")[3]).sort(), ids.split(" ").sort(), label);
    }
    assert.equal(Object.values(grouped).flat().length, 188);
    assert(await el("#cards .catalog-section").evaluateAll(nodes => nodes.every(h =>
      h.offsetWidth === h.parentElement.clientWidth && h.offsetHeight > 0)));
    await page.setViewportSize({width:1280, height:820});
    const links = await el("#cards .catalog-caption a:first-child").evaluateAll(
      (nodes) => nodes.map((n) => n.pathname),
    );
    for (const path of links) {
      const [, , lib, id] = path.split("/");
      const reference = JSON.parse(
        fs.readFileSync("dist/modules/" + lib + "/" + id + ".json", "utf8"),
      );
      assert(
        reference.source && reference.api.length && reference.description,
        path,
      );
      if (lib === "foundations") {
        const { css, javascript } = reference.assets;
        if (id === "button_group") {
          assert(css.includes(".tf-button_group > button"));
          assert(javascript.includes("data-page-step"));
          assert(!javascript.includes(".fb-copy"));
        }
        if (["slider", "toast", "carousel", "input_otp", "menubar", "context_menu"].includes(id)) {
          assert(css && javascript.includes("const all ="), path);
        }
        if (javascript) new Function(javascript); // Parse without running the demo.
        assert(fs.existsSync("dist/modules/foundations/" + id + ".html"));
        assert(reference.usage && !reference.usage.includes("sample("), path);
        assert.equal(
          reference.usage.split("(").length,
          reference.usage.split(")").length,
          path,
        );
      } else {
        const assets = reference.sharedAssets
          ? JSON.parse(fs.readFileSync("dist/modules/" + lib + "/_assets.json", "utf8"))
          : {};
        for (const [lang, ext] of [["css", "css"], ["javascript", "js"]]) {
          const path = "libraries/topcoat-" + lib + "/assets/" + lib + "." + ext;
          if (fs.existsSync(path)) assert.equal(assets[lang], fs.readFileSync(path, "utf8"), path);
        }
      }
    }
    assert.equal(
      all.filter((command) => command.startsWith("topcoat ui add ")).length,
      4,
    );
    for (const id of ["label", "pagination", "input", "button", "field", "checkbox_group", "checkbox", "dialog", "alert_dialog", "sheet", "toggle", "switch", "radio_group", "textarea", "foundation_select", "accordion", "breadcrumb", "dropdown_menu", "floating", "hover_card", "navigation_menu", "foundation_popover", "progress", "foundation_sidebar", "skeleton", "spinner", "table", "foundation_tabs", "tooltip"])
      assert(all.includes("topcoat-blocks add " + id), id);
    const collected = [];
    for (const name of await el("[data-category]:not([hidden])").evaluateAll((ns) =>
      ns.map((n) => n.dataset.category).slice(1),
    )) {
      await category(name);
      const label = (await el('[data-category="' + name + '"]').textContent()).trim();
      assert.deepEqual(await el("aside .subitems a").evaluateAll(nodes => nodes.map(a => a.pathname)), grouped[label]);
      await expand();
      const paths = await el("#cards a, #cards img").evaluateAll((nodes) =>
        nodes.map((n) => n.getAttribute("href") || n.getAttribute("src")),
      );
      for (const path of paths)
        if (/\.(html|zip|jpg)$/.test(path))
          assert((await page.request.get(base + path)).ok(), path);
      collected.push(...(await commands()));
    }
    assert.deepEqual(collected.sort(), all);
    await category("all");
    await page.keyboard.press("Control+k");
    assert(await find.evaluate((n) => n === document.activeElement));
    await find.fill("sales dashboard");
    assert.equal(await count(), "0 results");
    await find.fill("select");
    for (const [name, cmd] of [
      ["Select", "topcoat-blocks add select"],
      ["Select (Foundations)", "topcoat-blocks add foundation_select"],
    ]) {
      await page
        .getByRole("button", {
          name: "Copy install command for " + name,
          exact: true,
        })
        .click();
      assert.equal(
        await page.evaluate(() => navigator.clipboard.readText()),
        cmd,
      );
    }
    await page
      .getByRole("button", { name: "Preview Select (Foundations)" })
      .click();
    await page
      .frameLocator("#reader iframe")
      .locator("#select.fb-sample")
      .waitFor();
    await el("[data-view=preview] .tb-cli-command").waitFor();
    assert.equal(await el("[data-view=preview] code").innerText(), "topcoat-blocks add foundation_select");
    await el("#reader .save-item").click();
    await el('.view-tabs a[href$="/api"]').click();
    await el("[data-view=api] pre").first().waitFor();
    assert((await el("[data-view=api]").textContent()).includes("fn select"));
    await page.reload({ waitUntil: "domcontentloaded" });
    await el("[data-view=api] pre").first().waitFor();
    await checkCopy("[data-view=api]");
    await el("#favorites").click();
    await el("#favorites[aria-pressed=true]").waitFor();
    assert.equal(await count(), "1 favorite");
    await el("#cards .save-item").click();
    await category("all");
    await find.fill("select");
    await page
      .getByRole("button", { name: "Preview Select", exact: true })
      .click();
    const source = el("[data-view=source]");
    await el('.view-tabs a[href$="/source"]').click();
    await source.locator("pre").waitFor();
    assert.equal(await source.locator("iframe").count(), 0);
    for (const [label, path] of [
      ["Rust", "components/select.rs"],
      ["CSS", "assets/select.css"],
      ["JavaScript", "assets/select.js"],
    ]) {
      await source.getByRole("button", {name: label, exact: true}).click();
      const expected = fs.readFileSync("libraries/topcoat-select/" + path, "utf8");
      assert.equal(await source.locator("code").textContent(), expected);
      await checkCopy("[data-view=source]");
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), expected);
    }
    await el('.view-tabs a[href$="/usage"]').click();
    await checkCopy("[data-view=usage]");
    await el('.view-tabs a[href$="/source"]').click();
    assert.equal(await source.locator("[aria-pressed=true]").innerText(), "JavaScript");
    await el('.subitems a[href="/components/select/dropdown"]').click();
    await page.waitForURL("**/components/select/dropdown");
    await el('a[data-page="docs"]').click();
    await el('.doc-menu a[href="/docs/themes"]').click();
    const studio = page.frameLocator(".reader-frame.view-studio");
    await studio.locator("#palette").waitFor();
    const preview = studio.locator('#preview[style*="height"]');
    await preview.waitFor();
    assert.equal(await preview.evaluate(e => getComputedStyle(e).borderWidth), "0px");
    const sample = studio.frameLocator("#preview");
    await sample.locator(".tb-select .options").waitFor();
    assert.ok(await sample.locator("body").evaluate(() =>
      document.documentElement.scrollHeight <= innerHeight
    ));
    await el('a[data-page="components"]').first().click();
    await el("#cards .sample").first().waitFor();
    await category("all");
    await find.fill("not-a-real-component");
    await el("#no-match button").click();
    await el("#no-match").waitFor({ state: "hidden" });
    assert.equal(await count(), "188 components");
    await category("foundations");
    assert.equal(await count(), "53 components");
    await el("#cli summary").click();
    await checkCopy("#cli");
    assert.equal(
      await page.evaluate(() => navigator.clipboard.readText()),
      "cargo install topcoat-blocks-cli --locked",
    );
    await page.keyboard.press("Escape");
    await el("#theme").click();
    await page.reload({ waitUntil: "domcontentloaded" });
    assert(await el("html").evaluate((e) => e.classList.contains("dark")));
    for (const width of [320, 390, 768, 1024, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      assert(
        await el("#catalog").evaluate(
          (n) => n.scrollWidth <= n.clientWidth + 1,
        ),
        width,
      );
    }
    assert.deepEqual(errors, []);
    console.log(
      "Catalog, source links, template redirects, search, commands, preview and responsive layout passed",
    );
  } finally {
    await browser.close();
  }
})();
