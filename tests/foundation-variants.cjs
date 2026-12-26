const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";
const variants = {
  accordion:3, alert:4, aspect_ratio:5, badge:5, breadcrumb:3, collapsible:3, dialog:3, direction:4, kbd:4, label:3, pagination:4, popover:4, progress:5, scroll_area:3, separator:4, sheet:5, sidebar:4, skeleton:5, spinner:4, table:3, textarea:5, typography:5,
  alert_dialog:4, avatar:5, calendar:16, card:4, carousel:6, context_menu:6, empty:4, item:5, menubar:6, slider:6, toast:6};

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({hasTouch:true,timezoneId:"America/Los_Angeles"});
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    const f = page.frameLocator("#reader iframe");
    const picker = page.locator('#reader select[aria-label="Example"]');
    const sample = f.locator("[data-example]:visible");
    const el = query => sample.locator(query);
    const choose = async id => {
      await picker.selectOption(id);
      await f.locator("#" + id).waitFor();
    };
    const press = key => page.keyboard.press(key);
    const focused = async locator => assert(await locator.evaluate(n => n === n.ownerDocument.activeElement),String(locator));
    let total = 0;
    for (const [key,count] of Object.entries(variants)) {
      try {
        await page.goto(base + "/components/foundations/" + key + "/preview");
        await picker.waitFor();
        await sample.waitFor();
        const options = await picker.locator("option").evaluateAll(nodes => nodes.map(n => n.value));
        assert.equal(options.length,count);
        assert(await page.locator('nav[aria-label="See also"] a').count() >= 2);
        for (const width of [390,1280]) {
          await page.setViewportSize({width,height:920});
          for (const id of options) {
            await choose(id);
            assert.equal(await sample.count(),1);
            const overflow = await sample.evaluate(n => n.scrollWidth - n.clientWidth);
            if (overflow > 2) errors.push(id + " overflow " + overflow + " at " + width);
          }
        }
        if (key === "accordion") {
          await choose("accordion-single");
          await el("summary").first().click();
          await el("summary").nth(1).focus();
          await press("Enter");
          assert.equal(await el("details[open]").count(),1);
          await focused(el("summary").nth(1));
        }
        if (key === "alert") {
          await choose("alert-dismiss");
          const show = el("[aria-controls]");
          await show.click();
          await el("#draft-notice button").click();
          await focused(show);
          assert(await el("#draft-notice").isHidden());
        }
        if (key === "breadcrumb") {
          await choose("breadcrumb-collapsed");
          await el("[data-menu-trigger]").focus();
          await press("Enter");
          await el("[data-crumb]").first().waitFor();
          await press("ArrowDown");
          await press("Enter");
          await el("output").filter({hasText:/Foundations|Navigation/}).waitFor();
          assert.equal(await el("[aria-current]").count(),1);
        }
        if (key === "collapsible") {
          await choose("collapsible-controlled");
          await el("button").click();
          await el("details[open]").waitFor();
          await el("summary").click();
          await el('[aria-expanded=false]').waitFor();
        }
        if (key === "dialog" || key === "sheet") {
          for (const id of key === "sheet" ? options : ["dialog-form","dialog-close"]) {
            await choose(id);
            await el("[data-open]").click();
            await el("dialog[open]").waitFor();
            if (id === "dialog-form") {
              await focused(el("[name=name]"));
              await press("Shift+Tab");
              await focused(el("[value=save]"));
              for (let i=0;i<11;i++) {
                await press("Tab");
                assert(await el("dialog").evaluate(n=>n.contains(n.ownerDocument.activeElement)));
              }
            }
            await press("Escape");
            await focused(el("[data-open]"));
          }
        }
        if (key === "direction") {
          for (const dir of ["rtl","ltr"]) {
            await choose("direction-"+dir);
            await el("input").fill("abc");
            assert.equal(await el("input").evaluate(n=>getComputedStyle(n).direction),dir);
            assert.equal(await el("[aria-hidden]").first().innerText(),dir==="rtl"?"→":"←");
          }
        }
        if (key === "kbd") {
          await choose("kbd-button");
          await el("button").focus();
          await press("/");
          await focused(el("input"));
          await press("Escape");
          await focused(el("button"));
        }
        if (key === "label") {
          await choose("label-explicit");
          await el("label").click();
          await focused(el("input"));
          await choose("label-wrap");
          await el("label").click();
          assert(await el("input").isChecked());
        }
        if (key === "pagination") {
          await choose("pagination-first");
          assert.equal(await el("[aria-disabled=true]").getAttribute("href"),null);
          await el('[data-move="1"]').click();
          assert.equal(await el("[aria-current]").innerText(),"2");
        }
        if (key === "popover") {
          for (const pos of ["start","center","end"]) {
            await choose("popover-"+pos);
            const trigger = el("[popovertarget]").first();
            await trigger.click();
            await focused(el("input"));
            await press("Escape");
            await focused(trigger);
            await trigger.click();
            await el("input").fill("North");
            await press("Enter");
            await el("output").filter({hasText:"North"}).waitFor();
            await focused(trigger);
          }
        }
        if (key === "progress") {
          assert.equal(await el("progress").getAttribute("value"),null);
          await choose("progress-live");
          for (let i=0;i<4;i++) await el("button").click();
          assert.match(await el("output").innerText(),/Complete/);
        }
        if (key === "scroll_area") {
          await page.setViewportSize({width:390,height:920});
          const area = el("[role=region]");
          await area.focus();
          await press("ArrowRight");
          await press("ArrowDown");
          await area.evaluate(n=>new Promise(r=>setTimeout(r,300)));
          assert(await area.evaluate(n=>n.scrollTop>0 && n.scrollLeft>0));
          await press("Tab");
          assert(!await area.evaluate(n=>n.matches(":focus")));
        }
        if (key === "sidebar") {
          const toggle = el("[data-sidebar=trigger]");
          await toggle.focus();
          await press("Alt+b");
          assert.equal(await toggle.getAttribute("aria-expanded"),"false");
          await choose("sidebar-mobile");
          await toggle.click();
          await el("dialog[open]").waitFor();
          await press("Escape");
          await el("[aria-expanded=false]").first().waitFor();
          await focused(toggle);
        }
        if (key === "table") {
          await choose("table-actions");
          await el("[data-invoice]").first().click();
          assert(await el("output").innerText());
        }
        if (key === "textarea") {
          await el("textarea").fill("First");
          await press("End");
          await press("Enter");
          await page.keyboard.type("Second");
          await el("button").click();
          assert.equal(await el("output").textContent(),"First\nSecond");
        }
        if (key === "alert_dialog") {
          const launch = el("[data-open]");
          await launch.click();
          const cancel = el("[value=cancel]");
          await focused(cancel);
          await press("Escape");
          await focused(launch);
          await launch.click();
          await el("[value=confirm]").click();
          await focused(launch);
          await el("output").filter({hasText:"Confirmed"}).waitFor();
          await launch.click();
          await press("Escape");
          await el("output").filter({hasText:"Canceled"}).waitFor();
        }
        if (key === "avatar") {
          assert(await el("img").isHidden());
          assert.equal(await el("[role=img]").innerText(),"AK");
          await choose("avatar-count");
          assert.equal(await el("[role=img]").count(),3);
        }
        if (key === "calendar") {
          const today = new Intl.DateTimeFormat("sv-SE",{timeZone:"Asia/Tokyo"}).format(new Date());
          await el("[data-current]").click();
          assert.equal(await el("input[type=hidden]").inputValue(),today);
          await choose("calendar-periods");
          await el("[data-preset]").first().click();
          const dates = await el("input").evaluateAll(nodes => nodes.map(n => n.value));
          assert.equal(Date.parse(dates[1])-Date.parse(dates[0]),6*86400000);
          await choose("calendar-range");
          await el('[data-date="2027-03-31"]').press("ArrowRight");
          await focused(el('[data-date="2027-04-01"]'));
        }
        if (key === "card") {
          await choose("card-actions");
          await el("[data-plan=year]").click();
          assert.match(await el("output").innerText(),/240/);
        }
        if (key === "carousel") {
          await choose("carousel-default");
          const trail = el("[data-slides] > :visible");
          assert(await el("img").evaluateAll(images => images.length === 3 && images.every(img => img.naturalWidth > 0)));
          await trail.locator("label").click();
          assert(await trail.getByRole("checkbox", {name:"Save Coastal bluffs"}).isChecked());
          await el("[data-step='1']").click();
          assert(!await trail.getByRole("checkbox", {name:"Save Valley overlook"}).isChecked());
          await press("ArrowLeft");
          assert(await trail.getByRole("checkbox").isChecked());
          await choose("carousel-mixed");
          await el("[data-step='1']").click();
          assert.equal(await trail.getByRole("progressbar").getAttribute("aria-label"),"Miles hiked");
          await choose("carousel-multi");
          const shown = el("[data-slides] > :visible");
          assert.equal(await shown.count(),2);
          await el("[data-step='1']").click();
          assert.match(await shown.first().innerText(),/Valley/);
          await choose("carousel-bounded");
          assert(await el("[data-step='-1']").isDisabled());
          await choose("carousel-vertical");
          await el("[data-step='1']").press("ArrowDown");
          assert.match(await shown.first().innerText(),/Valley/);
          await el("[data-slides]").evaluate(track => {
            for (const [type,y] of [["touchstart",120],["touchend",20]]) {
              const point = new Touch({identifier:1,target:track,clientX:30,clientY:y});
              track.dispatchEvent(new TouchEvent(type,{touches:type==="touchstart"?[point]:[],changedTouches:[point]}));
            }
          });
          assert.match(await shown.first().innerText(),/Forest/);
        }
        if (key === "context_menu" || key === "menubar") {
          const trigger = el("[aria-haspopup]").first();
          const open = () => trigger.press(key==="context_menu"?"Shift+F10":"ArrowDown");
          await choose(key+"-shortcuts");
          await open();
          await press("Alt+s");
          assert.equal(await el("output").innerText(),"Save selected");
          await choose(key+"-submenu");
          await open();
          await press("ArrowRight");
          await focused(el("[data-value=pdf]"));
          await press("Escape");
          assert.equal(await el("[role=menu]:visible").count(),1);
          await press("Escape");
          await focused(trigger);
          await choose(key+"-groups");
          await open();
          await press("ArrowDown");
          await focused(el("[data-value=delete]"));
          await press("Escape");
          await choose(key+"-checks");
          await open();
          await press("Enter");
          assert.equal(await el("[data-value=grid]").getAttribute("aria-checked"),"false");
          await choose(key+"-radio");
          await open();
          await press("ArrowDown");
          await press("Enter");
          assert.equal(await el("[aria-checked=true]").getAttribute("data-value"),"tiles");
        }
        if (key === "empty") {
          await choose("empty-search");
          await el("[data-reset-search]").click();
          assert.equal(await el("input").inputValue(),"");
          await focused(el("input"));
          await choose("empty-upload");
          await el("input").setInputFiles({name:"demo.txt",mimeType:"text/plain",buffer:Buffer.from("preview")});
          assert.equal(await el("input").evaluate(n=>n.files[0].name),"demo.txt");
        }
        if (key === "item") {
          await el("[data-pin]").click();
          assert.equal(await el("[data-pin]").innerText(),"Pinned");
          assert.equal(await el("a button").count(),0);
        }
        if (key === "slider") {
          const low = el("[name=low]"), high = el("[name=high]");
          await low.press("End");
          assert.equal(await low.inputValue(),await high.inputValue());
          await high.press("Home");
          assert.equal(await low.inputValue(),await high.inputValue());
          await el("[type=reset]").click();
          await el("[type=submit]").click();
          assert.equal(await el("output").last().innerText(),"$25 – $75");
          await choose("slider-disabled");
          assert(await el("input").isDisabled());
          await choose("slider-dual");
          await el("input").first().press("ArrowUp");
          assert.equal(await el("input").first().inputValue(),"11");
        }
        if (key === "toast") {
          for (const outcome of ["success","error"]) {
            await el("[data-save-demo="+outcome+"]").click();
            await el("[data-kind=loading]").waitFor({state:"attached"});
            await el("[data-kind="+outcome+"]").waitFor({state:"attached"});
            await press("Escape");
          }
          await choose("toast-external");
          await el("[data-toast-target]").click();
          await el("[data-dismiss]").click();
          await focused(el("[data-toast-target]"));
          await choose("toast-undo");
          await el("[data-show-toast]").click();
          await el("[data-toast-action]").click();
          assert.equal(await el("output").innerText(),"Draft restored");
        }
        await page.locator('#reader .view-tabs [href$="/usage"]').click();
        await page.locator('[data-view=usage] h3').first().waitFor();
        assert.equal(await page.locator('[data-view=usage] h3').count(),count);
        await page.locator('#reader .view-tabs [href$="/api"]').click();
        await page.locator('[data-view=api] code').first().waitFor();
        console.log(key,count,"passed");
        total+=count;
      } catch(e) {
        errors.push(key+" "+e.stack.slice(0,480));
        console.error(errors.at(-1));
      }
    }
    assert.deepEqual(errors,[]);
    console.log(total,"examples verified");
  } finally { await browser.close(); }
})();
