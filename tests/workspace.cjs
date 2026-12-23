const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const url = process.argv[2] || "http://127.0.0.1:39534/workspace";
    const p = await browser.newPage({ viewport: { width: 1440, height: 940 } }),
      q = await browser.newPage({ viewport: { width: 1220, height: 920 } }),
      errors = [];
    let requests = 0;
    for (const page of [p, q]) {
      page.setDefaultTimeout(14000);
      page.on("pageerror", (e) => {
        errors.push(e.message);
        console.log(e.message);
      });
      page.on("request", (r) => {
        if (r.url().includes("/relay/sync")) {
          requests++;
          if (r.postData().includes("never sent")) errors.push("draft leak");
        }
      });
      page.on("response", (r) => {
        if (r.status() >= 400) console.log(r.status(), r.url());
      });
    }
    const $ = (s) => p.locator(s),
      other = (s) => q.locator(s);
    await p.goto(url);
    await $(".faces span").waitFor();
    await $(".people .tools input").fill("Maya");
    if (process.env.SHOT)
      await p.screenshot({ path: process.env.SHOT, quality: 92 });
    if (await $(".tb-example-tabs").count()) {
      await $(".tb-example-tabs [role=tab]").last().click();
      await $(".tb-code button:enabled").waitFor();
      await $(".tb-code .tb-source input").click();
      assert((await $(".tb-code .tb-source [role=option]").count()) >= 5);
      await $(".tb-code .tb-source [role=option]").nth(1).click();
      await $(".tb-example-tabs [role=tab]").first().click();
    }
    assert.equal(requests, 0);
    await $("#invite").click();
    await $("#state")
      .getByText(/Shared/)
      .waitFor();
    await q.goto(await $("#link").inputValue());
    await other(".people .tools input").fill("Leo");
    await $(".roster output").getByText("2 online").waitFor();
    await other("#board").hover();
    await $(".tb-peer").getByText("Leo").waitFor();
    await $(".tb-comments textarea").fill("never sent");
    await other(".editing")
      .getByText(/Maya is editing/)
      .waitFor();
    await $(".tb-comments textarea").fill("@Leo Please review the proof");
    await $("[data-post]").click();
    await other(".posts")
      .getByText(/Please review/)
      .waitFor();
    await other('[aria-controls="notices"]').click();
    await other(".tn-items")
      .getByText(/mentioned you/)
      .first()
      .waitFor();
    await other('[aria-controls="discussion"]').click();
    await other("[data-resolve]").click();
    await $(".tb-comments textarea:disabled").waitFor();
    await $("#stage").selectOption("Done");
    await other('.tkb-lane[data-name="Done"] [data-id="21"]').waitFor();
    await $("[data-create]").click();
    await $('dialog input[name="title"]').fill("Print approval");
    await $('dialog [type="submit"]').click();
    await other(".tkb-card").filter({ hasText: "Print approval" }).click();
    await other(".tb-comments textarea").fill("Approved");
    await other("[data-post]").click();
    await $(".posts").getByText("Approved").waitFor();
    await $('[aria-controls="history"]').click();
    await $(".events")
      .getByText(/Print approval/)
      .first()
      .waitFor();
    await q.close();
    await p.setViewportSize({ width: 375, height: 880 });
    for (const k of ["history", "notices", "discussion"]) {
      await $('[aria-controls="' + k + '"]').click();
      assert(
        await p.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
        k,
      );
    }
    assert.deepEqual(errors, []);
    console.log("Team workspace passed", url);
  } finally {
    await browser.close();
  }
})();
