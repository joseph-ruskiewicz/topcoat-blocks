const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";
(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.setDefaultTimeout(12000);
    const frame = page.frameLocator("#reader iframe");
    async function sample(id, variant) {
      await page.goto(base + "/components/prompt/" + id + "/preview");
      const key = id + "_" + variant;
      await page.locator('#reader select[aria-label="Example"]').selectOption(key);
      const root = frame.locator("#" + key);
      await root.waitFor();
      return root.locator(".max-w-xl").first();
    }
    for (const width of [1280, 375]) {
      await page.setViewportSize({width, height: 800});
      const restore = await sample("checkpoint","restore");
      await restore.getByRole("button", {name: "Restore", exact: true}).click();
      await restore.getByText(/wildflowers/).waitFor();
      await restore.getByRole("button", {name: "Undo restore"}).click();
      assert(await restore.getByText(/wildflowers/).isHidden());
      const locked = await sample("checkpoint","locked");
      assert(await locked.getByRole("button").isDisabled());
      for (const multiple of [false, true]) {
        const form = await sample("questionnaire", multiple ? "multiple" : "single");
        await form.getByText("Web page").click();
        await form.getByRole("button", {name: "Confirm"}).click();
        assert.equal(await form.locator("output").innerText(), multiple ? "PDF, HTML" : "HTML");
      }
      const pick = await sample("model_selector","effort");
      await pick.locator("select[name=model]").selectOption("Advanced");
      await pick.locator("select[name=effort]").selectOption("High");
      await pick.locator("output").filter({hasText:"High"}).waitFor();
      assert.deepEqual(await pick.locator("output").allTextContents(), ["Advanced", "High"]);
      const plan = await sample("plan","active");
      assert.equal(await plan.locator("progress").getAttribute("value"),"1");
      assert.equal(await plan.locator("progress").getAttribute("max"),"3");
      const queue = await sample("queue","blocked");
      const done = queue.getByText("Check the changelog");
      assert(await done.isHidden());
      await queue.locator("summary").filter({hasText:"Completed"}).click();
      await done.waitFor();
      for (const [id, variant, text] of [
        ["trace","running","Read examples.md"], ["task","running","Read 16 links"],
        ["subagent","running","Verify accessible names"], ["stack_trace","frames","config.rs:42"],
        ["test_results","failure","Expected $18.00"],
      ]) {
        const root = await sample(id, variant);
        const content = root.getByText(text).first();
        await content.waitFor();
        const summary = root.locator("summary").first();
        await summary.click();
        assert(await content.isHidden(), id);
        await summary.press("Enter");
        await content.waitFor();
        assert(await root.evaluate(n => n.scrollWidth <= n.clientWidth + 1), id);
      }
      console.log("AI examples passed at", width);
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
