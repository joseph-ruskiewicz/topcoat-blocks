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
    await page.goto(base + "/components/foundations/input_group/preview");
    const picker = page.locator('#reader select[aria-label="Example"]');
    const frame = page.frameLocator("#reader iframe");
    const group = frame.locator(".tf-input_group:visible");
    await picker.waitFor();
    const ids = ["address","search","price","notes","password","copy","combined","loading","phone","money","actions","clear","invalid","disabled","rtl"];
    assert.equal(await picker.locator("option").count(), ids.length);
    for (const width of [1280, 320]) {
      await page.setViewportSize({width, height:820});
      for (const id of ids) {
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
        } else if (id === "password" || id === "combined") {
          const value = "demo-" + width;
          await input.fill(value);
          assert.equal(await input.getAttribute("type"), "password");
          const toggleIcons = group.locator("button").first().locator("svg");
          assert(await toggleIcons.first().isVisible() && await toggleIcons.last().isHidden());
          await group.getByRole("button", {name:"Show password"}).press("Enter");
          assert(await toggleIcons.first().isHidden() && await toggleIcons.last().isVisible());
          assert.equal(await input.getAttribute("type"), "text");
          await group.getByRole("button", {name:"Hide password"}).click();
          assert.equal(await input.getAttribute("type"), "password");
          assert.equal(await input.inputValue(), value);
          if (id === "combined") {
            await group.getByRole("button", {name:"Copy value"}).click();
            const copied = group.getByRole("button", {name:"Copied"});
            await copied.waitFor();
            assert(await copied.locator("svg").first().isHidden() && await copied.locator("svg").last().isVisible());
            assert.equal(await page.evaluate(() => navigator.clipboard.readText()), value);
            assert.equal(await input.getAttribute("type"), "password");
            await input.fill("changed");
            await group.getByRole("button", {name:"Copy value"}).waitFor();
          }
        } else if (id === "loading") {
          const check = group.getByRole("button", {name:"Check"});
          await input.fill("studio");
          await check.click();
          assert(await group.locator("[data-spinner] svg").isVisible());
          assert(await check.isDisabled());
          await input.fill("admin");
          assert(await check.isEnabled());
          assert(await group.locator("[data-spinner]").isHidden());
          await check.click();
          await group.getByText("Taken", {exact:true}).waitFor();
          await input.fill("studio");
          await check.click();
          await group.getByText("Available", {exact:true}).waitFor();
        } else if (id === "phone") {
          await group.getByText("+1").click();
          assert(await input.evaluate(el => el.matches(":focus")));
          await input.fill("+1 415-555-0123");
          assert.equal(await input.inputValue(), "(415) 555-0123");
          await input.fill("");
          await input.pressSequentially("2125550123");
          await input.press("Backspace");
          assert.equal(await input.inputValue(), "(212) 555-012");
        } else if (id === "money") {
          await input.fill("12345.6");
          await input.blur();
          assert.equal(await input.inputValue(), "12,345.60");
          await input.focus();
          assert.equal(await input.inputValue(), "12345.60");
          await input.fill("1.234");
          await input.blur();
          assert.equal(await input.getAttribute("aria-invalid"), "true");
          await input.fill("42");
          await input.blur();
          assert.equal(await input.inputValue(), "42.00");
          assert.equal(await input.getAttribute("aria-invalid"), null);
        } else if (id === "actions") {
          const add = group.getByRole("button", {name:"Add seat"});
          const remove = group.getByRole("button", {name:"Remove seat"});
          await input.fill("98");
          await add.click();
          assert.equal(await input.inputValue(), "99");
          assert(await add.isDisabled());
          await input.fill("2");
          await remove.click();
          assert.equal(await input.inputValue(), "1");
          assert(await remove.isDisabled());
        } else if (id === "clear") {
          await input.fill("Dashboard");
          const button = group.getByRole("button", {name:"Clear filter"});
          assert.equal(await button.getAttribute("type"), "button");
          await button.click();
          assert.equal(await input.inputValue(), "");
          assert(await input.evaluate(el => el.matches(":focus")));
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
          assert(copy.x + copy.width <= box.x + 1, "RTL action placement");
        }
      }
    }
    for (const tab of ["usage", "api"]) {
      await page.locator('#reader .view-tabs a[href$="/' + tab + '"]').click();
      const panel = page.locator('#reader [data-view="' + tab + '"]');
      await panel.locator("code").first().waitFor();
      const text = await panel.innerText();
      assert.match(text, /input_group_password_toggle/);
      assert.match(text, /input_group_copy_button/);
    }
    assert.deepEqual(errors, []);
    console.log("All 15 Input Group variations passed at desktop and mobile widths");
  } finally {
    await browser.close();
  }
})();
