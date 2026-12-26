const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage();
    const base = process.argv[2] || "http://127.0.0.1:4000";
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.setDefaultTimeout(5000);
    const focused = async el => assert(await el.evaluate(n => n.matches(":focus")), String(el));
    const press = k => page.keyboard.press(k);
    for (const mode of process.argv.includes("--standalone") ? ["app"] : ["preview"]) {
      if (mode === "app") await page.goto(base + "/");
      async function sample(id) {
        if (mode !== "preview") return page.locator("#" + id);
        await page.goto(base + "/components/foundations/" + id + "/preview");
        const frame = await page.locator("#reader iframe").elementHandle();
        const preview = await frame.contentFrame();
        await preview.waitForURL("**/modules/foundations/" + id + ".html", { waitUntil: "load" });
        return preview.locator("body");
      }
      for (const name of ["tooltip", "hover_card", "navigation_menu"]) {
        const root = await sample(name);
        const panel = root.locator("[data-floating-panel]").first();
        const trigger = root.locator(name === "hover_card" ? ".tf-hover_card a" : ".tf-" + name + " button").first();
        await trigger.scrollIntoViewIfNeeded();
        await page.mouse.move(0, 0);
        await trigger.focus();
        await panel.waitFor();
        if (name === "navigation_menu") {
          await press("Tab");
          await focused(panel.locator("a").first());
        }
        await press("Escape");
        await panel.waitFor({state:"hidden"});
        await focused(trigger);
        if (name === "navigation_menu") assert.equal(await trigger.getAttribute("aria-expanded"), "false");
        await trigger.evaluate(n => n.blur());
        await trigger.hover();
        await panel.waitFor();
        await press("Escape");
        await panel.waitFor({state:"hidden"});
        await page.mouse.move(0, 0);
        await trigger.focus();
        await panel.waitFor();
        await press("Escape");
      }

      const menu = await sample("dropdown_menu");
      const opener = menu.locator("[data-menu-trigger]").first();
      const items = menu.getByRole("menuitem");
      await opener.press("ArrowDown");
      await focused(items.first());
      await press("End");
      await focused(items.last());
      await press("ArrowDown");
      await focused(items.first());
      await press("Escape");
      await focused(opener);
      assert.equal(await opener.getAttribute("aria-expanded"), "false");
      await opener.press("ArrowUp");
      await focused(items.last());
      await press("Home");
      await focused(items.first());
      await press("Enter");
      await menu.locator("[data-menu-panel]").first().waitFor({state:"hidden"});
      await focused(opener);

      const tabs = await sample("tabs");
      const tab = tabs.getByRole("tab");
      const original = page.url();
      await tab.first().press("ArrowRight");
      await focused(tab.last());
      assert.equal(await tab.last().getAttribute("aria-selected"), "true");
      assert.equal(await tab.first().getAttribute("tabindex"), "-1");
      assert.equal(await tabs.getByRole("tabpanel").count(), 1);
      await press("Home");
      await focused(tab.first());
      await tabs.getByRole("tablist").evaluate(n => n.setAttribute("aria-orientation","vertical"));
      await press("ArrowDown");
      await focused(tab.last());
      await tab.first().evaluate(n => n.setAttribute("aria-disabled","true"));
      await press("ArrowUp");
      await focused(tab.last());
      assert.equal(page.url(), original);
      console.log(mode, "keyboard checks passed");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
