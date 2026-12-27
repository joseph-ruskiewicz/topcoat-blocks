const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(10000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    async function preview(id, variant) {
      await page.goto(base + "/components/graph/" + id + "/preview");
      const key = id + "_" + variant;
      await page.locator('#reader select[aria-label="Example"]').selectOption(key);
      const chart = page.frameLocator("#reader iframe").locator("#" + key + ' [role="figure"]');
      await chart.waitFor();
      return chart;
    }
    for (const width of [1280, 390]) {
      await page.setViewportSize({ width, height: 900 });
      let chart = await preview("chart", "shares");
      assert.deepEqual(await chart.locator("table th").allTextContents(),
        ["Type", "Cards", "Minions", "Magic", "Artifacts"]);
      assert.deepEqual(await chart.locator("table td").allTextContents(), ["18", "10", "4"]);
      chart = await preview("chart_label", "custom");
      assert.equal(await chart.locator('[data-chart="value-label"]').innerText(), "Peak · 72");
      chart = await preview("chart_reference", "custom");
      await chart.locator('[data-chart="reference-line"]').waitFor();
      chart = await preview("chart_plot", "custom");
      assert.equal(await chart.locator("path").count(), 2);
      chart = await preview("chart_plot", "mixed");
      const bars = chart.locator("rect");
      assert.equal(await bars.count(), 6);
      const line = chart.locator('[data-chart="line"]');
      assert.equal(await line.count(), 1);
      const toggle = chart.getByRole("checkbox", {name:"Orders"});
      await toggle.uncheck();
      await bars.first().waitFor({state:"hidden"});
      assert(await line.isVisible());
      await chart.locator('[data-chart="hit-band"]').first().focus();
      const visibleRows = chart.locator('[role="tooltip"]:visible [data-chart="tooltip-row"]:visible');
      await visibleRows.first().waitFor();
      assert.equal(await visibleRows.count(), 1);
      assert.match(await visibleRows.first().innerText(), /Returns/);
      await toggle.check();
      await bars.first().waitFor();
      chart = await preview("bar_chart", "percentage");
      assert.match(await chart.locator("table td").first().textContent(), /70%/);
      chart = await preview("area_chart", "range");
      assert.equal(await chart.locator('[data-chart="area"]').count(), 1);
      assert.equal(await chart.locator('[data-chart="line"]').count(), 2);
      chart = await preview("chart_tooltip", "crosshair");
      await chart.locator('[data-chart="hit-band"]').first().focus();
      const tip = chart.locator('[role="tooltip"]').first();
      await tip.waitFor();
      assert.match(await tip.innerText(), /\$42.00/);
      chart = await preview("pie_chart", "half");
      assert.equal(await chart.locator("svg").getAttribute("viewBox"), "0 0 100 50");
      chart = await preview("chart_reference", "line");
      await chart.locator('[data-chart="reference-line"]').waitFor();
      chart = await preview("line_chart", "live");
      const first = chart.locator("td").first();
      assert.equal(await first.innerText(), "13");
      await page.frameLocator("#reader iframe").getByRole("button",{name:"Next reading"}).click();
      await first.filter({hasText:"18"}).waitFor({state:"attached"});
      await page.emulateMedia({ reducedMotion:"reduce" });
      chart = await preview("bar_chart","animated");
      assert.equal(await chart.locator('[data-chart="plot"]').evaluate(el=>getComputedStyle(el).animationName),"none");
      await page.emulateMedia({ reducedMotion:"no-preference" });
      chart = await preview("composed_chart", "three");
      assert.equal(await chart.locator('rect').count(), 6);
      assert.equal(await chart.locator('[data-chart="area"]').count(), 1);
      assert.equal(await chart.locator('[data-chart="line"]').count(), 2);
      for (const [id, variant, count] of [
        ["scatter_chart", "bubble", 6],
        ["radar_chart", "compare", 12],
        ["radial_bar_chart", "progress", 3],
        ["funnel_chart", "conversion", 4],
        ["treemap", "nested", 5],
        ["sunburst_chart", "nested", 7],
        ["sankey", "journey", 16],
      ]) {
        chart = await preview(id, variant);
        const marks = chart.locator('[data-chart="mark"]');
        assert.equal(await marks.count(), count, id);
        assert.equal(await chart.locator("tbody tr").count(), count, id);
        assert(await marks.evaluateAll(nodes => nodes.every(n =>
          !/NaN|Infinity/.test(n.getAttribute("d")) && n.getBBox().width > 0)), id);
        await marks.first().focus();
        const panel = chart.locator('[role="tooltip"]:visible');
        await panel.waitFor();
        assert((await panel.innerText()).includes(await chart.locator("tbody td").first().innerText()), id);
        if (id === "radar_chart") {
          await chart.getByRole("checkbox", { name: "Store A" }).uncheck();
          assert.equal(await chart.locator('[data-chart="mark"]:visible').count(), 6);
        }
        if (id === "sunburst_chart")
          assert.equal(await chart.locator("tbody td").first().innerText(), "66");
        if (id === "funnel_chart")
          assert.match(await chart.locator("tbody td").last().innerText(), /19.27%/);
      }
      chart = await preview("sankey", "cycle");
      assert.match(await chart.innerText(), /acyclic/);
      chart = await preview("treemap", "empty");
      assert.match(await chart.innerText(), /No data/);
      console.log("Chart interaction checks passed at", width);
    }
    assert.deepEqual(errors, []);
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exitCode = 1; });
