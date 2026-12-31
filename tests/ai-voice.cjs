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
    const audio = base + "/media/bells.wav";
    for (const [range, status] of [["0-3", 206], ["-4", 206], ["999999999-", 416]]) {
      const response = await page.request.get(audio, {headers: {Range: "bytes=" + range}});
      assert.equal(response.status(), status);
      if (status === 206) assert.equal((await response.body()).length, 4);
    }
    await page.addInitScript(() => {
      window.requests = window.released = 0;
      Object.defineProperty(navigator, "mediaDevices", { value: {
        enumerateDevices: async () => [{ kind: "audioinput", deviceId: "desk", label: "Desk" }],
        getUserMedia: async () => {
          window.requests++;
          return { getTracks: () => [{ stop: () => window.released++ }] };
        },
      } });
      if (sessionStorage.getItem("unsupported")) {
        window.SpeechRecognition = window.webkitSpeechRecognition = undefined;
      } else window.SpeechRecognition = class {
        start() {
          const result = Object.assign([{ transcript: "Ready" }], { isFinal: true });
          this.onresult({ results: [result], resultIndex: 0 });
          this.onend();
        }
      };
      window.SpeechSynthesisUtterance = class {};
      Object.defineProperty(window, "speechSynthesis", { value: Object.assign(new EventTarget(), {
        getVoices: () => ["en-US", "es-MX"].map(lang => ({ voiceURI: lang, name: lang, lang })),
        speak: phrase => { window.previewVoice = phrase.voice.voiceURI; phrase.onend(); },
      }) });
    });
    const show = (name, variant) => example("prompt/" + name, name + "_" + variant);
    const speed = await show("audio_player", "speed");
    await speed.locator("select").selectOption("1.5");
    assert.equal(await speed.locator("audio").evaluate(m => m.playbackRate), 1.5);
    assert.equal(await speed.locator("a[download]").count(), 1);
    assert(await (await show("audio_player", "repeat")).locator("audio").evaluate(m => m.loop));
    for (const name of ["audio_player", "transcription"]) {
      const demo = await show(name, "linked");
      const media = demo.locator("audio");
      await media.evaluate(async m => {
        m.muted = true;
        if (!m.readyState) await new Promise(resolve => m.onloadedmetadata = resolve);
        window.addEventListener("transcriptseek", e => window.seek = e.detail);
      });
      const cue = demo.locator("button[data-seconds]").nth(1);
      const seconds = Number(await cue.getAttribute("data-seconds"));
      await cue.click();
      assert.deepEqual(await media.evaluate(m => { m.pause(); return window.seek; }), {index: 1, seconds});
      assert(Math.abs(await media.evaluate(m => m.currentTime) - seconds) < 0.6);
      assert.equal(await cue.getAttribute("aria-current"), "true");
    }
    const mic = await show("mic_selector", "browser");
    assert.equal(await mic.evaluate(() => window.requests), 0);
    await mic.locator("[data-access]").click();
    assert.deepEqual(await mic.evaluate(() => [window.requests, window.released]), [1, 1]);
    await mic.locator("select").selectOption("desk");
    const voice = await show("voice_selector", "locale");
    assert.equal(await voice.locator("option").count(), 2);
    await voice.locator("select").selectOption("en-US");
    await voice.locator("[data-slot=voice-selector] button").click();
    assert.equal(await voice.evaluate(() => window.previewVoice), "en-US");
    const sample = await show("speech_input", "sample");
    await sample.locator("[data-slot=speech-input] button").click();
    await sample.locator("[data-slot=speech-input] button").click();
    assert.equal(await sample.locator("textarea").inputValue(), "");
    await sample.locator("[data-slot=speech-input] button").click();
    await sample.getByText("Sample added").waitFor();
    assert.match(await sample.locator("textarea").inputValue(), /design review/);
    const live = await show("speech_input", "live");
    await live.locator("[data-slot=speech-input] button").click();
    assert.equal(await live.locator("textarea").inputValue(), "Meeting notes: Ready");
    const composer = await show("speech_input", "composer");
    await composer.locator("textarea").fill("Hello");
    await composer.locator("form button").last().click();
    assert.match(await composer.locator("output").innerText(), /Sent locally · Hello/);
    const chat = await show("open_in_chat", "destinations");
    await chat.locator("summary").click();
    const link = new URL(await chat.locator("[data-template]").first().getAttribute("href"));
    assert.equal(link.origin, "https://chatgpt.com");
    assert.equal(link.searchParams.get("q"), await chat.locator("[data-prompt]").innerText());
    const local = await show("open_in_chat", "local");
    await local.getByText("Code review", {exact:true}).click();
    assert.equal(await local.locator("output").innerText(), "Code review · Review this function.");
    assert.equal(page.context().pages().length, 1);
    const options = await show("mic_selector", "options");
    assert.equal(await options.locator("select").inputValue(), "usb");
    const disabled = await show("mic_selector", "disabled");
    assert(await disabled.locator("select").isDisabled());
    const locked = await show("voice_selector", "locked");
    assert(await locked.locator("select").isDisabled());
    const denied = await show("mic_selector", "browser");
    await denied.evaluate(() => {
      navigator.mediaDevices.getUserMedia = async () => { throw new Error("Denied"); };
    });
    await denied.locator("[data-access]").click();
    await denied.getByText(/Microphone unavailable/).waitFor();
    await page.evaluate(() => sessionStorage.setItem("unsupported", "1"));
    const fallback = await show("speech_input", "continuous");
    assert(await fallback.locator("[data-slot=speech-input] button").isDisabled());
    await fallback.locator("textarea").fill("Typed manually");
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
