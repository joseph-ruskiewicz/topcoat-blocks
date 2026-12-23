const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const context = await browser.newContext({
        viewport: { width: 1440, height: 960 },
      }),
      p = await context.newPage();
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.on("response", (r) => {
      if (r.status() >= 400) console.log(r.url(), r.status());
    });
    p.setDefaultTimeout(6000);
    const base = process.argv[2] || "http://127.0.0.1:39560/publisher";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });

    if (await $(".tb-example-tabs").count()) {
      await $(".tb-example-tabs [role=tab]").last().click();
      await $(".tb-code button:enabled").waitFor();
      await $(".tb-code .tb-source input").click();
      assert.equal(await $(".tb-code .tb-source [role=option]").count(), 4);
      await $(".tb-code .tb-source [role=option]").nth(1).click();
      await $(".tb-example-tabs [role=tab]").first().click();
    }
    await $(".tb-markdown nav button").nth(1).click();
    assert.match(await $("#caption").innerText(), /2/);
    await click("#attach");
    assert.equal(await $(".tb-slides article:visible img").count(), 1);
    await click(".tb-slides [data-next]");
    assert.equal(await $(".tb-slides article:visible img").count(), 0);
    await click(".tb-slides [data-prev]");
    await click("#remove");
    assert.equal(await $(".tb-slides img").count(), 0);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
