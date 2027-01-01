const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
    page.setDefaultTimeout(4000);
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    const base = process.argv[2] || "http://127.0.0.1:4000";
    const frame = page.frameLocator("#reader iframe");
    const entries = page.locator(".preview-events li");
    async function visit(path) {
      await page.goto(base + "/components/" + path);
      await page.locator(".preview-events").waitFor();
      assert.equal(await entries.count(), 0, path);
    }
    async function latest(text) {
      await entries.first().filter({ hasText: text }).waitFor();
      assert.equal(await page.locator(".preview-events p").isVisible(), false);
    }
    let attempts = 0;
    await page.route("**/modules/agent/agent_run.json", route => {
      if (++attempts <= 2) return route.abort("connectionrefused");
      return route.continue();
    });
    await page.goto(base + "/blocks/agent/agent_run/usage");
    await page.getByRole("heading", { name: "Agent run in Rust" }).waitFor();
    await visit("agent/agent_run/preview");
    assert.equal(attempts, 3);
    await frame.getByRole("button", { name: "Start" }).click();
    await latest("agentchange → Running");
    await visit("foundations/toast");
    for (let i = 0; i < 2; i++) {
      await frame.locator("[data-show-toast]:visible").click();
      await latest("toast → Shown");
      await page.keyboard.press("Escape");
      await latest("toast → Dismissed");
    }
    assert.equal(await entries.count(), 3);
    assert.match(await entries.first().innerText(), /^#4 /);
    await visit("foundations/dialog");
    await frame.locator("[data-open]:visible").click();
    await latest("toggle → Opened");
    await frame.locator("dialog[open] button:visible").click();
    await latest("toggle → Dismissed");
    await visit("foundations/context_menu");
    await frame.locator("[aria-haspopup=menu]:visible").click();
    await frame.locator("[role=menuitem]").first().click();
    await latest("menuaction → Open");
    await visit("foundations/carousel");
    await frame.locator("#carousel-default label:visible").click();
    await latest("change → Saved Coastal bluffs");
    await frame.locator('[data-step="1"]:visible').click();
    await latest("slidechange → 2 / 3");
    await visit("foundations/switch");
    await frame.locator("label:visible").click();
    await latest("change → On");
    await visit("modal/confirm_modal");
    await frame.locator(".launch").click();
    await page.keyboard.press("Escape");
    await latest("modalchange → Dismissed");
    await visit("auth/auth_panel");
    await frame.locator("[data-provider=GitHub]:visible").click();
    await latest("click → Continue with GitHub");
    await visit("prompt/feedback_bar");
    await frame.locator('[aria-label="Helpful"]:visible').first().click();
    await latest("click → Helpful");
    await page.locator('#reader select[aria-label="Example"]').selectOption({ index: 1 });
    assert.equal(await entries.count(), 0);
    await visit("select/dropdown");
    await frame.locator(".tb-action-dropdown > summary").click();
    await frame.locator("[data-action=uppercase]").click();
    await latest("dropdownaction → uppercase");
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    await visit("foundations/alert");
    const alert = frame.getByText("All changes saved");
    await alert.waitFor();
    const hide = frame.getByRole("button", { name: "Hide alert" });
    const bounds = await hide.boundingBox();
    const notice = frame.locator("#save-alert");
    await notice.evaluate(el => {
      el.addEventListener("transitionend", event => {
        if (event.propertyName === "opacity")
          el.dataset.fadedTo = getComputedStyle(el).opacity;
      });
    });
    await hide.click();
    await latest("alert → Hidden");
    await frame.locator('#save-alert[data-faded-to="0"]').waitFor({ state: "attached" });
    await alert.waitFor({ state: "hidden" });
    const show = frame.getByRole("button", { name: "Show alert" });
    assert.equal((await show.boundingBox()).y, bounds.y);
    await show.press("Enter");
    await latest("alert → Shown");
    await frame.locator('#save-alert[data-faded-to="1"]').waitFor();
    assert(await alert.isVisible());
    await page.emulateMedia({ reducedMotion: "reduce" });
    await hide.click();
    assert(await alert.isHidden());
    await show.click();
    assert(await alert.isVisible());
    assert.equal(await notice.evaluate(el => el.getAnimations().length), 0);
    await page.goto(base + "/components/foundations/badge");
    await frame.getByText("Published").waitFor();
    assert.equal(await page.locator(".preview-events").count(), 0);
    assert.deepEqual(errors, []);
    console.log("Preview event logs passed");
  } finally {
    await browser.close();
  }
})();
