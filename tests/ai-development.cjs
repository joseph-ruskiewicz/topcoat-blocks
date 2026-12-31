const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "http://127.0.0.1:4000";

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const page = await browser.newPage({
      permissions: ["clipboard-read", "clipboard-write"],
      viewport: { width: process.argv.includes("--mobile") ? 390 : 1280, height: 840 },
    });
    page.setDefaultTimeout(7000);
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    async function example(path, key) {
      await page.goto(base + "/components/" + path + "/preview");
      const panel = page.locator('#reader [data-view="preview"]');
      await panel.locator('select[aria-label="Example"]').selectOption(key);
      const demo = panel.frameLocator("iframe").locator("#" + key);
      await demo.waitFor();
      console.log(key);
      return demo;
    }
    const approval = await example("prompt/tool_approval", "tool_call_lifecycle");
    await approval.getByText("Deny", { exact: true }).click();
    await approval.locator("[data-state=denied]").getByText("Denied", { exact: true }).waitFor();
    await approval.getByText("Reset", { exact: true }).click();
    await approval.getByText("Approve", { exact: true }).click();
    await approval.locator("[data-state=running]").getByText("Running", { exact: true }).waitFor();
    await approval.locator("[data-state=done]").getByText("Completed", { exact: true }).waitFor();

    const chat = await example("prompt/conversation", "conversation_anchored");
    const log = chat.locator('[role=log]');
    await log.evaluate(el => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    assert(await log.evaluate(el => el.scrollTop > 0 &&
      Math.abs(el.querySelectorAll('[data-slot=conversation-turn]')[1].getBoundingClientRect().top - el.getBoundingClientRect().top) < 3));
    const meter = await example("prompt/context_meter", "context_meter_compact");
    await meter.getByRole("button").focus();
    await meter.getByText("Messages · 4800", {exact: true}).waitFor();
    const tree = await example("tree/file_tree", "tree_changes");
    await tree.locator("summary").first().click();
    await tree.locator("pre").first().waitFor();
    const run = await example("terminal/terminal_console", "terminal_failure");
    await run.locator("summary").click();
    await run.getByText(/missing field/).waitFor();
    await run.locator(".tcsh").evaluate(el => {
      el.dispatchEvent(new CustomEvent("terminalwrite", { detail: "Retry complete" }));
      el.dispatchEvent(new CustomEvent("terminalexit", { detail: { code: 0, duration: "1s" } }));
    });
    assert.match(await run.innerText(), /Retry complete/);
    assert.match(await run.innerText(), /Exit 0/);
    const build = await example("terminal/terminal_console", "terminal_stream");
    await build.getByText("Simulate build", { exact: true }).click();
    await build.getByText("Exit 0 1.2 s", { exact: true }).waitFor();
    assert.match(await build.innerText(), /Finished/);
    const agent = await example("prompt/agent_terminal", "agent_terminal_stream");
    await agent.getByText("Simulate output", { exact: true }).click();
    await agent.locator("[role=status]").filter({hasText:"Passed · exit 0"}).waitFor();
    const changes = await example("prompt/file_changes", "file_changes_summary");
    await changes.locator("summary").first().click();
    await changes.getByText(/let size/).first().waitFor();
    const preview = await example("prompt/web_preview", "web_preview_page");
    assert.equal(await preview.locator("iframe").getAttribute("sandbox"), "");
    await preview.frameLocator("iframe").getByText("North Studio", { exact: true }).waitFor();
    const sandbox = await example("prompt/sandbox", "sandbox_preview");
    await sandbox.getByText("Build log", { exact: true }).click();
    await sandbox.getByText("Rendered in 42 ms", { exact: true }).waitFor();
    const schema = await example("prompt/schema_display", "schema_display_nested");
    await schema.locator("summary").last().click();
    await schema.getByText("Delivery city", { exact: true }).waitFor();
    const env = await example("prompt/environment_variables", "environment_variables_review");
    await env.getByText("Public value", { exact: true }).click();
    await env.getByText("preview", { exact: true }).waitFor();
    const pkg = await example("prompt/package_info", "package_info_install");
    await pkg.getByRole("button", {name:"Copy install command"}).click();
    await pkg.getByRole("button", {name:"Copied"}).waitFor();
    assert.equal(await page.evaluate(() => navigator.clipboard.readText()), "cargo add topcoat");
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
