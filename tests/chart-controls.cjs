const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.setDefaultTimeout(15000);
    async function preview(id, variant) {
      await page.goto(base + "/components/graph/" + id + "/preview");
      const key = id + "_" + variant;
      await page.locator('#reader select[aria-label="Example"]').selectOption(key);
      const root = page.frameLocator("#reader iframe").locator("#" + key);
      // The example section can render before the iframe initializes its controls.
      const ready = {
        chart_controls: "[data-range-label]:not(:empty)",
        live_chart: "[data-live-points] span",
        chart_export: "[data-range-label]:not(:empty)",
      };
      await root.locator(ready[id]).first().waitFor();
      assert(await page.locator("#reader .see-also").evaluate(nav =>
        nav.previousElementSibling.querySelector("[data-view=preview] h2")?.textContent === "Installation"));
      return root;
    }
    for (const width of [1280,390]) {
      await page.setViewportSize({width,height:900});
      const sync = await preview("chart_controls", "sync");
      const bands = sync.locator('[data-chart="hit-band"]:visible');
      assert.equal(await bands.count(),16);
      await bands.nth(2).focus();
      await sync.locator('[role="tooltip"]:visible').nth(1).waitFor();
      await sync.locator("[data-start]").press("ArrowRight");
      assert.equal(await bands.count(),14);
      await sync.locator("[data-reset]").click();
      await sync.locator("[data-zoom-in]").click();
      assert.equal(await bands.count(),8);
      await sync.locator("[data-zoom-out]").click();
      assert.equal(await bands.count(),16);
      const plot = sync.locator('[data-chart="plot"]').first();
      await plot.scrollIntoViewIfNeeded();
      const box = await plot.boundingBox();
      await page.mouse.move(box.x+box.width*.15,box.y+50);
      await page.mouse.down();
      await page.mouse.move(box.x+box.width*.55,box.y+50,{steps:8});
      await page.mouse.up();
      assert.equal(await bands.count(),8);
      const live = await preview("live_chart","manual");
      const rows = live.locator("tbody tr");
      await live.locator("[data-pause]").click();
      await live.locator("[data-next]").click();
      assert.equal(await rows.count(),4);
      await live.locator("[data-pause]").click();
      assert.equal(await rows.count(),5);
      await live.locator("[data-next]").click();
      await rows.first().locator("th").filter({hasText:"2"}).waitFor({state:"attached"});
      assert.equal(await rows.count(),5);
      const chart = await preview("chart_export","range");
      for (const format of ["CSV","SVG","PNG"]) {
        const download = page.waitForEvent("download");
        await chart.locator("[data-download="+format+"]").click();
        const file = await download;
        assert.equal(file.suggestedFilename(),"orders."+format.toLowerCase());
        const data = fs.readFileSync(await file.path());
        if (format==="CSV") {
          assert.equal(data.toString().split("\r\n").length,6);
          assert.match(data.toString(),/Apr/);
          assert.doesNotMatch(data.toString(),/Jan/);
        } else if (format==="SVG") {
          assert.match(data.toString(),/<svg/);
          assert.match(data.toString(),/Orders/);
        } else {
          assert.equal(data.subarray(1,4).toString(),"PNG");
          assert(data.length>1000);
        }
      }
      console.log("Chart controls, live updates and downloads passed at", width);
    }
    assert.deepEqual(errors,[]);
  } finally {
    await browser.close();
  }
})();
