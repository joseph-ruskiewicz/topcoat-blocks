const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    // Check the first response, before client scripts can repair a wrong page.
    const page = await browser.newPage({ javaScriptEnabled: false });
    const paths = [];
    for (const gallery of ["/components", "/blocks"]) {
      await page.goto(base + gallery);
      const before = paths.length;
      for (const href of await page.locator("#cards article a").evaluateAll(links => links.map(a => a.pathname))) {
        for (const tab of ["preview", "source", "usage", "api"]) paths.push([href + "/" + tab, tab]);
      }
      const total = parseInt(await page.locator(".catalog-info h2").textContent(), 10);
      assert(total > 0 && paths.length - before === total * 4);
    }
    const queue = [...paths];
    async function worker() {
      while (queue.length) {
        const [path, tab] = queue.pop();
        const res = await page.request.get(base + path);
        assert.equal(res.status(), 200, path);
        const body = await res.text();
        assert(body.includes('data-initial-path="' + path + '"'), path);
        assert(body.includes('data-view="' + tab + '"'), path);
        assert.match(body, /<div class="results" hidden/, path);
        assert(!body.includes("UI components for Topcoat</h1>"), path);
        assert(body.includes('rel="canonical" href="https://topcoat-blocks.dev' + path + '"'), path);
        const panel = body.split('data-view="' + tab + '">')[1].split('<div class="results"')[0];
        assert(panel.includes(tab === "preview" ? "<iframe" : "<pre><code>"), path);
        await res.dispose();
      }
    }
    await Promise.all(Array.from({ length: 4 }, worker));
    console.log("Verified", paths.length, "server-rendered component tabs");
    for (const [path, selector, text] of [
      ["/components/foundations/accordion", "h1", "Accordion"],
      ["/blocks", "h1", "All blocks"],
      ["/category/block_commerce", "h1", "Commerce"],
      ["/category/charts", "h1", "Charts"],
      ["/category/chart_components", "h1", "Chart Components"],
      ["/category/chart_utilities", "h1", "Chart Utilities"],
      ["/category/ai", "h1", "AI Conversation"],
      ["/category/ai_input", "h1", "AI Input"],
      ["/category/ai_output", "h1", "AI Output"],
      ["/category/ai_agents", "h1", "AI Agents & Tools"],
      ["/category/ai_reasoning", "h1", "AI Reasoning"],
      ["/category/ai_diagnostics", "h1", "AI Diagnostics"],
      ["/category/ai_development", "h1", "AI Development"],
      ["/category/ai_voice", "h1", "AI Voice & Audio"],
      ["/category/ai_workflows", "h1", "AI Workflows"],
      ["/docs/start", "#reader", "Start a Topcoat app"],
      ["/docs/install", "#reader", "Install the CLI"],
      ["/docs/skill", "#reader", "Automatic updates"],
      ["/docs/themes", "#reader", "corner radius"],
      ["/docs?library=graph", "#title", "Graph"],
      ["/themes?library=select", "#title", "Select"],
      ["/playground?library=canvas", "#title", "Canvas"],
    ]) {
      const response = await page.goto(base + path, { waitUntil: "domcontentloaded" });
      assert.equal(response.status(), 200, path);
      const target = page.locator(selector).first();
      assert(await target.isVisible() && (await target.innerText()).includes(text), path);
    }
    const client = await browser.newPage();
    const errors = [];
    client.on("pageerror", e => errors.push(e.message));
    const accordion = base + "/components/foundations/accordion";
    await client.goto(accordion);
    await client.reload();
    await client.locator("#reader select").waitFor();
    await client.evaluate(() => window.sameDocument = true);
    await client.locator('.view-tabs a[href$="/usage"]').click();
    await client.locator('[data-view="usage"] code').first().waitFor();
    await client.goBack();
    await client.locator('[data-view="preview"] iframe').waitFor();
    await client.locator('a[data-page="docs"]').click();
    await client.locator('#reader [data-guide="start"]').waitFor();
    assert(await client.evaluate(() => window.sameDocument));
    await client.locator('a[data-page="components"]').click();
    await client.locator('button[data-category="foundations"]').click();
    await client.locator('.subitems a[href="/components/foundations/combobox"]').click();
    const preview = client.locator('#reader [data-view="preview"]');
    await preview.locator("select").selectOption("combobox-clear");
    await client.frameLocator("#reader iframe").locator("#combobox-clear").waitFor();
    assert.doesNotMatch(await preview.innerText(), /Loading…/);
    await client.locator('.view-tabs a[href$="/api"]').click();
    await client.locator('.view-tabs a[href$="/preview"]').click();
    assert.doesNotMatch(await preview.innerText(), /Loading…/);
    assert(await client.evaluate(() => window.sameDocument));
    await client.goto(base + "/components/foundations/separator");
    await client.locator('#reader select').selectOption("separator-vertical");
    const frame = client.frameLocator("#reader iframe");
    const gap = selector => frame.locator(selector).evaluate(el => getComputedStyle(el).gap);
    assert.equal(await gap("#separator-vertical > div"), "12px");
    await client.locator('#reader select').selectOption("separator-default");
    assert.equal(await gap("#separator-default > div"), "8px");
    assert.deepEqual(errors, []);
    console.log("Direct routes, reload, browser history, client navigation and separator spacing passed");
  } finally {
    await browser.close();
  }
})();
