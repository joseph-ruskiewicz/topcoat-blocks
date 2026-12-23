const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";

// The iframe can expose controls before its stylesheets finish loading.
async function waitForPreview(control) {
  await control.waitFor();
  const frame = await (await control.elementHandle()).ownerFrame();
  await frame.waitForLoadState("load");
}

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({ permissions: ["clipboard-read", "clipboard-write"] });
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.setDefaultTimeout(4000);
    for (const width of [1280, 320]) {
      await page.setViewportSize({ width, height: 820 });
      await page.goto(base + "/components/foundations/input_group/preview");
      await page.locator('#reader select[aria-label="Example"]').selectOption("group-copy");
      const field = page.frameLocator("#reader iframe");
      const editable = field.getByRole("textbox", { name: "Share link" });
      const copy = field.getByRole("button", { name: "Copy value" });
      const copied = field.getByRole("button", { name: "Copied" });
      await waitForPreview(editable);
      const bounds = await field.locator("#group-copy fieldset").boundingBox(), icon = await copy.boundingBox();
      assert(icon.x >= bounds.x && icon.x + icon.width <= bounds.x + bounds.width);
      assert(icon.y >= bounds.y && icon.y + icon.height <= bounds.y + bounds.height);
      await copy.click();
      await copied.waitFor();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), await editable.inputValue());
      await editable.fill("Updated link " + width);
      await copy.press("Enter");
      await copied.waitFor();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()), "Updated link " + width);
      await copy.waitFor();
      await page.goto(base + "/components/prompt/copy_button/usage");
      const usage = page.locator('#reader [data-view="usage"]');
      await usage.getByText("Copy from an editable input").waitFor();
      assert.match(await usage.innerText(), /input_group_copy_button/);
      assert.doesNotMatch(await usage.innerText(), /branch_picker|prompt_input|tool_call/);
      await page.goto(base + "/components/prompt/copy_button/preview");
      const frame = page.frameLocator("#reader iframe");
      async function check(label) {
        const input = frame.getByRole("textbox", { name: label });
        const button = frame.getByRole("button", { name: "Copy " + label.toLowerCase() });
        await waitForPreview(input);
        const value = await input.inputValue();
        assert(await input.evaluate(el => el.readOnly));
        const field = await input.boundingBox(), icon = await button.boundingBox();
        assert(icon.x >= field.x && icon.x + icon.width <= field.x + field.width + 1);
        assert(icon.y >= field.y - 1 && icon.y + icon.height <= field.y + field.height + 1);
        await button.click();
        await frame.getByRole("button", { name: "Copied" }).waitFor();
        assert.equal(await page.evaluate(() => navigator.clipboard.readText()), value);
        return value;
      }
      await check("Invite link");
      await page.locator("#reader select").selectOption("copy_button_generated");
      const previous = await frame.getByRole("textbox", { name: "Share link" }).inputValue();
      await frame.getByRole("button", { name: "New link" }).click();
      await frame.locator('input[aria-label="Share link"][value="https://example.com/share/M4X-P1C"]').waitFor();
      assert.notEqual(await check("Share link"), previous);
    }
    assert.deepEqual(errors, []);
    console.log("Verified input layout and clipboard values on desktop and mobile");
  } finally {
    await browser.close();
  }
})();
