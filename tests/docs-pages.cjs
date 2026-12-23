const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    for (const mobile of [false, true]) {
      const context = await browser.newContext(mobile
        ? { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }
        : {});
      const errors = new Set(), links = new Set();
      const page = await context.newPage();
      page.setDefaultTimeout(6000);
      page.on("pageerror", e => errors.add(page.url() + " " + e.message));
      page.on("response", r => {
        if (r.status() >= 400) errors.add(r.status() + " " + r.url());
      });
      page.on("requestfailed", r => {
        const failure = r.failure().errorText;
        if (failure !== "net::ERR_ABORTED") errors.add(failure + " " + r.url());
      });
      const collectLinks = async selector => {
        const paths = await page.locator(selector).evaluateAll(nodes => nodes
          .filter(a => a.origin === location.origin && !a.hidden)
          .map(a => a.pathname + a.search));
        for (const path of paths) links.add(path);
      };
      async function check(path, run) {
        try {
          await page.goto(base + path, { waitUntil: "domcontentloaded" });
          await run();
          assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
            "Horizontal overflow");
        } catch (e) {
          errors.add(path + " " + e.message.slice(0, 200));
        }
      }
      await page.goto(base + "/docs/start");
      const docs = await page.locator(".doc-menu a").evaluateAll(nodes =>
        nodes.map(a => [a.pathname, a.textContent]));
      assert(docs.length);
      for (const [path, title] of docs) {
        await check(path, async () => {
          await page.locator("#reader .prose > p").first().waitFor();
          assert.equal(await page.locator("#catalog h1").innerText(), title);
          assert.equal(await page.locator('.doc-menu [aria-current=page]').getAttribute("href"), path);
          await collectLinks("#reader a[href]");
          const embed = page.frameLocator("#reader iframe");
          if (path === "/docs/themes") {
            await embed.locator("#palette").waitFor();
            await embed.frameLocator("#preview").locator(".tb-select .options").waitFor();
          } else {
            const snippets = await page.locator("#reader [data-slot=code-block] code:visible").allTextContents();
            assert(snippets.length && snippets.every(s => s.trim()), "Missing commands");
          }
          if (path === "/docs/install") {
            await embed.locator("#features input").first().waitFor({ state: "attached" });
            await embed.locator("#all").click();
            assert.match(await embed.locator("#commands").innerText(), /topcoat-blocks add all/);
          }
        });
      }
      for (const [path] of docs) {
        await page.locator('.doc-menu a[href="' + path + '"]').click();
        assert.equal(page.url(), base + path);
        await page.locator("#reader .prose").waitFor();
      }
      await page.goto(base + "/docs");
      await page.locator("#guide").waitFor();
      const libraries = await page.locator("#catalog a").evaluateAll(nodes => nodes.map(a => a.search));
      assert(libraries.length);
      for (const query of libraries) {
        await check("/docs" + query, async () => {
          await page.locator("#guide").waitFor();
          assert.equal(await page.locator("#catalog [aria-current=page]").getAttribute("href"), "/docs" + query);
          const component = await page.locator("#modules button").first().textContent();
          assert((await page.locator("#commands").innerText()).includes(component));
          assert((await page.locator("#usage").innerText()).trim());
          await collectLinks("#guide a[href], #open");
        });
      }
      const queue = [...links];
      async function verifyLinks() {
        while (queue.length) {
          const path = queue.pop();
          const response = await context.request.get(base + path);
          if (!response.ok() || !(await response.body()).length) errors.add(response.status() + " " + path);
          await response.dispose();
        }
      }
      await Promise.all(Array.from({ length: 4 }, verifyLinks));
      console.log(mobile ? "Mobile" : "Desktop", docs.length, "docs,", libraries.length,
        "libraries,", links.size, "local links,", errors.size, "errors");
      if (errors.size) {
        console.error([...errors]);
        process.exitCode = 1;
      }
      await context.close();
    }
  } finally {
    await browser.close();
  }
})();
