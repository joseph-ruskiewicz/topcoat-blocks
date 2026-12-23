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
    const base = process.argv[2] || "http://127.0.0.1:39649/checkout";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const delivery = $(".tb-checkout select");
    const total = $(".tb-checkout output");
    const receipt = $(".receipt");
    assert(await $(".stationery").isVisible());
    assert.deepEqual(await $(".order-items .amount span:last-child").allTextContents(), ["$24.00", "$7.00"]);
    assert.equal(await total.innerText(), "Total $36.00");
    assert.match(await $("address").innerText(), /Jamie Lee/);
    assert(await receipt.isHidden());
    await delivery.selectOption("0");
    assert.match(await $("address").innerText(), /Paper House/);
    assert.equal(await $(".cost").innerText(), "Free");
    assert.equal(await total.innerText(), "Total $31.00");
    await click(".tb-checkout .primary");
    assert(await delivery.isDisabled());
    await click(".tb-checkout .back");
    await delivery.selectOption("1200");
    assert.equal(await total.innerText(), "Total $43.00");
    assert.equal(await $(".cost").innerText(), "$12.00");
    assert.match(await $(".arrival").innerText(), /1–2/);
    await click(".tb-checkout .primary");
    const confirmation = p.evaluate(() => new Promise(resolve => {
      document.addEventListener("checkoutpreview", e => resolve(e.detail), { once: true });
    }));
    await click(".tb-checkout .primary");
    assert.deepEqual(await confirmation, { total: 4300, index: 1 });
    assert(await receipt.isVisible());
    assert.match(await receipt.innerText(), /Demo order confirmed/);
    assert(await delivery.isHidden());
    assert.match(await $(".tb-checkout p").innerText(), /complete/);
    await click(".tb-checkout .primary");
    assert(await receipt.isHidden());
    assert(await delivery.isEnabled());

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
