const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";
const path = "/components/foundations/input";
const variants = {
  text:"text", email:"email", tel:"tel", toggle:"password", copy:"text", password:"password",
  search:"search", url:"url", number:"number", date:"date", file:"file", required:"text",
  readonly:"text", disabled:"text", invalid:"email", combined:"password", rtl:"text",
};

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM});
  try {
    const page = await browser.newPage({permissions:["clipboard-read", "clipboard-write"]});
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.setDefaultTimeout(10000);
    const picker = page.locator('#reader select[aria-label="Example"]');
    const frame = page.frameLocator("#reader iframe");
    const related = page.getByRole("navigation", {name:"See also"});
    for (const width of [1280, 320]) {
      await page.setViewportSize({width, height:820});
      await page.goto(base + path);
      await picker.waitFor();
      assert.equal(await picker.locator("option").count(), Object.keys(variants).length);
      for (const [key, type] of Object.entries(variants)) {
        const id = "example-input-" + key;
        await picker.selectOption(id);
        const example = frame.locator("#" + id);
        await example.waitFor();
        const input = example.locator("input");
        assert.equal(await frame.locator("[data-example]:visible").count(), 1);
        assert.equal(await input.evaluate(el => el.type), type);
        assert(await input.evaluate(el => el.getBoundingClientRect().right <= innerWidth + 1), key);
        if (key === "combined" || key === "toggle") {
          await input.fill("demo-only");
          await example.getByRole("button", {name:"Show password"}).click();
          assert.equal(await input.getAttribute("type"), "text");
          await example.getByRole("button", {name:"Hide password"}).click();
          assert.equal(await input.getAttribute("type"), "password");
          if (key === "combined") {
            await example.getByRole("button", {name:"Copy value"}).click();
            await example.getByRole("button", {name:"Copied"}).waitFor();
            assert.equal(await page.evaluate(() => navigator.clipboard.readText()), "demo-only");
          }
        }
        if (key === "rtl") {
          const box = await input.boundingBox(), icon = await example.getByRole("button").boundingBox();
          assert(Math.abs(box.x - icon.x) < 5);
        }
        if (key === "required") assert(await input.evaluate(el => el.validity.valueMissing));
        if (key === "readonly") assert(await input.evaluate(el => el.readOnly));
        if (key === "disabled") assert(await input.isDisabled());
        if (key === "invalid") {
          for (const [value, invalid] of [["a@example.com",false],["bad",true]]) {
            await input.fill(value);
            assert.equal(await input.getAttribute("aria-invalid"), String(invalid));
            assert.equal(await example.locator("[role=alert]").isVisible(), invalid);
          }
        }
      }
      for (const tab of ["preview","source","usage","api"]) {
        await page.locator('#reader .view-tabs a[href$="/' + tab + '"]').click();
        await page.locator('#reader [data-view="' + tab + '"] ' + (tab === "preview" ? "iframe" : "code")).first().waitFor();
        assert.equal(await related.getByRole("link").count(), 3);
        assert(await related.evaluate(el => el.scrollWidth <= el.clientWidth + 1));
      }
    }
    for (const [label, id] of [["Input Group","input_group"],["Input OTP","input_otp"],["Field","field"]]) {
      await related.getByRole("link", {name:label}).click();
      await page.waitForURL(base + "/components/foundations/" + id + "/preview");
      await frame.locator("#" + id).waitFor();
      await page.goBack();
      await related.waitFor();
      await page.locator('#reader [data-view="api"] code').first().waitFor();
    }
    assert.deepEqual(errors, []);
    console.log("17 Input variations, all four tabs and three related links passed");
  } finally {
    await browser.close();
  }
})();
