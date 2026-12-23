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
    const base = process.argv[2] || "http://127.0.0.1:39560/lab";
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
    await $(".tb-databuilder input").first().fill("3");
    assert.equal(await $(".tb-query tbody tr").count(), 3);
    await $(".tb-query select").first().selectOption("Visits");
    await $(".tb-query select").nth(1).selectOption("Greater than");
    await $(".tb-query input").fill("600");
    assert.equal(
      JSON.parse(await $(".tb-inspector textarea").inputValue()).length,
      1,
    );
    const d = p.waitForEvent("download");
    await click("#download");
    assert.equal(
      JSON.parse(
        require("node:fs").readFileSync(await (await d).path(), "utf8"),
      )[0].Visits,
      719,
    );
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
