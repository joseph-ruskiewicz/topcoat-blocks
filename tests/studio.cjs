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
    p.setDefaultTimeout(15000);
    // Keep today's default 09:00 in the past, regardless of the test run time.
    await p.clock.setFixedTime(new Date(2026, 11, 15, 12));
    const base = process.argv[2] || "http://127.0.0.1:39560/studio";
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
    await $("#reverse").check();
    assert.equal(await $(".bar .tb-action-dropdown summary").evaluate(el =>
      getComputedStyle(el).paddingInline), "12px");
    await $(".tb-select input").fill("Arial");
    await $(".tb-select input").press("Enter");
    assert.match(
      await $("#proof").evaluate((n) => getComputedStyle(n).fontFamily),
      /Arial/,
    );
    for (const ext of ["css", "json"]) {
      const ev = p.waitForEvent("download");
      await click(".bar .tb-action-dropdown summary");
      await click('[data-action="' + ext + '"]');
      const s = require("node:fs").readFileSync(
        await (await ev).path(),
        "utf8",
      );
      assert.match(s, /Arial/);
    }
    await click("#schedule");
    assert.match(await $("#status").innerText(), /future/);
    await $(".tb-datepicker .presets button").nth(1).click();
    await click("#schedule");
    assert.match(await $("#status").innerText(), /Scheduled/);
    await click("#cancel");
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
