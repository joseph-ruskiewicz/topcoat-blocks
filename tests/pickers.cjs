const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    const picker = page.locator('#reader select[aria-label="Example"]');
    const frame = page.frameLocator("#reader iframe");
    const current = frame.locator("[data-example]:visible");
    const choose = async id => {
      await picker.selectOption(id);
      await frame.locator("#" + id).waitFor();
    };
    for (const [name, count] of Object.entries({calendar:16, select:15, combobox:16, aspect_ratio:5})) {
      await page.goto(base + "/components/foundations/" + name + "/preview");
      await picker.waitFor();
      await current.waitFor();
      const options = await picker.locator("option").evaluateAll(nodes => nodes.map(n => n.value));
      assert.equal(options.length, count, name);
      for (const width of [390, 1280]) {
        await page.setViewportSize({width, height:900});
        for (const id of options) {
          await choose(id);
          assert.equal(await current.count(), 1);
          assert(await current.evaluate(n => n.scrollWidth <= n.clientWidth + 2), id + " overflow at " + width);
        }
      }
      if (name === "calendar") {
        await choose("calendar-range");
        const day = d => current.locator('[data-date="2027-03-' + d + '"]');
        await day(16).click();
        await day(20).click();
        assert.deepEqual(await current.locator("input[type=hidden]").evaluateAll(nodes => nodes.map(n => n.value)), ["2027-03-16","2027-03-20"]);
        await choose("calendar-bounds");
        assert(await day(27).isDisabled());
        await choose("calendar-multiple");
        await day(22).click();
        assert.equal(await current.locator("input[type=hidden]").count(), 4);
      }
      const editor = current.locator('[role="combobox"]');
      const list = current.locator('[role="listbox"]');
      if (name === "select") {
        await choose("select-default");
        await editor.click();
        await list.waitFor();
        await editor.press("Escape");
        await list.waitFor({state:"hidden"});
        await editor.click();
        await editor.press("ArrowDown");
        await editor.press("Enter");
        assert(await current.locator("select").inputValue());
      }
      if (name === "combobox") {
        await choose("combobox-default");
        await editor.fill("ban");
        await editor.press("Enter");
        assert.equal(await current.locator("select").inputValue(), "banana");
        await choose("combobox-multi");
        await editor.fill("cher");
        await editor.press("Enter");
        assert.equal(await current.locator("option:checked").count(), 3);
        await choose("combobox-inline");
        await list.waitFor();
      }
      console.log(name, count, "examples passed");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
