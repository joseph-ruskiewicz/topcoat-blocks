const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({ permissions: ["clipboard-read", "clipboard-write"] });
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    for (const width of [1280, 320]) {
      await page.setViewportSize({width, height: 820});
      await page.goto(base + "/components/foundations/input_otp/preview");
      const picker = page.locator('#reader select[aria-label="Example"]');
      await picker.waitFor();
      const frame = page.frameLocator("#reader iframe");
      const cases = [
        ["digits", "12ab3456", "123456", ""],
        ["grouped", "012-345", "012345", "–"],
        ["pin", "a01234", "0123", ""],
        ["alphanumeric", "a7-B2 c9", "a7B2c9", "––"],
        ["letters", "a1B2c3D4e5F", "aBcDeF", ""],
        ["custom", "12·34·56", "123456", "··"],
        ["optional", "JOIN-24", "JOIN24", ""], ["disabled"], ["invalid"],
      ];
      assert.equal(await picker.locator("option").count(), cases.length);
      for (const [id, raw, expected, separators] of cases) {
        await picker.selectOption("otp-" + id);
        const example = frame.locator("#otp-" + id);
        await example.waitFor();
        assert.equal(await frame.locator("[data-example]:visible").count(), 1);
        assert(await example.evaluate(el => document.documentElement.scrollWidth <= innerWidth));
        const input = example.locator("input");
        assert.equal(await input.evaluate(n => n.required), id !== "optional");
        if (id === "disabled") {
          assert(await input.isDisabled());
          continue;
        }
        if (id === "invalid") {
          assert.equal(await input.getAttribute("aria-invalid"), "true");
          assert(await example.locator("#otp-error").isVisible());
          continue;
        }
        const cells = example.locator(".tf-otp-boxes > span");
        assert.equal(await cells.count(), expected.length);
        assert.equal((await example.locator(".tf-otp-boxes > i").allTextContents()).join(""), separators);
        await input.pressSequentially(raw);
        assert.equal(await input.inputValue(), expected);
        await input.fill("");
        await page.evaluate(value => navigator.clipboard.writeText(value), raw);
        await input.press("ControlOrMeta+v");
        assert.equal(await input.inputValue(), expected);
        assert.deepEqual(await cells.allTextContents(), [...expected]);
        assert(await input.evaluate(el => el.checkValidity()));
        assert.equal(await input.evaluate(el => {
          const form = document.createElement("form");
          form.append(el.cloneNode());
          return new FormData(form).get(el.name);
        }), expected);
        if (id === "grouped") {
          const box = await cells.nth(3).boundingBox();
          await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
          await input.press("9");
          assert.equal(await input.inputValue(), "012945");
        }
      }
    }
    assert.deepEqual(errors, []);
    console.log("All OTP variants passed at desktop and mobile widths");
  } finally {
    await browser.close();
  }
})();
