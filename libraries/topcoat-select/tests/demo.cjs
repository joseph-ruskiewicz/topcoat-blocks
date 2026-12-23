const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const context = await browser.newContext({
        viewport: { width: 1360, height: 940 },
      }),
      p = await context.newPage();
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.on("response", (r) => {
      if (r.status() >= 400) console.log(r.url(), r.status());
    });
    p.setDefaultTimeout(6000);
    const base = process.argv[2] || "http://127.0.0.1:39541/select";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    const weight = p.getByLabel("Font weight");
    const menu = $(".tb-action-dropdown");
    const trigger = menu.locator("summary");
    const preview = $(".tb-type-demo > p");
    // Installed components don't load the gallery's dropdowns.css.
    const standalone = await context.newPage();
    await standalone.setContent(`
      <style>select { font: 15px system-ui; padding: 8px; border: 2px solid #0666cc; border-radius: 8px }</style>
      <select data-slot="select"><option>Seasonal difference</option></select>
      <select data-slot="select" multiple><option>Multiple</option></select>
    `);
    await standalone.addStyleTag({ path: require("node:path").join(__dirname, "../assets/select.css") });
    const field = standalone.locator("select").first();
    for (const control of [weight, field]) {
      await control.focus();
      const style = await control.evaluate(el => {
        const css = getComputedStyle(el);
        return [css.appearance, css.paddingInlineEnd, css.backgroundPosition];
      });
      assert.equal(style[0], "none");
      assert.equal(style[1], "34px");
      assert.match(style[2], /12px/);
    }
    assert(await field.evaluate(el => {
      const css = getComputedStyle(el);
      const ctx = document.createElement("canvas").getContext("2d");
      ctx.font = css.font;
      const available = el.clientWidth - parseFloat(css.paddingLeft) - parseFloat(css.paddingRight);
      return ctx.measureText(el.value).width <= available + 0.5;
    }), "Long option fits without entering the chevron area");
    assert.equal(await standalone.locator("select").last().evaluate(el => getComputedStyle(el).backgroundImage), "none");
    await standalone.emulateMedia({ forcedColors: "active" });
    assert.equal(await field.evaluate(el => getComputedStyle(el).appearance), "auto");
    await standalone.close();
    assert.equal(await weight.inputValue(), "400");
    await weight.selectOption("700");
    assert.equal(await preview.evaluate(n => getComputedStyle(n).fontWeight), "700");
    await trigger.press("ArrowDown");
    assert(await trigger.evaluate(el => {
      const css = getComputedStyle(el);
      return css.paddingInlineStart === "12px" && css.paddingInlineEnd === "12px" &&
        parseFloat(css.columnGap) >= 12 && el.nextElementSibling.offsetWidth >= el.offsetWidth;
    }));
    assert.equal(await p.evaluate(() => document.activeElement.dataset.action), "uppercase");
    await p.keyboard.press("Escape");
    assert(await trigger.evaluate(n => n === document.activeElement));
    await trigger.press("ArrowUp");
    await p.keyboard.press("ArrowDown");
    await p.keyboard.press("Enter");
    assert.equal(await preview.evaluate(n => n.style.textTransform), "uppercase");
    assert.equal(await menu.evaluate(n => n.open), false);
    await trigger.click();
    await preview.click({ position: { x: 2, y: 2 } });
    assert.equal(await menu.evaluate(n => n.open), false);
    await p.setViewportSize({ width: 375, height: 800 });
    await trigger.click();
    await menu.getByText("Reset preview").click();
    assert.equal(await weight.inputValue(), "400");
    assert.equal(await preview.evaluate(n => n.style.textTransform), "");
    await p.setViewportSize({ width: 1360, height: 940 });
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const input = $(".tb-select input");
    await input.fill("geo");
    await input.press("Enter");
    assert.match(await $(".tags").innerText(), /Georgia/);
    await input.press("ArrowDown");
    await input.press("Enter");
    assert.equal(await $(".tags button").count(), 2);
    await click("[data-clear]");
    await $(".tb-select").evaluate((n) =>
      n.dispatchEvent(
        new CustomEvent("selectoptions", {
          detail: [{ group: "New", label: "Test" }],
        }),
      ),
    );
    await click(".options button");
    assert.match(await $(".tags").innerText(), /Test/);

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();
