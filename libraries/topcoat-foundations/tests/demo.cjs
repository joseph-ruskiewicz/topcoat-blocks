const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM});
  try {
    const page = await browser.newPage({permissions:["clipboard-read","clipboard-write"]});
    page.setDefaultTimeout(3500);
    page.setDefaultNavigationTimeout(30000);
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    const $ = selector => page.locator(selector);
    await page.goto(process.argv[2] || "https://topcoat-blocks.dev/foundations");
    assert.equal(await $("#built-ins .fb-sample").count(),34);
    assert.equal(await $("#extensions .fb-sample").count(),19);
    assert.deepEqual(await $("#spinner-default svg").evaluateAll(nodes =>
      nodes.map(node => [node.clientWidth, node.clientHeight])), [[16,16],[24,24],[32,32],[48,48]]);
    assert.equal(await $("#table-default tbody tr").count(), 3);
    assert.equal(await $("#table-default tfoot td:last-child").innerText(), "$248.00");

    const initialUrl = page.url();
    const crumb = $("[data-demo-breadcrumb]");
    const height = (await crumb.boundingBox()).height;
    await crumb.evaluate(root => {
      root.addEventListener("transitionend", event => {
        if (event.propertyName === "opacity")
          event.target.dataset.fadedTo = getComputedStyle(event.target).opacity;
      });
    });
    async function checkFade(active, inactive) {
      await crumb.locator(`#breadcrumb-${active}[data-faded-to="1"] h2:focus`).waitFor();
      await crumb.locator(`#breadcrumb-${inactive}[inert][data-faded-to="0"]`).waitFor({state:"attached"});
    }
    await crumb.getByRole("link", { name: "Home" }).click();
    await checkFade("home", "foundations");
    assert.equal(await crumb.locator("h2:visible").innerText(), "Home");
    assert.equal((await crumb.boundingBox()).height, height);
    await crumb.getByRole("link", { name: "Explore Foundations" }).press("Enter");
    await checkFade("foundations", "home");
    assert.equal(await crumb.locator("h2:visible").innerText(), "Foundations");
    assert.equal(await crumb.locator("h3:visible").innerText(), "Spacing and layout");
    assert.equal(page.url(), initialUrl);

    const blocksTab = $("#tabs").getByRole("tab", {name:"Blocks"});
    const uiTab = $("#tabs").getByRole("tab", {name:"Topcoat UI"});
    await uiTab.click();
    assert.match(await $("#tabs").getByRole("tabpanel").innerText(), /built-in/);
    await uiTab.press("ArrowLeft");
    assert.equal(await blocksTab.getAttribute("aria-selected"), "true");
    assert.match(await $("#tabs").getByRole("tabpanel").innerText(), /carousel/);
    assert.equal(page.url(), initialUrl);

    const triggers = $("#tooltip .fb-preview button");
    assert.equal(await triggers.count(), 7);
    await $("#tooltip").evaluate(el => el.scrollIntoView({block:"center"}));
    for (const trigger of await triggers.all()) {
      const id = await trigger.getAttribute("aria-describedby");
      const hint = $("#tooltip [role=tooltip][id='" + id + "']");
      await trigger.hover();
      await hint.waitFor();
      const a = await trigger.boundingBox(), b = await hint.boundingBox();
      const placement = await trigger.innerText();
      if (placement === "Left") assert(b.x + b.width <= a.x);
      else if (placement === "Right") assert(b.x >= a.x + a.width);
      else if (placement === "Top") assert(b.y + b.height <= a.y);
      else assert(b.y >= a.y + a.height);
      if (placement === "Start") assert(Math.abs(b.x - a.x) < 1);
      if (placement === "Center") assert(Math.abs(b.x + b.width/2 - a.x - a.width/2) < 1);
      if (placement === "End") assert(Math.abs(b.x + b.width - a.x - a.width) < 1);
    }
    await page.mouse.move(0, 0);
    await triggers.first().focus();
    await $("#tooltip").getByRole("tooltip", { name: "Above" }).waitFor();

    const items = $("#accordion-default details");
    assert.equal(await items.count(), 4);
    for (const summary of await items.locator("summary").all()) await summary.click();
    assert.equal(await $("#accordion-default details[open]").count(), 4);
    for (const [role, name] of [["checkbox", "Email updates"], ["switch", "Notifications"]]) {
      const sample = $("#" + role);
      const input = sample.getByRole(role, { name });
      const caption = sample.getByText(name, { exact: true });
      await caption.click();
      assert(await input.isChecked());
      const control = await input.boundingBox(), text = await caption.boundingBox();
      assert(Math.abs(control.y + control.height / 2 - text.y - text.height / 2) < 1);
      assert(text.x - control.x - control.width >= 8);
    }
    const plans = $("#radio_group").getByRole("radiogroup", {name:"Billing period"});
    for (const name of ["Monthly", "Annual"]) {
      const radio = plans.getByRole("radio", { name });
      const label = plans.getByText(name, { exact:true });
      await label.click();
      assert(await radio.isChecked());
      const circle = await radio.boundingBox(), text = await label.boundingBox();
      assert(Math.abs(circle.y + circle.height / 2 - text.y - text.height / 2) < 1);
      assert(text.x - circle.x - circle.width >= 8);
    }
    await plans.getByRole("radio", { name:"Annual" }).press("ArrowUp");
    assert(await plans.getByRole("radio", { name:"Monthly" }).isChecked());
    for (const id of ["input", "field", "select", "textarea", "checkbox", "radio_group", "switch", "toggle", "button", "slider"]) {
      const preview = $(`#${id} .fb-preview`);
      const control = preview.locator("input, select, textarea, button").first();
      await control.focus();
      const target = id === "select" ? preview.locator("[data-control]").first() : id === "toggle" ? preview.locator("label").first() : control;
      const [offset, shadow] = await target.evaluate(async el => {
        await Promise.all(el.getAnimations().map(animation => animation.finished));
        const style = getComputedStyle(el);
        return [style.getPropertyValue("--tw-ring-offset-width").trim() || "0px", style.boxShadow];
      });
      assert.equal(offset, "0px", id);
      assert.match(shadow, /0px 0px 0px 2px/, id + " focus ring: " + shadow);
    }
    const fields = $("#field .fb-preview");
    const email = await fields.getByLabel("Email").boundingBox();
    const emailLabel = await fields.getByText("Email", {exact:true}).boundingBox();
    assert(emailLabel.y + emailLabel.height < email.y);
    const nameInput = fields.getByLabel("Name");
    const nameLabel = fields.getByText("Name", {exact:true});
    const box = await nameInput.boundingBox(), label = await nameLabel.boundingBox();
    assert(label.x + label.width < box.x);
    assert(Math.abs(label.y + label.height / 2 - box.y - box.height / 2) < 1);
    await nameLabel.click();
    assert(await nameInput.evaluate(el => el === document.activeElement));
    const company = fields.getByLabel("Company");
    const companyLabel = fields.getByText("Company", {exact:true});
    for (const width of [540, 320]) {
      await $("#field").evaluate((el, size) => el.style.width = size + "px", width);
      const control = await company.boundingBox(), caption = await companyLabel.boundingBox();
      if (width === 540) {
        const nameBox = await nameInput.boundingBox();
        assert.equal(control.x, nameBox.x);
        assert.equal(control.width, nameBox.width);
        assert(caption.x + caption.width < control.x);
        assert(Math.abs(caption.y + caption.height / 2 - control.y - control.height / 2) < 1);
      } else {
        assert(caption.y + caption.height < control.y);
        assert.equal(caption.x, control.x);
      }
    }
    await $("#field").evaluate(el => el.style.removeProperty("width"));
    assert.equal(await fields.getByLabel("Email").getAttribute("type"), "email");
    const phone = fields.getByLabel("Phone");
    assert.equal(await phone.getAttribute("type"), "tel");
    assert.equal(await phone.getAttribute("aria-describedby"), "phone-help");
    assert(await fields.locator("#phone-help").isVisible());
    const website = fields.getByLabel("Website");
    const error = fields.locator("#website-error");
    assert(await error.isVisible());
    await website.fill("https://example.com");
    assert(await error.isHidden());
    assert.equal(await website.getAttribute("aria-invalid"), "false");
    assert.equal(await website.getAttribute("aria-describedby"), null);
    await website.fill("example.com");
    assert(await error.isVisible());
    assert.equal(await website.getAttribute("aria-invalid"), "true");
    assert.equal(await website.getAttribute("aria-describedby"), "website-error");
    const inputs = $("#input .fb-preview");
    const fullName = inputs.getByLabel("Full name");
    for (const [label, type] of [["Email address", "email"], ["Phone number", "tel"]]) {
      const control = inputs.getByLabel(label);
      assert.equal(await control.getAttribute("type"), type);
      assert.equal(await control.getAttribute("autocomplete"), type);
    }
    const password = inputs.getByLabel("New password", {exact:true});
    assert.equal(await password.getAttribute("type"), "password");
    await password.fill("demo-only");
    const fieldPassword = fields.getByLabel("Password", {exact:true});
    assert.equal(await fieldPassword.getAttribute("type"), "password");
    await fieldPassword.fill("demo-only");
    await fields.getByRole("button", {name:"Show password"}).press("Enter");
    assert.equal(await fieldPassword.getAttribute("type"), "text");
    assert.equal(await password.getAttribute("type"), "password");
    await fields.getByRole("button", {name:"Hide password"}).click();
    assert.equal(await fieldPassword.getAttribute("type"), "password");
    assert.equal(await fieldPassword.inputValue(), "demo-only");
    await fieldPassword.fill("");
    assert.equal(await inputs.getByRole("button").count(), 0);
    const icons = fields.locator('button[aria-controls="field-password"] svg');
    assert(await icons.first().isVisible() && await icons.last().isHidden());
    await fields.getByRole("button", {name:"Show password"}).click();
    assert(await icons.first().isHidden() && await icons.last().isVisible());
    await fields.getByRole("button", {name:"Hide password"}).press("Space");
    assert(await icons.first().isVisible() && await icons.last().isHidden());
    await password.fill("");
    await fullName.fill("Jo");
    assert.equal(await fullName.inputValue(), "Jo");
    await fullName.fill("");
    const address = $("#input_group .tf-input_group:visible");
    const workspace = address.getByRole("textbox", {name:"Workspace"});
    await workspace.focus();
    assert.equal(await workspace.evaluate(el => getComputedStyle(el).outlineStyle), "none");
    assert.equal(await address.evaluate(el => getComputedStyle(el).outlineStyle), "solid");
    assert.equal(await address.evaluate(el => getComputedStyle(el).outlineOffset), "0px");
    await workspace.fill("studio");
    assert.equal(await workspace.inputValue(), "studio");
    await workspace.fill("");
    const pages = $("#button_group-basic");
    await pages.getByText("Next").click();
    assert.equal(await pages.locator("output").innerText(), "3 / 5");
    const alignment = $("#toggle_group-alignment");
    await alignment.locator("label").nth(1).click();
    assert.deepEqual(await alignment.locator("input").evaluateAll(items => items.map(el => el.checked)), [false,true,false]);
    const avatar = $("#avatar-default");
    const examples = avatar.locator('[role="img"]');
    assert.deepEqual(await examples.evaluateAll(nodes => nodes.map(el => el.offsetWidth)), [32,32,40,40,48,48,64,64]);
    assert.deepEqual(await examples.evaluateAll(nodes => nodes.map(el => el.offsetHeight)), [32,32,40,40,48,48,64,64]);
    assert.equal(await examples.nth(7).evaluate(el => getComputedStyle(el).fontSize), "22px");
    for (let i = 0; i < 8; i += 2) {
      const photo = examples.nth(i).locator("img");
      const initials = examples.nth(i + 1);
      assert.equal(await initials.locator("img").count(), 0);
      assert.equal(await initials.innerText(), "JR");
      const source = await photo.getAttribute("src");
      await photo.evaluate(el => { el.src = "data:,"; });
      await photo.waitFor({state:"hidden"});
      assert.equal(await examples.nth(i).innerText(), "JR");
      await photo.evaluate((el, src) => { el.src = src; }, source);
    }
    if (process.env.SHOT) await page.screenshot({path:process.env.SHOT});
    for (const [id,cmd] of [["input","topcoat-blocks add input"],["select","topcoat-blocks add foundation_select"],["label","topcoat-blocks add label"],["button","topcoat-blocks add button"],["toast","topcoat-blocks add toast"]]) {
      await $("#"+id+" > [data-slot=code-block] button, #"+id+" > .fb-copy").click();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()),cmd);
    }
    await $(".fb-tools input").fill("input otp");
    assert.equal(await $(".fb-sample:visible").count(),1);
    const otp = page.getByRole("textbox", { name: "Verification code" });
    const boxes = $("#otp-digits .tf-otp-boxes > span");
    assert.equal(await boxes.count(), 6);
    await otp.fill("12a34");
    assert.equal(await otp.inputValue(), "1234");
    await otp.fill("");
    await otp.pressSequentially("02");
    assert.equal(await boxes.nth(2).getAttribute("data-active"), "");
    assert.equal(await boxes.nth(2).evaluate(el => getComputedStyle(el).outlineOffset), "0px");
    await otp.press("Backspace");
    assert.equal(await boxes.nth(1).getAttribute("data-active"), "");
    await page.evaluate(() => navigator.clipboard.writeText("012 345"));
    await otp.press("ControlOrMeta+v");
    assert.equal(await otp.inputValue(), "012345");
    assert.deepEqual(await boxes.allTextContents(), [..."012345"]);
    const digit = await boxes.nth(2).boundingBox();
    await page.mouse.click(digit.x + digit.width / 2, digit.y + digit.height / 2);
    await otp.press("9");
    assert.equal(await otp.inputValue(), "019345");
    assert(await otp.evaluate(input => input.checkValidity()));
    await $(".fb-tools input").fill("");
    assert.deepEqual(await $("#slider-default .tf-slider > label").allTextContents(),
      ["Default slider", "Step slider", "Labeled slider"]);
    assert(await $("#slider-default .tf-range").evaluateAll(inputs => inputs.every(el => el.labels.length === 1)));
    const defaultSlider = $("#slider-default [name=default_slider]");
    const stepped = $("#slider-default [name=stepped]");
    assert((await stepped.boundingBox()).y > (await defaultSlider.boundingBox()).y);
    const labeled = $("#slider-default [name=labeled]");
    const scales = $("#slider-default .tf-slider-labels");
    assert.equal(await scales.count(), 2);
    assert.equal(await $("#slider-default .tf-slider").first().locator(".tf-slider-labels").count(), 0);
    assert.deepEqual(await scales.first().locator("span").allTextContents(), ["0","20","40","60","80","100"]);
    assert.deepEqual(await scales.last().locator("span").allTextContents(), ["0","25","50","75","100"]);
    await labeled.press("ArrowRight");
    await defaultSlider.press("ArrowRight");
    await stepped.press("ArrowRight");
    assert.deepEqual(await $("#slider-default output").allTextContents(), ["66", "60", "73"]);
    await stepped.press("ArrowLeft");
    assert.deepEqual(await $("#slider-default output").allTextContents(), ["66", "40", "73"]);
    const toastButton = $("#toast-default [data-show-toast]");
    const toastMessage = $("#toast-default .tf-toast span");
    async function checkToast(visible) {
      assert.equal(await toastMessage.isVisible(), visible);
      assert.equal(await toastButton.innerText(), visible ? "Hide toast" : "Show toast");
    }
    await checkToast(false);
    await toastButton.click();
    await toastMessage.click();
    await checkToast(true);
    await $(".fb-tools input").click();
    await checkToast(false);
    await toastButton.click();
    await $("#toast-default .tf-toast [aria-label=Dismiss]").click();
    await checkToast(false);
    await toastButton.click();
    await checkToast(true);
    await toastButton.click();
    await checkToast(false);
    await toastButton.click();
    await checkToast(true);
    await page.keyboard.press("Escape");
    await checkToast(false);
    const card = $("#collapsible");
    const beforeCollapse = await card.boundingBox();
    await $("#collapsible-default .tf-collapsible summary").click();
    assert(await $("#collapsible-default .tf-collapsible dl").isHidden());
    assert.equal((await card.boundingBox()).height, beforeCollapse.height);
    await $("#collapsible-default .tf-collapsible summary").click();
    assert(await $("#collapsible-default .tf-collapsible dl").isVisible());
    assert.equal(await $("#collapsible-default .tf-collapsible dt").count(), 3);
    const slide = $("#carousel-default [data-slides] > :visible");
    const nextSlide = $("#carousel-default [data-step='1']");
    assert.match(await slide.innerText(), /Coastal bluffs/);
    await nextSlide.click();
    assert.match(await slide.innerText(), /Valley overlook/);
    await nextSlide.press("ArrowRight");
    assert.match(await slide.innerText(), /Forest ridge/);
    await nextSlide.click();
    assert.match(await slide.innerText(), /Coastal bluffs/);
    await $("#carousel-default [data-step='-1']").click();
    assert.match(await slide.innerText(), /Forest ridge/);
    await $("#context_menu-default .tf-context_menu > button").click({button:"right"});
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    assert.equal(await $("#context_menu-default output").innerText(),"Duplicate selected");
    const nav = $("#navigation_menu nav");
    await nav.evaluate(el => el.scrollIntoView({block:"center"}));
    for (const [title, target] of [["Components", "Foundations"], ["Resources", "Theming"]]) {
      const trigger = nav.getByRole("button", {name:title});
      await trigger.hover();
      const link = nav.getByRole("link", {name:new RegExp(target)});
      await link.hover();
      assert.equal(await link.getAttribute("target"), "_top");
      assert(await link.isVisible());
    }
    await page.mouse.move(0, 0);
    await nav.getByRole("link", {name:"Topcoat Blocks home"}).focus();
    await page.keyboard.press("Tab");
    await nav.getByRole("link", {name:/Foundations/}).waitFor();
    const menuButtons = $("#menubar-default .tf-menubar [aria-haspopup=menu]");
    assert.deepEqual(await menuButtons.allTextContents(), ["File", "Edit", "View", "Help"]);
    assert(await menuButtons.evaluateAll(nodes => nodes.every(el => getComputedStyle(el).borderTopWidth === "0px")));
    await menuButtons.first().press("ArrowDown");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Enter");
    assert.equal(await $("#menubar-default output").innerText(),"Cut selected");
    // Installed controls must animate without the gallery's layout styles.
    const galleryStyles = $('link[href="/foundations/demo.css"]');
    await galleryStyles.evaluate(link => link.disabled = true);
    for (const name of ["dropdown_menu", "floating", "popover"]) {
      const sample = $("#" + name);
      await sample.locator("[popovertarget]").first().click();
      const panel = sample.locator("[popover]").first();
      await panel.waitFor();
      await panel.evaluate(el => Promise.all(el.getAnimations().map(a => a.finished)));
      assert(await panel.evaluate(el => {
        const start = el.getBoundingClientRect();
        el.hidePopover();
        const fade = el.getAnimations().find(a => a.transitionProperty === "opacity");
        if (!fade) return false;
        fade.currentTime = fade.effect.getTiming().duration / 2;
        const rect = el.getBoundingClientRect();
        const opacity = Number(getComputedStyle(el).opacity);
        return opacity > 0 && opacity < 1 && rect.x === start.x && rect.y === start.y;
      }), name + " should fade out in place");
      await panel.waitFor({state:"hidden"});
    }
    for (const name of ["dialog","alert_dialog","sheet"]) {
      const trigger = $("#"+name+" [data-open]").first();
      const modal = $("#"+name+" dialog").first();
      const opened = $("#"+name+" dialog[open]");
      await trigger.click();
      if (name === "sheet") {
        assert.equal(await modal.evaluate(el => el.scrollLeft), 0, "Focus shifted the sliding sheet");
      }
      await modal.locator("p").click();
      assert(await modal.evaluate(el => el.open));
      await page.mouse.click(5,5);
      await opened.waitFor({state:"detached"});
      assert(await trigger.evaluate(el => el === document.activeElement));
      await trigger.click();
      await page.keyboard.press("Escape");
      await opened.waitFor({state:"detached"});
      await trigger.click();
      await modal.locator("button").click();
      await opened.waitFor({state:"detached"});
      assert(await modal.evaluate(el => {
        const panel = getComputedStyle(el);
        const backdrop = getComputedStyle(el, "::backdrop");
        return panel.opacity === backdrop.opacity && (panel.display === "none" || panel.overlay === "auto");
      }), name + " backdrop should fade with the dialog");
    }
    await page.emulateMedia({reducedMotion:"reduce"});
    assert.deepEqual(await $(".fb-preview *").evaluateAll(nodes => nodes.filter(el => {
      const style = getComputedStyle(el);
      return style.animationName !== "none" ||
        (style.transitionProperty !== "none" && style.transitionDuration !== "0s");
    }).map(el => el.closest(".fb-sample").id)), []);
    await page.emulateMedia({reducedMotion:"no-preference"});
    await galleryStyles.evaluate(link => link.disabled = false);
    await page.waitForFunction(() => document.querySelector('link[href="/foundations/demo.css"]').sheet?.cssRules.length > 0);
    const cardSizes = () => $(".fb-sample").evaluateAll(cards =>
      Object.fromEntries(cards.map(c => [c.id, [c.offsetWidth, c.offsetHeight]])));
    for (const width of [1200,768,390,320]) {
      await page.setViewportSize({width,height:800});
      const sizes = await cardSizes();
      await items.locator("summary").first().click();
      await nextSlide.click();
      await $("#tabs [aria-selected=false]").click();
      await website.fill(await error.isVisible() ? "https://example.com" : "example.com");
      const notes = $("#textarea-default textarea");
      await notes.fill(await notes.inputValue() ? "" : "A long note\n".repeat(20));
      await $("#accordion-default details").first().evaluate(el =>
        Promise.all(el.getAnimations({subtree:true}).map(animation => animation.finished)));
      assert.deepEqual(await cardSizes(), sizes, "Card sizes changed at " + width);
      assert.deepEqual(await page.evaluate(() => [...document.querySelectorAll(".fb-sample")]
        .filter(c => c.scrollWidth > c.clientWidth + 1).map(c => c.id)),[],String(width));
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),String(width));
    }
    await page.goto(new URL("/docs?library=foundations", page.url()).href);
    await $("#guide").waitFor();
    assert.equal(await $("#modules button").count(),53);
    await $("#modules button").filter({hasText:/^button$/}).click();
    assert.equal(await $("#commands").innerText(),"topcoat-blocks add button");
    await $("#modules button").filter({hasText:/^button_group$/}).click();
    assert.equal(await $("#commands").innerText(),"topcoat-blocks add button_group");
    assert.deepEqual(errors,[]);
    console.log("Foundations passed");
  } finally {await browser.close();}
})();
