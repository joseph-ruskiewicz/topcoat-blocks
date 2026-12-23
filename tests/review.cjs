const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict"),
  fs = require("node:fs");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const p = await browser.newPage({ viewport: { width: 1400, height: 920 } }),
      errors = [];
    p.setDefaultTimeout(12000);
    p.on("pageerror", (e) => {
      console.error(e.message);
      errors.push(e.message);
    });
    p.on("request", (r) => {
      if (r.method() !== "GET") errors.push(r.url());
    });
    const url = process.argv[2] || "http://127.0.0.1:39524/review";
    await p.goto(url);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click(),
      tab = (id) => click('#review nav [aria-controls="' + id + '"]');
    await $('canvas[data-page="1"]').waitFor();
    if (process.env.SHOT)
      await p.screenshot({ path: process.env.SHOT, quality: 90 });
    await click("[data-type]");
    await $(".tb-signature input").fill("Morgan Hill");
    if (await $(".tb-example-tabs").count()) {
      await $(".tb-example-tabs [role=tab]").last().click();
      await $(".tb-code button:enabled").waitFor();
      await $(".tb-code .tb-source input").click();
      assert.equal(await $(".tb-code .tb-source [role=option]").count(), 5);
      await $(".tb-code .tb-source [role=option]").nth(1).click();
      await $(".tb-example-tabs [role=tab]").first().click();
      assert.equal(await $(".tb-signature input").inputValue(), "Morgan Hill");
      await $('canvas[data-page="1"]').waitFor();
    }
    // Compare both stamped regions against the unmarked original after reopening.
    const pixels = () =>
      $(".tb-pdf canvas").evaluate((c) => {
        const scale = c.width / c.getBoundingClientRect().width;
        return [105, 220].map((y) =>
          Array.from(
            c
              .getContext("2d")
              .getImageData(70 * scale, y * scale, 178 * scale, 65 * scale)
              .data,
          ),
        );
      });
    const original = await pixels();
    async function place(kind, y, count) {
      await click("#place-" + kind);
      await $(".tb-pdf .status")
        .getByText(/Click the page to place/)
        .waitFor();
      await $(".tb-pdf canvas").click({ position: { x: 70, y } });
      await $("#tip")
        .getByText(new RegExp(count + " in document"))
        .waitFor();
    }
    await place("sign", 105, 1);
    await tab("photo");
    await click("[data-turn]");
    const c = $(".tb-image canvas");
    await c.scrollIntoViewIfNeeded();
    const b = await c.boundingBox();
    await p.mouse.move(b.x + b.width * 0.1, b.y + b.height * 0.1);
    await p.mouse.down();
    await p.mouse.move(b.x + b.width * 0.8, b.y + b.height * 0.7, { steps: 6 });
    await p.mouse.up();
    await $(".tb-image [data-back]:enabled").waitFor();
    await place("photo", 220, 2);
    await click(".tb-pdf [data-undo]");
    await $("#tip")
      .getByText(/1 in document/)
      .waitFor();
    await place("photo", 220, 2);
    const download = p.waitForEvent("download");
    await click(".tb-pdf [data-save]");
    const bytes = fs.readFileSync(await (await download).path());
    assert.equal(bytes.subarray(0, 4).toString(), "%PDF");
    assert(bytes.length > 5000);
    await tab("local");
    await click('.tfm [data-path="Artwork.md"] button');
    assert.match(await $(".ted textarea").inputValue(), /credits/);
    await click("#compare");
    await $(".tdf-lines")
      .getByText(/credits/)
      .first()
      .waitFor();
    const md = p.waitForEvent("download");
    await click(".ted [data-download]");
    assert.match(fs.readFileSync(await (await md).path(), "utf8"), /credits/);
    await tab("activity");
    await $(".tn").getByText("Saved PDF").first().waitFor();
    await tab("local");
    p.once("dialog", (d) => d.accept());
    await $(".tb-pdf").evaluate((el) =>
      el.addEventListener(
        "pdfopenend",
        () => {
          el.dataset.reopened = "true";
        },
        { once: true },
      ),
    );
    await $(".tup input").setInputFiles({
      name: "copy.pdf",
      mimeType: "application/pdf",
      buffer: bytes,
    });
    await $(".tb-pdf strong").getByText("copy.pdf").waitFor();
    await $(".tb-pdf [data-undo]:disabled").waitFor();
    await p.waitForFunction(
      () => document.querySelector(".tb-pdf").dataset.reopened === "true",
    );
    const saved = await pixels();
    for (const [index, area] of saved.entries()) {
      assert.equal(area.length, original[index].length);
      assert(
        area.filter((value, i) => Math.abs(value - original[index][i]) > 60)
          .length > 250,
        index === 0
          ? "Missing signature in saved PDF"
          : "Missing image in saved PDF",
      );
    }
    await p.setViewportSize({ width: 375, height: 850 });
    for (const id of ["sign", "photo", "notes", "activity", "local"]) {
      await tab(id);
      assert(
        await p.evaluate(() => document.documentElement.scrollWidth <= 375),
        id,
      );
    }
    assert.deepEqual(errors, []);
    console.log("Review passed", url);
  } finally {
    await browser.close();
  }
})();
