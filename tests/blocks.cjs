const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";
const mobile = process.argv.includes("--mobile");

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({ viewport: {width:mobile ? 390 : 1280,height:850} });
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.setDefaultTimeout(6000);
    await page.goto(base + "/components");
    await page.locator('[data-page="blocks"]').click();
    await page.locator('#cards a[href^="/blocks/"]').first().waitFor();
    assert.equal(await page.locator(".catalog-info h2").innerText(),"25 blocks");
    await page.locator("#cards article").last().scrollIntoViewIfNeeded();
    const cards = page.locator("#cards .catalog-caption a:first-child");
    await cards.nth(12).waitFor({ state: "attached" });
    await page.locator("#cards article").last().scrollIntoViewIfNeeded();
    await cards.nth(24).waitFor({ state: "attached" });
    const paths = await cards.evaluateAll(nodes => nodes.map(n=>n.pathname));
    assert.equal(new Set(paths).size,25);
    assert.equal(await page.locator("#cards .catalog-section").count(),7);
    await cards.first().click();
    for (const path of paths) {
      assert(path.startsWith("/blocks/"));
      const legacy = path.replace("/blocks/","/components/");
      const response = await page.request.get(base + legacy + "/usage",{maxRedirects:0});
      assert.equal(response.status(),307);
      assert.equal(response.headers().location,path+"/usage");
      await page.goto(base + path + "/preview");
      const panel = page.locator('[data-view="preview"]');
      const picker = panel.locator("select");
      await picker.waitFor();
      const options = await picker.locator("option").evaluateAll(nodes=>nodes.map(n=>n.value));
      assert.equal(options.length,3);
      const frame = panel.frameLocator("iframe");
      const content = new Set();
      for (const key of options) {
        await picker.selectOption(key);
        const main = frame.locator("#"+key);
        await main.waitFor();
        assert.equal(await frame.locator("main:visible").count(),1,key);
        content.add(await main.innerText());
        assert(await main.evaluate(el => el.scrollWidth <= el.clientWidth+2),key+" overflows");
      }
      assert.equal(content.size,3,path);
      if (!mobile && path === paths[0]) {
        await panel.getByText("Full screen",{exact:true}).click();
        await panel.getByText("Exit full screen",{exact:true}).click();
      }
      assert(await panel.locator(".block-parts a").count());
      assert(await page.locator('nav[aria-label="See also"] a').count());
      assert(await page.evaluate(()=>document.body.scrollWidth<=innerWidth),path);
      console.log(path);
    }
    assert.deepEqual(errors,[]);
  } finally {
    await browser.close();
  }
})();
