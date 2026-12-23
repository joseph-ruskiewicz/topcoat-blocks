const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";
const path = "/components/foundations/input";
const variants = {
  text:"text", email:"email", tel:"tel", password:"password",
  search:"search", url:"url", number:"number", date:"date", file:"file", required:"text",
  readonly:"text", disabled:"text", invalid:"email", rtl:"text",
};

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM});
  try {
    const page = await browser.newPage();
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
        assert.equal(await example.locator("button").count(), 0);
        if (key === "rtl") assert(await input.evaluate(el => getComputedStyle(el).direction === "rtl"));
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
        if (tab === "usage" || tab === "api")
          assert.doesNotMatch(await page.locator('#reader [data-view="' + tab + '"]').innerText(), /password_toggle|copy_button/);
        assert.equal(await related.getByRole("link").count(), 4);
        assert(await related.evaluate(el => el.scrollWidth <= el.clientWidth + 1));
      }
    }
    const family = {input:"Input", input_group:"Input Group", input_otp:"Input OTP", field:"Field"};
    const preview = id => "/components/foundations/" + id + "/preview";
    for (const id of Object.keys(family)) {
      await page.goto(base + preview(id));
      const siblings = Object.keys(family).filter(other => other !== id);
      for (const tab of ["preview","source","usage","api"]) {
        await page.locator('#reader .view-tabs a[href$="/' + tab + '"]').click();
        await related.waitFor();
        const links = related.getByRole("link");
        assert.deepEqual((await links.allTextContents()).slice(0, 3), siblings.map(other => family[other]));
        assert.deepEqual(await links.evaluateAll(nodes => nodes.slice(0, 3).map(a => a.pathname)), siblings.map(preview));
        assert(await related.evaluate(el => el.scrollWidth <= el.clientWidth + 1));
      }
      for (const other of siblings) {
        await related.getByRole("link", {name:family[other], exact:true}).click();
        await page.waitForURL(base + preview(other));
        await frame.locator("#" + other).waitFor();
        await page.goBack();
        await page.waitForURL(base + "/components/foundations/" + id + "/api");
        await page.locator('#reader [data-view="api"] code').first().waitFor();
      }
    }
    assert.deepEqual(errors, []);
    console.log("14 Input variations and 12 mutual links across four components passed");
  } finally {
    await browser.close();
  }
})();
