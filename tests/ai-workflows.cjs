const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({
      viewport: { width: process.argv.includes("--mobile") ? 390 : 1280, height: 840 },
    });
    page.setDefaultTimeout(7000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    async function example(path, key) {
      await page.goto(base + "/components/" + path + "/preview");
      const panel = page.locator('#reader [data-view="preview"]');
      await panel.locator('select[aria-label="Example"]').selectOption(key);
      const demo = panel.frameLocator("iframe").locator("#" + key);
      await demo.waitFor();
      console.log(key);
      return demo;
    }
    const show = (id, variant) => example("prompt/workflow_" + id, "workflow_" + id + "_" + variant);
    const canvas = await show("canvas", "pipeline");
    const x = canvas.locator('[data-node=ask]');
    const title = x.locator("[data-select]");
    const line = canvas.locator("[data-from] path").first();
    const initial = await line.getAttribute("d");
    assert(initial?.includes(" C"));
    await title.click();
    assert.equal(await title.getAttribute("aria-pressed"), "true");
    await title.press("ArrowRight");
    assert.equal(await x.getAttribute("data-x"), "10");
    assert.notEqual(await line.getAttribute("d"), initial);
    const lock = canvas.locator("[data-command=lock]");
    await lock.click();
    await title.press("ArrowRight");
    assert.equal(await x.getAttribute("data-x"), "10");
    await lock.click();
    await canvas.locator("[data-command=fit]").click();
    const zoom = canvas.locator("[data-zoom]");
    const before = await zoom.innerText();
    await canvas.locator("[data-command=in]").click();
    assert.notEqual(await zoom.innerText(), before);
    await canvas.locator("[data-command=fit]").click();
    assert.equal(await zoom.innerText(), before);
    const branch = await show("canvas", "branch");
    assert(await branch.locator("[data-command=lock]").isDisabled());
    assert.equal(await branch.locator("svg[data-from]").count(), 2);
    const ports = await show("connection", "ports");
    const out = ports.locator('[data-node=ask] [data-port=output]');
    const input = ports.locator('[data-node=reply] [data-port=input]');
    await out.click();
    await out.press("Escape");
    await input.click();
    assert.equal(await ports.locator("[data-from]").count(), 0);
    await out.dragTo(input);
    assert.equal(await ports.locator("[data-from=ask][data-to=reply]").count(), 1);
    const check = await show("connection", "validate");
    await check.locator("[data-node=reply] [data-port=output]").press("Enter");
    await check.locator("[data-node=ask] [data-port=input]").press("Enter");
    assert.equal(await check.locator("output").innerText(), "Start at Question instead.");
    assert.equal(await check.locator("[data-from]").count(), 0);
    await check.locator("[data-node=ask] [data-port=output]").click();
    await check.locator("[data-node=reply] [data-port=input]").click();
    assert.equal(await check.locator("output").innerText(), "Link accepted.");
    const details = await show("panel", "selection");
    await details.locator("[data-node=reply] [data-select]").click();
    assert.equal(await details.locator("output").innerText(), "reply");
    const toolbar = await show("toolbar", "actions");
    const run = toolbar.locator("[data-action=run]");
    await run.click();
    assert.equal(await toolbar.locator("output").innerText(), "Running locally");
    await run.press("ArrowRight");
    await page.keyboard.press("Enter");
    assert.equal(await toolbar.locator("output").innerText(), "Stopped");
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
