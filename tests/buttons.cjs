const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM});
  try {
    const page = await browser.newPage({permissions:["clipboard-read","clipboard-write"]});
    page.setDefaultTimeout(8000);
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    const picker = page.locator('#reader select[aria-label="Example"]');
    const frame = page.frameLocator("#reader iframe");
    const counts = {button:15, button_group:14, toggle_group:7};
    for (const [name, count] of Object.entries(counts)) {
      await page.goto(base + "/components/foundations/" + name + "/preview");
      await picker.waitFor();
      const ids = await picker.locator("option").evaluateAll(nodes => nodes.map(el => el.value));
      assert.equal(ids.length, count);
      for (const sibling of Object.keys(counts)) {
        if (sibling !== name) await page.locator('.see-also a[href$="/' + sibling + '/preview"]').waitFor();
      }
      for (const width of [1280, 320]) {
        await page.setViewportSize({width, height:820});
        for (const id of ids) {
          await picker.selectOption(id);
          const sample = frame.locator("#" + id);
          await sample.waitFor();
          assert.equal(await frame.locator("[data-example]:visible").count(), 1, id);
          assert(await sample.evaluate(el => el.scrollWidth <= el.clientWidth + 1 &&
            el.getBoundingClientRect().right <= innerWidth + 1), id + " overflow at " + width);
          const buttons = sample.locator("button");
          if (id === "button-icons" || id === "button-sizes") {
            assert.deepEqual(await buttons.evaluateAll(nodes => nodes.map(el => el.offsetHeight)), [24,32,36,40]);
          }
          if (id === "button-leading" || id === "button-trailing") {
            const pad = await buttons.evaluate(el => {
              const css = getComputedStyle(el);
              return [css.paddingInlineStart, css.paddingInlineEnd];
            });
            assert.deepEqual(pad, id === "button-leading" ? ["12px","16px"] : ["16px","12px"]);
          }
          if (width === 320) continue;
          if (id === "button-loading") {
            await buttons.click();
            assert(await buttons.isDisabled());
            await buttons.locator("svg").waitFor();
            await sample.getByText("Saved").waitFor();
            await sample.getByText("Save draft").waitFor();
            assert(await buttons.isEnabled());
          } else if (id === "button_group-basic") {
            await buttons.last().click();
            assert.equal(await sample.locator("output").innerText(), "3 / 5");
            assert.match(await page.locator(".preview-events").innerText(), /Next/);
          } else if (id === "button_group-vertical") {
            await buttons.first().click();
            assert.equal(await buttons.nth(1).innerText(), "110%");
            assert.equal(await buttons.evaluateAll(nodes => new Set(nodes.map(el => el.offsetWidth)).size), 1);
          } else if (id === "button_group-input") {
            await sample.locator("input").fill("at");
            await buttons.click();
            assert.equal(await sample.locator("output").innerText(), "Atlas");
          } else if (["button_group-split", "button_group-dropdown", "button_group-popover"].includes(id)) {
            await sample.locator("[popovertarget]").first().click();
            const popup = sample.locator("[popover]").first();
            await popup.waitFor();
            await page.keyboard.press("Escape");
            await popup.waitFor({state:"hidden"});
          } else if (id === "button_group-select") {
            await sample.locator("select").selectOption("JSON");
            const download = page.waitForEvent("download");
            await buttons.click();
            assert.equal((await download).suggestedFilename(), "projects.json");
          } else if (name === "toggle_group" && id !== "toggle_group-disabled") {
            const inputs = sample.locator("input");
            const checked = sample.locator("input:checked");
            const multiple = id.endsWith("-multiple") || id.endsWith("-required-many");
            await inputs.nth(1).press("Space");
            assert(await inputs.nth(1).isChecked());
            assert.equal(await checked.count(), multiple ? 2 : 1, id);
            if (multiple) await inputs.first().press("Space");
            await inputs.nth(1).press("Space");
            if (id.endsWith("-alignment") || id.endsWith("-required-many")) assert(await inputs.nth(1).isChecked());
            if (id.endsWith("-optional")) {
              assert.equal(await checked.count(), 0);
              assert.match(await page.locator(".preview-events").innerText(), /None/);
            }
          }
        }
      }
      await page.locator('#reader .view-tabs a[href$="/usage"]').click();
      const titles = page.locator('#reader [data-view="usage"] h3');
      await titles.first().waitFor();
      assert.equal(await titles.count(), count);
    }
    // Exercise the installed script with real form submission and reset semantics.
    const ref = await (await page.request.get(base + "/modules/foundations/toggle_group.json")).json();
    const formPage = await browser.newPage();
    formPage.on("pageerror", error => errors.push(error.message));
    await formPage.setContent(`<form>
      <div class="tf-toggle_group" data-required="true" data-multiple="false">
        <input type="checkbox" name="view" value="old" disabled>
        <input type="checkbox" name="view" value="list">
        <input type="checkbox" name="view" value="grid">
      </div>
    </form>`);
    await formPage.addScriptTag({content:ref.assets.javascript});
    const form = formPage.locator("form");
    const values = () => form.evaluate(el => new FormData(el).getAll("view"));
    assert.equal(await form.evaluate(el => el.checkValidity()), false);
    await form.locator('[value="list"]').check();
    assert(await form.evaluate(el => el.checkValidity()));
    await form.locator('[value="grid"]').check();
    assert.deepEqual(await values(), ["grid"]);
    await form.evaluate(el => el.reset());
    assert.deepEqual(await values(), []);
    assert.equal(await form.evaluate(el => el.checkValidity()), false);
    assert.deepEqual(errors, []);
    console.log("36 button and group previews verified at desktop and mobile widths");
  } finally {
    await browser.close();
  }
})();
