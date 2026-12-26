const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";
const variants = ["input", "horizontal", "responsive", "phone", "password", "validation",
  "textarea", "select", "checkbox", "radio", "switch", "slider", "group", "choice", "fieldset"];

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(10000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    await page.goto(base + "/components/foundations/field/preview");
    const picker = page.locator('#reader select[aria-label="Example"]');
    await picker.waitFor();
    const frame = page.frameLocator("#reader iframe");
    assert.equal(await picker.locator("option").count(), variants.length);
    for (const width of [1440, 320]) {
      await page.setViewportSize({width, height:900});
      for (const key of variants) {
        const id = "example-field-" + key;
        await picker.selectOption(id);
        const example = frame.locator("#" + id);
        await example.waitFor();
        assert.equal(await frame.locator("[data-example]:visible").count(), 1);
        assert(await example.evaluate(el => {
          const doc = el.ownerDocument;
          return doc.documentElement.scrollWidth <= doc.documentElement.clientWidth + 1 &&
            [...el.querySelectorAll("input,textarea,select")].every(c => c.labels.length) &&
            [...el.querySelectorAll("[aria-describedby],[aria-labelledby]")].every(c =>
              (c.getAttribute("aria-describedby") || c.getAttribute("aria-labelledby"))
                .split(" ").every(ref => el.contains(doc.getElementById(ref))));
        }), key + " at " + width);
        const control = example.locator("input,textarea,select").first();
        if (["input","horizontal","responsive"].includes(key)) {
          const label = example.locator("label");
          await label.click();
          assert(await control.evaluate(el => el.matches(":focus")));
          const a = await label.boundingBox(), b = await control.boundingBox();
          const row = key === "horizontal" || (key === "responsive" && width > 320);
          assert(row ? a.x + a.width < b.x : a.y + a.height < b.y, key + " layout " + width);
        } else if (key === "validation") {
          for (const [value, invalid] of [["https://example.com", false], ["example.com", true]]) {
            await control.fill(value);
            assert.equal(await control.getAttribute("aria-invalid"), String(invalid));
            assert.equal(await control.getAttribute("aria-describedby"), invalid ? "website-error" : null);
            assert.equal(await example.locator("#website-error").isVisible(), invalid);
          }
        } else if (key === "checkbox" || key === "switch" || key === "choice") {
          const before = await control.isChecked();
          await example.locator("label").click();
          assert.equal(await control.isChecked(), !before);
        } else if (key === "radio") {
          await example.getByText("Express").click();
          assert(await example.getByRole("radio", {name:"Express"}).isChecked());
        } else if (key === "slider") {
          await control.press("ArrowRight");
          assert.equal(await example.locator("output").innerText(), await control.inputValue());
        } else if (key === "group") {
          await example.getByText(".dev", {exact:true}).click();
          assert(await control.evaluate(el => el.matches(":focus")));
        } else if (key === "select") {
          await control.selectOption("Support");
          assert.equal(await control.inputValue(), "Support");
        } else if (key === "fieldset") {
          await example.getByRole("group", {name:"Shipping address"}).waitFor();
          assert.equal(await example.locator("input").count(), 3);
        }
      }
    }
    assert.deepEqual(errors, []);
    console.log("All 15 Field examples passed at desktop and mobile widths");
  } finally {
    await browser.close();
  }
})();
