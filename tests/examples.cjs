const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "https://topcoat-blocks.dev";
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const p = await browser.newPage({
      viewport: { width: 1280, height: 900 },
      permissions: ["clipboard-read", "clipboard-write"],
    });
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.setDefaultTimeout(10000);
    async function checkChevron(input) {
      const inset = await input.evaluate(el => {
        const css = getComputedStyle(el);
        return [css.paddingInlineEnd, css.backgroundPosition.includes("12px"), css.backgroundImage !== "none"];
      });
      assert.deepEqual(inset, ["34px", true, true]);
    }
    async function choose(input, query) {
      await input.click();
      await input.fill(query);
      await input.press("Enter");
      assert.equal(await input.getAttribute("aria-expanded"), "false", query);
    }
    async function verify(root, label) {
      const tabs = root.locator(".tb-example-tabs [role=tab]");
      assert.equal(await tabs.count(), 2, label);
      await tabs.first().press("ArrowRight");
      const code = root.locator(".tb-code code");
      const copy = root.locator(".tb-code button");
      await root.locator(".tb-code button:enabled").waitFor();
      const file = root.getByLabel("Source file", { exact: true });
      const language = root.getByLabel("Highlight language", { exact: true });
      await checkChevron(file);
      await file.click();
      await checkChevron(file);
      const titles = await root.locator(".tb-source").getByRole("option").allTextContents();
      assert(titles.length > 0, label);
      await file.press("Escape");
      for (const title of titles) {
        await choose(file, title);
        assert.equal(await file.inputValue(), title);
        assert((await code.textContent()).length > 80, label);
        if (title.endsWith(".txt")) {
          assert.equal(await language.inputValue(), "Auto (Plain text)");
          assert.equal(await code.locator("span").count(), 0);
          const original = await code.textContent();
          await language.click();
          const bounds = await root.getByRole("listbox").boundingBox();
          assert(bounds.x >= 0 && bounds.x + bounds.width <= p.viewportSize().width);
          await language.fill(".ts");
          await language.press("Enter");
          assert.equal(await language.inputValue(), "TypeScript");
          await choose(language, "js");
          assert.equal(await code.textContent(), original);
          assert(await code.locator(".tb-number").count() > 0);
          await choose(language, "auto");
          continue;
        }
        assert.equal(await language.count(), 0, title);
        assert(await code.evaluate(el => {
          const base = getComputedStyle(el).color;
          return Array.from(el.querySelectorAll("span")).some(
            token => getComputedStyle(token).color !== base,
          );
        }), label + " file " + title);
      }
      if (label === "sheet") {
        await file.click();
        await file.fill("assets/");
        const menu = await root.getByRole("listbox").boundingBox();
        assert(menu.x >= 0 && menu.x + menu.width <= p.viewportSize().width);
        await file.press("ArrowDown");
        await file.press("Enter");
        assert.equal(await file.inputValue(), "assets/sheet.js");
        assert.equal(await language.count(), 0);
      }
      if (label === "prompt") {
        assert.equal(await code.textContent(), promptSource.at(-1));
        assert.equal(await language.count(), 0);
        await file.click();
        await file.fill("missing-file");
        await root.getByText("No matches", { exact: true }).waitFor();
        await file.press("Escape");
        assert.equal(await file.inputValue(), "src/data.rs");
        await choose(file, "CHART CONTROLS");
        assert.equal(await code.textContent(), promptSource[2]);
        assert.equal(await language.count(), 0);
        await file.click();
        await file.fill("data");
        await root.getByRole("option", { name: "src/data.rs" }).click();
        assert.equal(await language.count(), 0);
        assert.equal(await code.textContent(), promptSource.at(-1));
        await copy.click();
        assert.equal(
          await p.evaluate(() => navigator.clipboard.readText()),
          await code.textContent(),
        );
        assert(await code.locator(".tb-keyword").count() > 0);
      }
      await tabs.last().press("ArrowLeft");
      assert(await code.isHidden(), label);
      console.log("Passed", label);
    }
    await p.goto(base + "/code/prompt.html");
    await p.locator("code .tb-string").first().waitFor();
    const promptSource = await p.locator("pre code").allTextContents();
    assert.equal(await p.getByLabel("Highlight language").count(), 0);
    await p.goto(base + "/code/topcoat-map.html");
    const picker = p.getByLabel("Highlight language");
    await picker.waitFor();
    await checkChevron(picker);
    assert.equal(await picker.count(), 1);
    const mapSource = await p.locator("pre code").allTextContents();
    await picker.click();
    await picker.fill("no such language");
    await p.getByText("No matches", { exact: true }).waitFor();
    await picker.press("Escape");
    assert.equal(await picker.inputValue(), "Auto (Plain text)");
    await picker.click();
    await picker.fill("java");
    await picker.press("ArrowDown");
    await picker.press("Enter");
    assert.equal(await picker.inputValue(), "JavaScript");
    await picker.click();
    await picker.fill("htm");
    await p.getByRole("option", { name: "HTML", exact: true }).click();
    assert.equal(await picker.inputValue(), "HTML");
    assert.deepEqual(await p.locator("pre code").allTextContents(), mapSource);
    // Exercise every grammar on a short sample instead of the full map dataset.
    await p.evaluate(async () => {
      const { languagePicker } = await import("/language-picker.js");
      const code = document.createElement("code");
      code.textContent = '<span class="test">42</span>';
      const picker = languagePicker(code);
      document.body.append(picker, code);
      const input = picker.querySelector("input");
      const { default: prism } = await import("/prism.js");
      const original = code.textContent;
      const list = document.getElementById(input.getAttribute("aria-controls"));
      input.click();
      const names = Array.from(list.children, item => item.textContent);
      if (names.length < 77) throw Error("Missing languages");
      for (const name of names) {
        input.click();
        Array.from(list.children).find(item => item.textContent === name).click();
        const value = code.dataset.override;
        if (value && !prism.languages[value]) throw Error("Missing grammar " + value);
        if (code.textContent !== original) throw Error("Changed source in " + value);
      }
    });
    await p.goto(base + "/#examples");
    await p.locator("#prompt textarea").first().fill("Show signups");
    await verify(p.locator("#prompt"), "prompt");
    assert.equal(
      await p.locator("#prompt textarea").first().inputValue(),
      "Show signups",
    );
    await verify(p.locator("#grid"), "grid");
    const selectors = await p.locator(".choices [aria-controls]").all();
    assert.equal(selectors.length, 66);
    for (const button of selectors) {
      const id = await button.getAttribute("aria-controls");
      await button.click();
      await verify(p.locator("#" + id), id);
    }
    await p.setViewportSize({ width: 375, height: 840 });
    await p.goto(base + "/map");
    const map = p.frameLocator('#reader [data-view="preview"] iframe');
    await map.locator(".tm-list button").first().click();
    assert.match(await map.locator("output").innerText(), /San Francisco/);
    if (!process.env.STATIC_ONLY) {
      for (const path of [
        "graph/docs/bar_chart",
        "prompt/blocks",
        "graph/blocks",
      ]) {
        await p.goto(base + "/" + path);
        await p
          .getByText("← Back to Topcoat Blocks", { exact: true })
          .first()
          .waitFor();
        await p
          .getByText("More from Topcoat Blocks ↗", { exact: true })
          .first()
          .waitFor();
        const group = p.locator("[role=tablist]").first();
        const code = group.getByRole("tab", { name: "Code", exact: true });
        await code.click();
        await group
          .locator("[aria-selected=true]")
          .filter({ hasText: "Code" })
          .waitFor();
        await group.getByRole("tab", { name: "Preview", exact: true }).click();
        console.log("Passed", path);
      }
      for (const path of [
        "prompt/showcase",
        "prompt/full/live",
        "prompt/full/chat-app",
        "prompt/full/chart-answer",
      ]) {
        await p.goto(base + "/" + path);
        await verify(p.locator("main"), path);
      }
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
