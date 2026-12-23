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
    const base = process.argv[2] || "http://127.0.0.1:39642/tabs";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await $(".tb-tabs button").first().press("ArrowLeft");
    const panel = p.getByRole("tabpanel").filter({visible: true});
    assert.match(await panel.innerText(), /Tuesday/);
    await p.keyboard.press("Home");
    assert.match(await panel.innerText(), /Launch/);
    assert.equal(await panel.getByRole("progressbar").getAttribute("value"), "2");
    await p.keyboard.press("ArrowRight");
    const task = panel.getByRole("checkbox", { name: "Finish product photography" });
    await task.check();
    await click('.tb-tabs [role="tab"]:last-child');
    await click('.tb-tabs [role="tab"]:nth-child(2)');
    assert(await task.isChecked());

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
