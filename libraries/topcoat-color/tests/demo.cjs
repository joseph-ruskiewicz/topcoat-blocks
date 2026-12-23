const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const context = await browser.newContext({
        viewport: { width: 1360, height: 940 },
      }),
      p = await context.newPage();
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.on("response", (r) => {
      if (r.status() >= 400) console.log(r.url(), r.status());
    });
    p.setDefaultTimeout(6000);
    const base = process.argv[2] || "http://127.0.0.1:39543/color";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const hex = $(".tb-color input[aria-label]");
    const swatches = $(".swatches button");
    const add = p.getByRole("button", { name: "Add swatch" });
    const remove = p.getByRole("button", { name: "Remove swatch" });
    assert(await remove.isDisabled());
    const initial = await hex.inputValue();
    const count = await swatches.count();
    await add.click();
    assert.equal(await swatches.count(), count + 1);
    assert.equal(await swatches.last().getAttribute("aria-label"), initial);
    assert.equal(await swatches.last().getAttribute("aria-pressed"), "true");
    await add.click();
    assert.equal(await swatches.count(), count + 1);
    assert.match(await $(".swatches [role=status]").innerText(), /already/);
    const preview = await $(".tb-color code").innerText();
    await remove.press("Enter");
    assert.equal(await swatches.count(), count);
    assert.equal(await hex.inputValue(), initial);
    assert.equal(await $(".tb-color code").innerText(), preview);
    assert.equal(await $(".swatches [role=status]").innerText(), "Removed " + initial);
    assert(await remove.isDisabled());
    assert(await add.evaluate(el => el === document.activeElement));
    await add.click();
    assert.equal(await swatches.count(), count + 1);
    await hex.fill("#000000");
    await hex.fill("#123");
    await add.click();
    assert.equal(await swatches.count(), count + 1);
    await hex.fill("#000000");
    await $(".tb-color input").nth(1).fill("#ffffff");
    assert.match(await $(".tb-color output").innerText(), /21.00/);
    await add.click();
    assert.equal(await swatches.count(), count + 2);
    await $(".swatches button").first().click();
    assert.equal(await hex.inputValue(), await swatches.first().getAttribute("aria-label"));
    assert.match(
      await $(".tb-color code").innerText(),
      /hsl\(.*\)[\s\S]*linear-gradient/,
    );

    await p.setViewportSize({ width: 375, height: 850 });
    const preset = await hex.inputValue();
    await remove.click();
    assert.equal(await p.getByRole("button", { name: preset, exact: true }).count(), 0);
    assert.equal(await swatches.count(), count + 1);
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
