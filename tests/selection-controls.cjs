const assert = require("node:assert/strict");
const {chromium} = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROMIUM});
  try {
    const page = await browser.newPage({reducedMotion:"reduce"});
    page.setDefaultTimeout(8000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    const picker = page.locator('#reader select[aria-label="Example"]');
    const frame = page.frameLocator("#reader iframe");
    const counts = {checkbox:12, checkbox_group:10, radio_group:14, switch:11};
    for (const [name,count] of Object.entries(counts)) {
      await page.goto(base + "/components/foundations/" + name + "/preview");
      await picker.waitFor();
      const ids = await picker.locator("option").evaluateAll(nodes => nodes.map(el => el.value));
      assert.equal(ids.length, count);
      await page.locator('.see-also a[href$="/field/preview"]').waitFor();
      for (const width of [1280,320]) {
        await page.setViewportSize({width,height:840});
        for (const id of ids) {
          await picker.selectOption(id);
          const sample = frame.locator("#" + id);
          await sample.waitFor();
          const inputs = sample.locator("input");
          const first = inputs.first();
          const checked = sample.locator("input:checked");
          assert.equal(await frame.locator("[data-example]:visible").count(), 1);
          assert(await sample.evaluate(el => el.scrollWidth <= el.clientWidth+1 &&
            el.getBoundingClientRect().right <= innerWidth+1 &&
            [...el.querySelectorAll("input")].every(item => item.labels.length || item.ariaLabel)), id+" at "+width);
          if (width === 320) continue;
          if (id.endsWith("-disabled-group")) {
            assert.equal(await inputs.count(), await sample.locator("input:disabled").count());
          } else if (id.endsWith("-required")) {
            const valid = () => sample.locator("form").evaluate(el => el.checkValidity());
            assert.equal(await valid(),false,id);
            await first.click();
            assert(await valid(),id);
            await sample.locator("button").click();
            assert.equal(await sample.locator("output").innerText(), "Confirmed",id);
          } else if (id.endsWith("-invalid")) {
            assert.equal(await first.getAttribute("aria-invalid"), "true");
            await sample.getByRole("alert").waitFor();
          } else if (id.endsWith("-cards") || id.endsWith("-card")) {
            await sample.locator("strong").last().click();
            assert.equal(await inputs.last().isChecked(), id !== "checkbox-cards", id);
          } else if (id.endsWith("-all") || id.endsWith("-table")) {
            if (id.endsWith("-all")) assert(await first.evaluate(el => el.indeterminate),id);
            await first.click();
            assert.equal(await checked.count(), await inputs.count(),id);
            await inputs.last().press("Space");
            assert(await first.evaluate(el => el.indeterminate));
            assert(!await first.isChecked());
            await first.click();
            await first.click();
            assert.equal(await checked.count(),0);
            assert.match(await page.locator(".preview-events").innerText(), /None/);
          } else if (id === "checkbox-mixed") {
            assert(await first.evaluate(el => el.indeterminate &&
              getComputedStyle(el.parentElement.lastElementChild).opacity === "1"));
            await first.press("Space");
            assert(!await first.evaluate(el => el.indeterminate));
          } else if (id === "checkbox_group-min") {
            assert(!await first.evaluate(el => el.checkValidity()));
            await inputs.last().click();
            assert(await first.evaluate(el => el.checkValidity()));
          } else if (id === "checkbox_group-max") {
            await inputs.nth(1).click();
            await inputs.last().click();
            assert.equal(await checked.count(), 2);
          } else if (id === "checkbox_group-disabled") {
            await first.click();
            assert(!await inputs.last().isChecked());
            assert(await inputs.last().isDisabled());
          } else if (id === "radio_group-default") {
            assert(await first.isChecked());
            await first.press("ArrowDown");
            assert(await inputs.last().isChecked());
            assert.equal(await checked.count(),1);
          } else if (id === "radio_group-plans") {
            await sample.getByText("Pro",{exact:true}).click();
            assert.equal(await sample.locator("output").innerText(),"$24 / month");
          } else if (id === "switch-sizes") {
            assert.deepEqual(await inputs.evaluateAll(nodes => nodes.map(el => el.offsetWidth)),[28,32,44]);
          } else if (id === "switch-rtl" || id === "switch-default") {
            const x = () => first.evaluate(el => el.nextElementSibling.getBoundingClientRect().x);
            const start = await x();
            await first.press("Space");
            assert.equal(await x()-start, id === "switch-rtl" ? -14 : 14);
          }
        }
      }
      await page.locator('#reader .view-tabs a[href$="/usage"]').click();
      const titles = page.locator('#reader [data-view="usage"] h3');
      await titles.first().waitFor();
      assert.equal(await titles.count(), count);
    }
    // Verify what an app receives, including resets and disabled values.
    const formPage = await browser.newPage();
    formPage.on("pageerror", error => errors.push(error.message));
    await formPage.setContent(`<form>
      <fieldset class="tf-checkbox_group" data-name="topics" data-min="1" data-max="2">
        <input type="checkbox" data-select-all name="parent">
        <input type="checkbox" value="one" checked>
        <input type="checkbox" value="two">
        <input type="checkbox" value="three">
        <input type="checkbox" value="four" disabled checked>
      </fieldset>
      <fieldset class="tf-radio_group" data-radio-name="plan" data-radio-default="basic" data-required="true">
        <input type="radio" value="basic">
        <input type="radio" value="pro">
      </fieldset>
    </form>`);
    await formPage.addScriptTag({url:base + "/foundations/foundations.js"});
    const form = formPage.locator("form");
    const data = () => form.evaluate(el => [...new FormData(el)]);
    const initial = [["topics","one"],["plan","basic"]];
    assert.deepEqual(await data(), initial);
    const parent = form.locator("[data-select-all]");
    await parent.click();
    await form.locator('[value="pro"]').click();
    assert.deepEqual(await data(), [["topics","one"],["topics","two"],["plan","pro"]]);
    await parent.click();
    assert(!await form.evaluate(el => el.checkValidity()));
    await form.evaluate(el => el.reset());
    assert.deepEqual(await data(), initial);
    assert(await parent.evaluate(el => el.indeterminate));
    assert.deepEqual(errors, []);
    console.log("47 selection examples passed at desktop and mobile widths");
  } finally {
    await browser.close();
  }
})();
