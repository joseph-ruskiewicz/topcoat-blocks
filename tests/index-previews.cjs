const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    page.setDefaultTimeout(8000);
    await page.goto(base + "/components");
    const cards = page.locator("#cards button.sample");
    await cards.first().waitFor();
    const total = parseInt(await page.locator(".catalog-info h2").textContent(), 10);
    while (await cards.count() < total) {
      const loaded = await cards.count();
      await cards.last().scrollIntoViewIfNeeded();
      await cards.nth(loaded).waitFor();
    }
    assert.equal(await cards.count(), total);
    const templates = await cards.evaluateAll(nodes => nodes
      .filter(node => !node.querySelector("iframe"))
      .map(node => node.innerHTML));
    assert.equal(new Set(templates).size, templates.length, "Repeated index illustration");
    // Equal dimensions keep subpixel differences between grid columns out of comparisons.
    const fixedGrid = await page.addStyleTag({ content: `
      #cards { grid-template-columns: repeat(3, 288px) !important }
      #cards article { opacity: 1 !important; transform: none !important; transition: none !important }
    ` });
    const seen = new Map();
    const duplicates = [];
    for (const card of await cards.all()) {
      const path = await card.evaluate(el => el.closest("article").querySelector("a").pathname);
      if (await card.locator("iframe").count()) {
        await card.scrollIntoViewIfNeeded();
        await card.frameLocator("iframe").locator(".fb-gallery[data-thumbnail]").waitFor();
      }
      const pixels = await card.screenshot({ animations: "disabled" });
      const key = pixels.toString("base64");
      if (seen.has(key)) duplicates.push([seen.get(key), path]);
      seen.set(key, path);
    }
    await fixedGrid.evaluate(el => el.remove());
    for (const width of [1280, 390]) {
      await page.setViewportSize({ width, height: 900 });
      const clipped = await cards.evaluateAll(nodes => nodes.filter(el =>
        el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1
      ).map(el => el.getAttribute("aria-label")));
      assert.deepEqual(clipped, [], "Overflow at " + width + "px: " + clipped.join(", "));
    }
    assert.deepEqual(duplicates, []);
    console.log(total, "distinct index previews");
  } finally {
    await browser.close();
  }
})();
