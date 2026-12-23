const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
(async () => {
  const b = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const p = await b.newPage({
      viewport: { width: 1280, height: 950 },
      permissions: ["clipboard-write", "clipboard-read"],
    });
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    const $ = (s) => p.locator(s);
    await p.goto(process.argv[2] || "https://topcoat-blocks.dev/topcoat-blocks");
    assert.equal(await $(".tb-native-select #category, .tb-native-select #format").count(), 2);
    assert.equal(await $("#features input").count(), 66);
    assert.equal(await $("#commands").innerText(), "topcoat-blocks add gantt_chart media_gallery");
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await $("#clear").click();
    assert(await $("#copy-cmd").isDisabled());
    await $("#search").fill("data grid");
    assert.equal(await $("#features label:visible").count(), 1);
    await $("#all").click();
    await $("#category").selectOption("Planning");
    assert(await $("#empty").isVisible());
    await $("#search").fill("");
    await $("#all").click();
    await $("#format").selectOption("cli");
    assert.equal(await $("#commands").innerText(), "topcoat-blocks add date_range_picker flow_canvas gantt_chart data_grid kanban_board project_timeline");
    for (const client of ["--global","codex","agy","claude"]) {
      await $("#format").selectOption(client);
      assert.equal(await $("#commands").innerText(), "curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- "+client);
    }
    await $("#category").selectOption("");
    assert.equal(await $('#format option[value="cargo"]').count(), 0);
    await $("#format").selectOption("cli");
    await $("#clear").click();
    for (const key of ["upload", "prompt", "graph"])
      await $('[value="' + key + '"]').check();
    assert.match(
      await $("#commands").innerText(),
      /^topcoat-blocks add .*prompt_file_upload .*file_upload$/,
    );
    assert.match(await $("#modules").innerText(), /prompt_file_upload/);
    await $("#clear").click();
    for (const key of ["pdf", "signature", "image"])
      await $('[value="' + key + '"]').check();
    assert.match(
      await $("#commands").innerText(),
      /^topcoat-blocks add image_editor pdf_viewer signature_pad$/,
    );
    for (const component of ["image_editor", "pdf_viewer", "signature_pad"])
      assert((await $("#modules").innerText()).includes(component));
    await $("#clear").click();
    for (const key of ["presence", "activity", "comments"])
      await $('[value="' + key + '"]').check();
    assert.match(
      await $("#commands").innerText(),
      /^topcoat-blocks add activity_feed comment_thread presence_bar$/,
    );
    for (const component of ["activity_feed", "comment_thread", "presence_bar"])
      assert((await $("#modules").innerText()).includes(component));
    await $("#all").click();
    assert.equal(await $("#features :checked").count(), 66);
    assert.match(await $("#commands").innerText(), /^topcoat-blocks add all$/);
    assert.equal(
      (await $("#modules code").allTextContents()).flatMap((x) => x.split(", "))
        .length,
      142,
    );
    await $("#copy-cmd").click();
    assert.equal(
      await p.evaluate(() => navigator.clipboard.readText()),
      await $("#commands").innerText(),
    );
    for (const width of [1024, 780, 390, 320]) {
      await p.setViewportSize({ width, height: 820 });
      assert(
        await p.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
        width,
      );
    }
    assert.deepEqual(errors, []);
    console.log("Feature picker passed");
  } finally {
    await b.close();
  }
})();
