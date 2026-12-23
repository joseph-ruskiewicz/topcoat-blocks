const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM});
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(8000);
    await page.goto(base + "/components/foundations/input_group/preview");
    const picker = page.locator('#reader select[aria-label="Example"]');
    const frame = page.frameLocator("#reader iframe");
    const group = frame.locator(".tf-input_group:visible");
    for (const width of [1280, 320]) {
      await page.setViewportSize({width, height:820});
      for (const id of ["address","search","price","notes","invalid","disabled","rtl"]) {
        await picker.selectOption("group-" + id);
        await frame.locator("#group-" + id).waitFor();
        assert(await group.evaluate(el => el.scrollWidth <= el.clientWidth + 1 && el.getBoundingClientRect().right <= innerWidth + 1), id);
        const input = group.locator("input,textarea").first();
        if (id === "address") {
          await group.getByText("https://").click();
          assert(await input.evaluate(el => el.matches(":focus")));
          assert.equal(await group.evaluate(el => getComputedStyle(el).outlineStyle), "solid");
          assert((await group.getByText("https://").boundingBox()).x < (await input.boundingBox()).x);
        } else if (id === "price") {
          await group.locator("select").selectOption("EUR");
          assert.equal(await group.locator("select").inputValue(), "EUR");
        } else if (id === "notes") {
          await input.fill("Test");
          const button = group.getByRole("button");
          const box = await input.boundingBox();
          assert((await button.boundingBox()).y >= box.y + box.height - 1);
          assert((await group.getByText("Notes").boundingBox()).y < box.y);
          await button.click();
          assert.equal(await input.inputValue(), "");
        } else if (id === "disabled") {
          assert(await input.isDisabled() && await group.locator("select").isDisabled());
        } else if (id === "invalid") {
          await input.focus();
          const color = () => group.evaluate(el => getComputedStyle(el).borderColor);
          const invalid = await color();
          await input.evaluate(el => el.removeAttribute("aria-invalid"));
          assert.notEqual(await color(), invalid);
          await input.evaluate(el => el.setAttribute("aria-invalid","true"));
        } else if (id === "rtl") {
          const box = await input.boundingBox(), copy = await group.getByRole("button").boundingBox();
          assert(Math.abs(box.x - copy.x) < 6 && copy.width <= await input.evaluate(el => parseFloat(getComputedStyle(el).paddingLeft)), "RTL action placement");
        }
      }
    }
    console.log("Input Group passed at desktop and mobile widths");
  } finally {
    await browser.close();
  }
})();
