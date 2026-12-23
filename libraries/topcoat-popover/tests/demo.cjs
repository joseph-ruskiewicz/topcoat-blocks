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
    const base = process.argv[2] || "http://127.0.0.1:39655/popover";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const launch = $(".tb-popover .launch"),
      panel = $(".tb-popover .panel");
    const summary = $(".seat-summary"), seats = $(".seat-list"), events = $(".event-log li");
    assert.equal(await summary.locator(".assigned").count(), 12);
    assert.equal(await summary.locator(".available").count(), 3);
    assert.equal(await events.count(), 0);
    await launch.click();
    await panel.waitFor();
    await p.keyboard.press("Escape");
    await panel.waitFor({ state: "hidden" });
    assert.equal(await events.first().innerText(), "#1 popoverchange → Dismissed");
    assert(await summary.isVisible());
    await launch.click();
    await click(".tb-popover .primary");
    await seats.waitFor();
    assert.equal(await seats.locator("li").count(), 15);
    assert.equal(await seats.locator(".available").count(), 3);
    assert.equal(await events.first().innerText(), "#2 popoverchange → View seats");
    await launch.click();
    await click(".tb-popover .cancel");
    await events.nth(2).waitFor();
    assert.equal(await events.first().innerText(), "#3 popoverchange → Dismissed");
    assert(await seats.isVisible());
    assert.equal(await launch.getAttribute("aria-expanded"), "false");
    assert(await launch.evaluate(el => el === document.activeElement));
    await click(".seat-list button");
    await summary.waitFor();
    await launch.click();
    await p.mouse.click(2, 2);
    await panel.waitFor({ state: "hidden" });
    await events.first().filter({hasText: "#4"}).waitFor();
    assert.equal(await events.count(), 3);
    assert(await summary.isVisible());

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
