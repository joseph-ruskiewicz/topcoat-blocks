const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({ viewport: { width: 880, height: 840 } });
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    async function open(name, index = 0) {
      await page.goto(base + "/blocks/patterns/" + name + "/preview");
      const picker = page.locator('select[aria-label="Example"]');
      await picker.selectOption({ index });
      const main = page.frameLocator("iframe").locator("#" + name + "_" + (index + 1));
      await main.waitFor();
      return main;
    }

    let m = await open("login_form", 2);
    assert.equal(await m.locator('[type=password]').count(), 0);
    await m.getByLabel("Email").fill("hello@example.com");
    await m.getByText("Send sign-in link").click();
    assert.match(await m.locator("output").innerText(), /validated locally/);

    m = await open("registration_form");
    await m.getByLabel("Display name").fill("Sam");
    await m.getByLabel("Email").fill("sam@example.com");
    await m.getByLabel("Password", {exact:true}).fill("first");
    await m.getByLabel("Confirm password").fill("second");
    await m.getByText("Create account").click();
    assert.match(await m.locator("output").innerText(), /must match/);
    await m.getByLabel("Confirm password").fill("first");
    await m.getByText("Create account").click();
    assert.equal(await m.getByLabel("Confirm password").inputValue(), "");

    m = await open("analytics_dashboard");
    await m.getByText("Orders", {exact:true}).click();
    await m.locator("select").selectOption("0");
    assert.equal(await m.locator("[data-delta]").first().innerText(), "+44");
    await m.getByText("Returns", {exact:true}).click();
    assert.match(await m.locator("h3").innerText(), /Returns/);

    m = await open("chat_workspace");
    await m.getByText("Find sources").click();
    await m.getByText("Send").click();
    assert.equal(await m.locator('[role=log] p').count(), 3);
    await m.getByText("Clear").click();
    assert.equal(await m.locator('[role=log] p').count(), 1);

    m = await open("ai_workflow_builder", 1);
    await m.locator('[data-node=read] [data-port=output]').click();
    await m.locator('[data-node=tag] [data-port=input]').click();
    assert.match(await m.locator("output").last().innerText(), /read → tag/);

    m = await open("order_checkout");
    await m.getByLabel("Quantity").fill("2");
    await m.locator("select").selectOption({index:1});
    assert.equal(await m.locator("strong").innerText(), "$65.50");
    await m.getByText("Confirm details").click();
    assert.match(await m.locator("output").innerText(), /No order placed/);

    m = await open("account_settings", 1);
    await m.getByLabel("Display name").fill("Taylor");
    await m.getByText("Save changes").click();
    await m.getByLabel("Display name").fill("Jules");
    await m.getByText("Reset").click();
    assert.equal(await m.getByLabel("Display name").inputValue(), "Taylor");

    m = await open("app_navigation", 2);
    const menu = m.getByRole("button", {name:"Menu"});
    assert.equal(await menu.getAttribute("aria-expanded"), "false");
    await menu.click();
    assert.equal(await menu.getAttribute("aria-expanded"), "true");
    await m.getByRole("button", {name:"Queue"}).click();
    await m.getByText("5 jobs scheduled").waitFor();

    m = await open("task_planner", 2);
    await m.getByLabel("New task").fill("Test the release");
    await m.getByText("Add").click();
    await m.getByLabel("Test the release").check();
    await m.getByText("Pending only").click();
    assert.equal(await m.locator("output").innerText(), "1 of 1 complete");
    assert.equal(await m.getByLabel("Test the release").isVisible(), false);
    assert.deepEqual(errors, []);
    console.log("Verified interactions in all nine application blocks");
  } finally {
    await browser.close();
  }
})();
