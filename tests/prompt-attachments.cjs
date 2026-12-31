const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";
const ids = ["attachment", "prompt_file_upload", "prompt_input"];

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage(process.argv.includes("--mobile")
      ? { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }
      : {});
    page.setDefaultTimeout(6000);
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(base + "/category/ai_input");
    const previews = new Set();
    for (const id of ids) {
      const card = page.locator('#cards article:has(a[href="/components/prompt/' + id + '"]) .sample');
      previews.add(await card.innerText());
    }
    assert.equal(previews.size, ids.length);
    for (const id of ids) {
      await page.goto(base + "/components/prompt/" + id + "/preview");
      const panel = page.locator('#reader [data-view="preview"]');
      await panel.locator('select[aria-label="Example"]').selectOption("prompt_attachments");
      for (const other of ids.filter(name => name !== id)) {
        await page.locator('.see-also a[href="/components/prompt/' + other + '/preview"]').waitFor();
      }
      const demo = panel.frameLocator("iframe").locator("#prompt_attachments");
      const send = demo.getByRole("button", { name: "Send message" });
      await send.waitFor();
      assert.equal(await send.isDisabled(), true, errors.join(", "));
      const chooser = page.waitForEvent("filechooser");
      await demo.getByText("Attach files", { exact: true }).click();
      await (await chooser).setFiles([
        { name: "keep.png", mimeType: "image/png", buffer: Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jRZkAAAAASUVORK5CYII=", "base64") },
        { name: "remove.txt", mimeType: "text/plain", buffer: Buffer.from("draft") },
      ]);
      await demo.locator("li img").evaluate(img => img.decode());
      await demo.getByRole("button", { name: "Remove remove.txt" }).click();
      const files = demo.locator("input[type=file]");
      assert.deepEqual(await files.evaluate(el => Array.from(el.files, f => f.name)), ["keep.png"]);
      await demo.locator('select[name=model]').selectOption("Advanced");
      await demo.locator('select[name=effort]').selectOption("High");
      await demo.locator("textarea").fill("Review this");
      await send.click();
      const receipt = demo.getByRole("status");
      assert.equal(await receipt.textContent(), "Sent locally\nAdvanced · High\nReview this\nkeep.png");
      assert.equal(await demo.locator("li").count(), 0);
      assert.equal(await files.evaluate(el => el.files.length), 0);
      assert.equal(await send.isDisabled(), true);
      await demo.locator("[data-slot=file-upload]").evaluate(zone => {
        const dataTransfer = new DataTransfer();
        dataTransfer.items.add(new File(["notes"], "notes.txt"));
        zone.dispatchEvent(new DragEvent("drop", { bubbles: true, dataTransfer }));
      });
      await send.click();
      assert.equal(await receipt.textContent(), "Sent locally\nCompact · Low\nnotes.txt");
      console.log(id, "passed");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
