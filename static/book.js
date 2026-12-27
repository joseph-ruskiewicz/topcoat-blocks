"use strict";
for (const field of document.querySelectorAll(".tb-native-select select")) field.id = field.name;
const $ = (id) => document.getElementById(id);
for (const [id, lang] of [["commands", "sh"], ["snippet", "rust"], ["tokens", "css"]]) {
  TopcoatCode.upgrade($(id), lang);
}
let mode, docs;
const display = (n) =>
  ({ databuilder: "Data builder", datepicker: "Date picker", pdf: "PDF" })[n] ||
  n[0].toUpperCase() + n.slice(1);
const presets = {
  Lagoon: ["#066961", "#ffffff", 12],
  Ember: ["#b43c0a", "#fff7ef", 6],
  Midnight: ["#75d9cb", "#16202e", 14],
  Orchard: ["#406524", "#f5faeb", 22],
};
let index,
  current,
  component,
  original,
  draft,
  tab = "html",
  timer,
  serial = 0,
  renderID;
const drafts = new Map();
const previewTemplate = $("preview").cloneNode(false);
let previewTimer;
async function read(url, json = false) {
  const r = await fetch(url);
  if (!r.ok) throw new Error("Could not load " + url);
  return json ? r.json() : r.text();
}
function filter() {
  const q = $("search")
    .value.trim()
    .toLowerCase()
    .replace(/^topcoat-/, "")
    .replaceAll("_", " ");
  const entries = Object.keys(registry).filter(
    (n) =>
      (docs || index[n].editable) &&
      [n, display(n), ...registry[n], ...(index[n].builtins || []), index[n].summary]
        .join(" ")
        .replaceAll("_", " ")
        .toLowerCase()
        .includes(q),
  );
  $("matches").textContent =
    entries.length + " " + (docs ? "libraries" : "editable examples");
  $("catalog").replaceChildren();
  for (const n of entries) {
    const a = document.createElement("a");
    a.href = "/" + mode + "?library=" + n;
    a.textContent = display(n);
    if (n === current) a.setAttribute("aria-current", "page");
    a.onclick = (e) => {
      if (e.ctrlKey || e.metaKey || e.shiftKey) return;
      e.preventDefault();
      history.pushState(null, "", a.href);
      load().catch(fail);
    };
    $("catalog").append(a);
  }
  if (!entries.length)
    $("catalog").textContent = "No matches. Try another name.";
}
function commands() {
  const method = $("method").value;
  const builtin = index[current].builtins?.includes(component);
  $("method").options[0].textContent = builtin ? "Topcoat UI CLI" : "Topcoat Blocks CLI";
  $("commands").textContent = method === "cli"
    ? (builtin ? "topcoat ui add " : "topcoat-blocks add ") + component
    : "curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- " + method;
  TopcoatCode.colorize($("commands"), "sh");
  for (const b of $("modules").querySelectorAll("button"))
    b.setAttribute("aria-pressed", b.textContent === component);
}
function fail(error) {
  $("title").textContent = "Unable to load example";
  $("description").textContent = error.message;
}
async function load() {
  mode = location.pathname.split("/")[1].split(".")[0];
  docs = mode === "docs";
  const id = ++serial;
  clearTimeout(timer);
  clearTimeout(previewTimer);
  const key = new URLSearchParams(location.search).get("library");
  current =
    Object.hasOwn(index, key) && (docs || index[key].editable)
      ? key
      : docs
        ? "grid"
        : "heatmap";
  const item = index[current];
  const initial = document.body.dataset.library === current && document.body.className === mode;
  document.body.className = mode;
  delete document.body.dataset.library;
  if (!initial) $("guide").hidden = $("studio").hidden = true;
  const canonical = document.querySelector('link[rel="canonical"]');
  if (canonical) canonical.href = "https://topcoat-blocks.dev/" + mode + "?library=" + current;
  const description = document.querySelector('meta[name="description"]');
  if (description) description.content = item.summary;
  $("title").textContent = display(current);
  document.title = display(current) + " · " + display(mode) + " · Topcoat Blocks";
  $("breadcrumb").textContent = display(mode) + " / topcoat-" + current;
  $("description").textContent = item.summary;
  $("source").href = $("rust").href = "/code/" + item.source + ".html";
  for (const a of document.querySelectorAll("nav a")) {
    if (a.origin !== location.origin) continue;
    const target = a.pathname.slice(1);
    a.setAttribute("aria-current", target === mode ? "page" : "false");
    if (target !== "templates")
      a.href =
        "/" +
        target +
        (target === "docs" || item.editable ? "?library=" + current : "");
  }
  filter();
  $("catalog")
    .querySelector("[aria-current]")
    ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  if (docs) {
    $("crate").href = "https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-" + current;
    $("skill").href = "/skills/topcoat-blocks/references/" + current + ".md";
    $("play").hidden = !item.editable;
    $("play").href = "/playground?library=" + current;
    const text = await read($("skill").href);
    if (id !== serial) return;
    $("usage").textContent =
      text.match(/^# [^\n]+\n+([\s\S]*?)(?:\n\n|$)/m)?.[1] || item.summary;
    const snippet = text.match(/\x60{3}rust\n([\s\S]*?)\x60{3}/)?.[1];
    $("snippet").closest("[data-slot=code-block]").hidden = !snippet;
    if (highlight) highlight($("snippet"), snippet || "", "rust");
    else $("snippet").textContent = snippet || "";
    $("modules").replaceChildren();
    for (const module of [...registry[current], ...(item.builtins || [])]) {
      const b = document.createElement("button");
      if (module === item.builtins?.[0]) {
        const heading = document.createElement("h3");
        heading.textContent = "Topcoat UI";
        heading.style.flexBasis = "100%";
        $("modules").append(heading);
      }
      b.textContent = module;
      b.onclick = () => {
        component = module;
        commands();
      };
      $("modules").append(b);
    }
    component = registry[current][0];
    commands();
    $("guide").hidden = false;
  } else {
    const sample = await read("/samples/" + current + ".json", true);
    if (id !== serial) return;
    original = sample;
    draft = drafts.get(current) || { ...sample };
    drafts.set(current, draft);
    selectTab(tab);
    $("studio").hidden = false;
    render();
  }
}
let highlight;
const editor = $("editor"), paint = $("paint");
function syncScroll() {
  paint.scrollTop = editor.scrollTop;
  paint.scrollLeft = editor.scrollLeft;
}
function paintEditor() {
  if (!highlight) return;
  highlight(paint, editor.value + (editor.value.endsWith("\n") ? " " : ""), tab);
  editor.classList.add("painted");
  syncScroll();
}
editor.addEventListener("scroll", syncScroll);
new ResizeObserver(() => {
  paint.style.width = editor.clientWidth + "px";
  syncScroll();
}).observe(editor);
import("/highlight.js").then((syntax) => {
  highlight = syntax.highlight;
  if (docs) highlight($("snippet"), $("snippet").textContent, "rust");
  else paintEditor();
}).catch(() => {}); // Keep the plain textarea usable offline.

function selectTab(key) {
  tab = key;
  editor.value = draft[key];
  paintEditor();
  for (const b of document.querySelectorAll("[data-tab]"))
    b.setAttribute("aria-pressed", b.dataset.tab === key);
}
function lightness(hex) {
  return hex
    .slice(1)
    .match(/../g)
    .reduce((sum, p, i) => {
      const c = parseInt(p, 16) / 255;
      return (
        sum +
        [0.2126, 0.7152, 0.0722][i] *
          (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
      );
    }, 0);
}
function theme() {
  const ink = (color) => (lightness(color) > 0.179 ? "#000000" : "#ffffff");
  const a = $("accent").value,
    s = $("surface").value;
  return {
    "--topcoat-accent": a,
    "--topcoat-surface": s,
    "--topcoat-ink": ink(s),
    "--topcoat-on-accent": ink(a),
    "--topcoat-radius": $("radius").value + "px",
  };
}
// Include these rules in exported themes and standalone previews too.
const darkStyles = `
.topcoat-theme {
  color-scheme: dark;
  --topcoat-panel: color-mix(in srgb,var(--topcoat-ink) 7%,var(--topcoat-surface));
  --topcoat-raised: color-mix(in srgb,var(--topcoat-ink) 13%,var(--topcoat-surface));
  --topcoat-line: color-mix(in srgb,var(--topcoat-ink) 40%,var(--topcoat-surface));
}
.topcoat-theme main :is(.tdf,.tdk,.tfb,.tly,.tsh,.ttl,.tn) {
  --line:var(--topcoat-line); --border:var(--topcoat-line); color:var(--topcoat-ink)
}
.topcoat-theme main :is(.tdf-box,.tdf form,.tdk-group,.tfb-group,.tfb table,
  .tb-gantt .plot strong,.tb-gauge .dial div,.tly-work,.tm-body,.tn,
  .tb-report .sheet,.tsh-box,.ttl-scroll,.ttl .ttl-name,.ttour-card,
  .tb-modal .panel,.tb-popover .panel,.tb-drawer .panel) {
  background-color:var(--topcoat-surface); color:var(--topcoat-ink)
}
.topcoat-theme main :is(.tdf-columns,.tdf-blank,.tdk-tabs,.tfb-group .tfb-group,
  .tfb th,.tb-inspector .nodes,.tly-handle,.tm-area output,.tm-area a,
  .tn-toasts > div,.tb-pivot tr:last-child,.tb-pivot td:last-child,
  .tb-presence .surface > div:first-child,.tb-report .sheets,.tsh th,
  .ttl-head > div,.ttl-axis,.ttl-axis b) {
  background-color:var(--topcoat-panel); color:var(--topcoat-ink)
}
.topcoat-theme main :is(.tdk-body,.tb-pivot .tools span,.tn h2 span,
  .tsh tbody tr:first-child td,.tsh td.chosen,.tb-select .tags button) {
  background-color:var(--topcoat-raised); color:var(--topcoat-ink)
}
.topcoat-theme main :is(.tb-activity h3,.tb-activity time,.tb-datepicker p,
  .tdf-info label,.tdf-cell small,.tdf [role=status],.tdf-lines p,
  .tly-handle > span,.tly [role=status],.tn-toasts [data-kind] span,.tn p,
  .tn [data-kind] > :last-child,.tb-onboarding label:has(:disabled),
  .tb-select .options b,.tsh i,.tsh [role=status],.ttl-summary,.ttl [role=status],
  .ttl-name small,.ttl-dates,.ttl dialog p,.ttour-card p) {color:var(--topcoat-muted)}
.topcoat-theme main :is(.tb-markdown article a,.tb-agent li.done,.tb-presence .editing,.tb-presence .surface a,
  .ttour-card small,.tn-head,.tm-area a) {color:var(--topcoat-accent)}
.topcoat-theme main :is(input,textarea,select,button):not(.tce *,button[style]) {
  border-color:var(--topcoat-line)
}
.topcoat-theme main button[aria-current=true],.topcoat-theme main .tb-select .options button.current {
  background:var(--topcoat-accent);color:var(--topcoat-on-accent)
}
.topcoat-theme .tm-pins button:is(.active,:hover) {background:#a83d17}
.topcoat-theme .tb-metrics svg {stroke:var(--topcoat-accent)}
.topcoat-theme .tsh {--green:var(--topcoat-accent)}
.topcoat-theme .tsh .computed {background:var(--topcoat-panel);color:var(--topcoat-accent)}
.topcoat-theme .ttl-dates .weekend {color:#ffc69a}
.topcoat-theme .tb-gauge .dial::after {background:linear-gradient(#06101b 14%,transparent 14%);filter:drop-shadow(0 0 1px white)}

/* Keep both sides of the diff readable, including inline edits. */
.topcoat-theme .tdf :is(.added,.tdf-add,[data-kind=added]) {background:#123e35;color:#e1fff0}
.topcoat-theme .tdf :is(.removed,.tdf-remove,[data-kind=removed]) {background:#542735;color:#ffecef}
.topcoat-theme .tdf .added b {color:#99f2c2}
.topcoat-theme .tdf .removed b {color:#ffafba}
.topcoat-theme .tdf .added mark {background:#205845;color:inherit}
.topcoat-theme .tdf .removed mark {background:#733447;color:inherit}
.topcoat-theme .tdf .keyword {color:#ffbceb}
.topcoat-theme .tdf .type {color:#b5dcff}
.topcoat-theme .tdf .comment {color:#cedadd}
.topcoat-theme .tdf .string {color:#adf1d2}
.topcoat-theme .tdf .number {color:#ffdcad}
`;

function stylesheet() {
  const tokens = theme();
  return (
    ".topcoat-theme {\n" +
    Object.entries(tokens)
      .map(([k, v]) => "  " + k + ": " + v + ";")
      .join("\n") +
    "\n" +
    `  --topcoat-control-height:40px;
  --topcoat-focus:var(--topcoat-accent);
  --topcoat-muted: color-mix(in srgb,var(--topcoat-ink) 75%,var(--topcoat-surface));
  background:var(--topcoat-surface); color:var(--topcoat-ink); accent-color:var(--topcoat-accent);
}
/* The code editor layers a transparent textarea over highlighted tokens. */
.topcoat-theme main>section:not(:where(.tce)),.topcoat-theme dialog:not(:where(.ttour dialog)),.topcoat-theme :is(input,textarea,select,button):not(button[style],.tce *) {
 background-color:var(--topcoat-surface); color:var(--topcoat-ink); border-color:color-mix(in srgb,var(--topcoat-ink) 23%,transparent); border-radius:var(--topcoat-radius)
}
/* Round the visible frame, including panels that sit below a separate toolbar. */
.topcoat-theme main :is(.tce,.tn,.tn-toasts>div,.tdf-box,.tdf form,.tdk-body,
  .tfb-group,.tfb-results,.tly-work,.tm-body,.tsh-box,.ttl-scroll,.ttour-card,
  .tb-popover .panel,.tb-modal .panel,.ttl dialog) {border-radius:var(--topcoat-radius)}
.topcoat-theme .tfm .tfm-path {border-radius:var(--topcoat-radius) var(--topcoat-radius) 0 0}
.topcoat-theme .tfm .tfm-bottom {border-radius:0 0 var(--topcoat-radius) var(--topcoat-radius)}
.topcoat-theme .tb-drawer .panel {border-radius:var(--topcoat-radius) 0 0 var(--topcoat-radius)}
.topcoat-theme main>section .tools {color:var(--topcoat-ink); background:color-mix(in srgb,var(--topcoat-accent) 12%,var(--topcoat-surface))}
.topcoat-theme .tfm {--line:color-mix(in srgb,var(--topcoat-ink) 23%,var(--topcoat-surface))}
.topcoat-theme .tfm :is(.tfm-path,.tfm-content,.tfm-bottom,.tfm-preview) {
 background-color:var(--topcoat-surface); color:var(--topcoat-ink)
}
.topcoat-theme .tfm .tfm-preview,.topcoat-theme .tfm .over {
 background-color:color-mix(in srgb,var(--topcoat-accent) 8%,var(--topcoat-surface))
}
.topcoat-theme main :is(button.primary,button[aria-selected=true],button[aria-pressed=true]:not([style])){background:var(--topcoat-accent);color:var(--topcoat-on-accent)}
/* The playground embeds the blocks without their demo page styles. */
.topcoat-theme main :is(.tdk-top,.tfb-top,.tm-head,.tfm-top,.tour-intro) {
 flex-wrap:wrap; gap:12px; align-items:center
}
.topcoat-theme main :is(.tdk-top,.tfb-top,.tm-head,.tsh-head,.ttl-head,.tour-intro) h1,
.topcoat-theme .tn-head h2 {margin:0}
.topcoat-theme .tfm-top h1 {margin:0 auto 0 0}
.topcoat-theme main :is(.examples,.composer>div,.tour-intro) {
 display:flex; align-items:center; flex-wrap:wrap; gap:8px; margin-bottom:12px
}
.topcoat-theme .tour-intro {justify-content:space-between}
.topcoat-theme .composer {margin-bottom:18px}
.topcoat-theme main :is(.composer,.examples) button,.topcoat-theme .tly .resolve {
 font:inherit; padding:7px 12px; border:1px solid color-mix(in srgb,currentColor 30%,transparent); cursor:pointer
}
.topcoat-theme main :is(.tdk .work,.tly .sheet,.desk>div) {
 padding:clamp(14px,3vw,24px); overflow-wrap:anywhere; min-width:0
}
.topcoat-theme main :is(.tdk .work,.tly .sheet,.desk) textarea {
 display:block; width:100%; padding:12px 16px; margin:10px 0 14px; font:inherit; resize:vertical
}
.topcoat-theme .tdk .work textarea,.topcoat-theme .desk textarea {min-height:160px}
.topcoat-theme .tdk .work label,.topcoat-theme .desk label {display:block; margin-block:10px}
.topcoat-theme .tly .ticket {
 display:grid; gap:4px; width:100%; padding:12px 16px; font:inherit; text-align:left;
 border:0; border-bottom:1px solid color-mix(in srgb,currentColor 18%,transparent); cursor:pointer
}
.topcoat-theme main :is(.tly .ticket,.tm-list button,.ttl .ttl-name,.tdk-tabs button) {border-radius:0}
.topcoat-theme .desk,.topcoat-theme .desk-side {display:grid; gap:16px}
.topcoat-theme .desk>div {border:1px solid color-mix(in srgb,currentColor 22%,transparent); border-radius:var(--topcoat-radius)}
.topcoat-theme .desk input[type=date] {display:block; margin-top:6px; padding:8px 12px; max-width:100%}
.topcoat-theme .tb-mentions textarea {display:block; padding:16px; resize:vertical}
.topcoat-theme .tb-mentions output {display:block; overflow-wrap:anywhere}
.topcoat-theme .tb-mentions output:empty {margin:0}
.topcoat-theme .tcsh .tcsh-top {background:color-mix(in srgb,var(--topcoat-accent) 12%,var(--topcoat-surface))}
.topcoat-theme .tcsh .tcsh-top button {padding:6px 12px}
.topcoat-theme main :is(.tb-color,.tb-query,.tb-databuilder,.tb-gauge,.tb-cart,.tb-report) input:not([type=color],[type=range],[type=checkbox]) {
 padding-inline:12px; max-width:100%
}
.topcoat-theme .tb-report input,.topcoat-theme .tb-cart input {width:72px}
.topcoat-theme .tb-databuilder .tools input[type=number] {min-width:86px}
.topcoat-theme .tb-databuilder .schema div {gap:8px}
@media (min-width:680px) {
 .topcoat-theme .desk {grid-template-columns:minmax(0,2fr) minmax(220px,1fr)}
}
@media (max-width:650px) {
 .topcoat-theme .tfb-rule {grid-template-columns:minmax(0,1fr) minmax(0,1fr) var(--topcoat-control-height); gap:8px}
 .topcoat-theme .tfb-rule select:nth-child(2) {grid-column:2/-1}
 .topcoat-theme .tfb-rule input,.topcoat-theme .tfb-head button:not([aria-label]) {padding-inline:10px}
 .topcoat-theme .tfb-head {gap:8px}
}
@media (max-width:380px) {
 .topcoat-theme .tfb-rule {grid-template-columns:minmax(0,1fr) var(--topcoat-control-height)}
 .topcoat-theme .tfb-rule select,.topcoat-theme .tfb-rule select:nth-child(2) {grid-column:1/-1}
 .topcoat-theme .tfb-head select {flex-basis:100%}
 .topcoat-theme .tb-databuilder .schema input {flex-basis:100%}
 .topcoat-theme .tb-databuilder .schema select {flex:1}
 .topcoat-theme .tfb-rule input {grid-column:1}
}
.topcoat-theme .tcsh form {
 gap:10px; padding:6px 20px; color:var(--topcoat-accent); border-color:inherit;
 border-bottom-left-radius:inherit; border-bottom-right-radius:inherit
}
.topcoat-theme .tcsh form:focus-within {box-shadow:none; outline:2px solid currentColor; outline-offset:-2px}
.topcoat-theme .tcsh form input {padding:0; outline:none}
/* Use the same minimum target for actions and fields. Let button text wrap. */
@media (max-width:650px) {
 .topcoat-theme {--topcoat-control-height:44px}
}
.topcoat-theme main :is(button,.tb-action-dropdown summary,.tb-image .open):not(:where(
 .tb-gantt .plot *, .tm-pins *, .ttl-track *, .tb-color .swatches *, .tly-handle *, .tb-inspector .nodes *
)) {
 box-sizing:border-box; min-height:var(--topcoat-control-height)
}
.topcoat-theme main :is(select:not([multiple]):is(:not([size]),[size="0"],[size="1"]),input:not([type]),input:is(
 [type=text],[type=number],[type=search],[type=email],[type=password],[type=url],[type=tel],
 [type=date],[type=time],[type=color],[type=datetime-local]
)) {
 box-sizing:border-box; height:var(--topcoat-control-height); min-height:var(--topcoat-control-height);
 padding-block:6px; vertical-align:middle
}
.topcoat-theme main :is(.tb-action-dropdown summary,.tb-auth .providers button,.tdk-tabs button,.ttour button) {padding-block:6px}
.topcoat-theme main .tb-image .open {display:inline-flex; align-items:center}
.topcoat-theme main input[type=color] {width:var(--topcoat-control-height); padding:3px}
.topcoat-theme main .tfb button[aria-label^="Remove"],.topcoat-theme main .tn button[aria-label^="Dismiss"],
.topcoat-theme main :is(.tm-head,.tdf-info) button {min-width:var(--topcoat-control-height)}
.topcoat-theme main .tdk-tabs {min-height:var(--topcoat-control-height)}
.topcoat-theme main .tfm-list button:first-child {padding-block:8px}
.topcoat-theme .fb-gallery {background:var(--topcoat-surface); color:var(--topcoat-ink)}
.topcoat-theme .fb-gallery :is(h3 a,.fb-copy span) {color:var(--topcoat-accent)}
.topcoat-theme main .tf-input_group>span {display:flex; align-items:center; padding-block:0}
.topcoat-theme main .tly-handle {padding:6px 8px}
.topcoat-theme main .tly-handle button {width:32px; height:32px}
.topcoat-theme main .tly-panel {min-width:180px}
.topcoat-theme main .tb-inspector .nodes button {min-height:32px}
/* Keep preview controls consistent while preserving document and chart typography. */
.topcoat-theme main h1:not(:where(.tb-markdown article *)) {
 font-size:20px; font-weight:700; line-height:1.25; letter-spacing:-.02em
}
.topcoat-theme main :is(.tdk .work,.tly .sheet,.desk,.tb-sidebar,.tn-head,.panel,.ttour-card,.ttl dialog) h2 {
 font-size:18px; font-weight:600; line-height:1.3
}
.topcoat-theme main :is(.tools,.tcsh-top,.tce-head)>strong {font-size:15px; font-weight:600}
.topcoat-theme main :is(.tools,.examples,.composer,.tdf-head,.tdk-top,.tdk-tabs,.tfb-top,.tfb-head,
 .tfm-top,.tly-tools,.tm-head,.tsh-head,.ttl-head,.tn-tabs,.ttour,.tcsh-top,.tce-head,.panel) button:not([aria-label^="Remove"]),
.topcoat-theme main select, .topcoat-theme main .tf-calendar select {
 font-size:14px; font-weight:500; line-height:1.45
}
.topcoat-theme main button:is(.primary,[aria-selected=true],[aria-pressed=true]):not([style]) {font-weight:600}
.topcoat-theme main button :is(b,strong) {font-weight:700}
.topcoat-theme main :is(.tdk button.tdk-move,.tsh-bottom button) {font-size:13px; font-weight:500}
.topcoat-theme .tly .ticket small {font-size:13px; font-weight:400}
.topcoat-theme .tly .sheet h3 {font-size:16px; font-weight:600}
.topcoat-theme main input:is([type=text],[type=search],[type=date],[type=time],[type=number],:not([type])):not(:where(.tce *,.tcsh *,.tsh *,.ttl dialog *)) {
 font-family:system-ui,sans-serif; font-size:15px; font-weight:400
}
.topcoat-theme main :is(.tdk .work,.tly .sheet,.desk,.tb-comments,.tb-mentions) textarea {
 font-size:15px; font-weight:400; line-height:1.45
}
.topcoat-theme main :is(.tdk .work,.tly .sheet,.desk,.tour-intro,.composer,.tb-media,.tb-gauge) small,
.topcoat-theme main :is(.tdf-info label,.tm-area output,.tm-area a,.tb-activity time) {font-size:13px; font-weight:400}
.topcoat-theme .tdf-cell small {font-size:12px; min-width:2.5ch}
.topcoat-theme main :is(h1,h2,strong,output,.scale):not(:where(.tce *)){color:var(--topcoat-ink)}
.topcoat-theme main .tm-list button span,
.topcoat-theme main button:is([aria-pressed],[aria-selected],.primary) :is(strong,small,span,h2) {color:inherit}
.topcoat-theme main .tf-otp-boxes > span[data-empty],
.topcoat-theme main :is(input,textarea)::placeholder {color:var(--topcoat-muted);opacity:1}
.topcoat-theme main .tn [data-kind] button span {color:inherit}
.topcoat-theme .ttl .ttl-bar[data-state=planned] span {background:#d4dff6;color:#15294c}
.topcoat-theme .ttl .ttl-bar[data-state=complete] span {background:#187260;color:white}
.topcoat-theme .ttl .ttl-bar span {padding:1px 4px;border-radius:4px}
.topcoat-theme .tb-signature .surface[data-empty=true]::after {color:#526478}
/* Keep labels on the same color pair as the control that contains them. */
.topcoat-theme main .tb-slides .stage h2 {color:inherit}
.topcoat-theme main :is(.tdf-cell small,.tdf .comment,.tly-handle>span,.tb-onboarding label:has(:disabled)) {color:var(--topcoat-muted)}
.topcoat-theme main .tn-items>div[data-read=true] {opacity:1}
.topcoat-theme main .tn-items>div[data-read=true] button[aria-pressed=true] {
 background:var(--topcoat-surface); color:var(--topcoat-muted)
}
.topcoat-theme main .tn [data-kind]>button:last-child {color:var(--topcoat-muted)}
.topcoat-theme .tcsh-log {background:#121b20; color:#dfebe6}
.topcoat-theme .tb-gantt .plot button:not(.diamond) {
 background:linear-gradient(90deg,#176d5f var(--done),#385774 var(--done)) #385774; color:white
}

/* Keep hover feedback separate from keyboard focus and selection. */
.topcoat-theme .tce,.topcoat-theme .tcsh-log,.topcoat-theme .tb-slides .stage {--topcoat-focus:#a4dcff}
@media (hover:hover) {
 .topcoat-theme main button:enabled:hover:not(:where([style],.primary,.tb-auth .providers button:first-child,[aria-pressed=true],[aria-selected=true],[aria-current=true],.tce *,.ttl-bar)) {
  background-color:color-mix(in srgb,var(--topcoat-accent) 15%,var(--topcoat-surface))
 }
 .topcoat-theme main :is(button:enabled,select:enabled,input:enabled,textarea:enabled,summary,.open):hover:not(:where(.tcsh input)) {
  box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--topcoat-focus) 65%,transparent)
 }
 .topcoat-theme main button:is(.primary,[aria-selected=true],[aria-pressed=true]):enabled:hover,
 .topcoat-theme main .tb-auth .providers button:first-child:hover:enabled,
 .topcoat-theme main .tb-action-dropdown summary:hover {
  box-shadow:inset 0 0 0 2px color-mix(in srgb,currentColor 65%,transparent)
 }
 .topcoat-theme main a:hover {text-decoration:underline 2px; text-underline-offset:3px}
 .topcoat-theme .tcsh form:hover:not(:focus-within) {box-shadow:inset 0 0 0 1px var(--topcoat-focus)}
}
/* Inset rings remain visible inside clipped panels and scrolling lists. */
.topcoat-theme main :focus-visible,
.topcoat-theme main .tb-image .open:focus-within {
 outline:2px solid var(--topcoat-focus); outline-offset:-3px
}
.topcoat-theme main :is(a,summary):focus-visible {outline-offset:2px}
.topcoat-theme main :is(button.primary,button[aria-selected=true],button[aria-pressed=true],.tb-auth .providers button:first-child):focus-visible {
 outline-color:currentColor; outline-offset:-4px
}
.topcoat-theme main :is(input,select,textarea,.tb-action-dropdown summary):focus-visible:where(:not(.sr-only,.tcsh form input,.tf-input_group input,.tb-image .open input,[aria-invalid=true])),
.topcoat-theme main .tf-input_group:focus-within {
 border-color:var(--topcoat-focus);
 outline:2px solid color-mix(in srgb,var(--topcoat-focus) 15%,transparent);
 outline-offset:0;
}
.topcoat-theme main :is(.tcsh form,.tf-input_group,.tb-image .open) input:focus-visible {outline:none}
.topcoat-theme main .tb-action-dropdown button:enabled:focus-visible {
 background-color:var(--topcoat-surface); color:var(--topcoat-ink)
}
.topcoat-theme main :is(button,input,select,textarea):disabled,
.topcoat-theme main :is(.tools,.tb-action-dropdown) button:disabled {
 opacity:1; color:var(--topcoat-muted); cursor:not-allowed;
 background-color:color-mix(in srgb,var(--topcoat-ink) 8%,var(--topcoat-surface));
 filter:none; text-decoration:none
}
@media (forced-colors:active) {
 .topcoat-theme main :focus-visible {outline-color:Highlight}
}
` + (tokens["--topcoat-ink"] === "#ffffff" ? darkStyles : "")
  );
}
const embeddedTheme = () => mode === "themes" && window.parent !== window;

function page(inline = false) {
  let markup = draft.html;
  for (const [url, data] of Object.entries(original.assets || {})) {
    markup = markup.replaceAll(url, data);
  }
  const escape = (s, tag) =>
    s.replace(new RegExp("</" + tag, "gi"), "<\\/" + tag);
  const guard =
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; media-src blob: data:; base-uri 'none'; form-action 'none'\">";
  return (
    "<!doctype html><html lang=en><meta charset=utf-8>" +
    guard +
    "<meta name=viewport content='width=device-width,initial-scale=1'><style>*{box-sizing:border-box}body{margin:0;padding:18px;font:15px system-ui}h1{font-size:20px;margin:0 0 16px}" +
    escape(draft.css, "style") +
    "\n" +
    stylesheet() +
    (inline ? `
      body.topcoat-theme{padding:0;display:flow-root}
      .topcoat-theme main>section:has(>.tools:first-child){border-radius:0 0 var(--topcoat-radius) var(--topcoat-radius)}
      .tb-select .options{max-height:none}
    ` : "") +
    "</style><body class='embed topcoat-theme'><script>addEventListener('error',e=>parent.postMessage({id:'" +
    renderID +
    "',error:e.message},'*'));addEventListener('DOMContentLoaded',()=>parent.postMessage({id:'" +
    renderID +
    "',ready:true},'*'))<\/script>" +
    markup +
    (inline ? `<script>
      new ResizeObserver(([entry]) => {
        parent.postMessage({id:"${renderID}",height:Math.ceil(entry.contentRect.height)}, "*");
      }).observe(document.body);
    </script>` : "") +
    "<script>" +
    escape(draft.js, "script") +
    "<\/script></body></html>"
  );
}
function mountPreview(html, fallback = false) {
  clearTimeout(previewTimer);
  const frame = previewTemplate.cloneNode(false);
  // Some browsers leave about:srcdoc blank. Retry in an opaque data document
  // with the same sandbox and content security policy.
  if (fallback)
    frame.src = "data:text/html;charset=utf-8," + encodeURIComponent(html.toWellFormed());
  else frame.srcdoc = html;
  $("preview").replaceWith(frame);
  previewTimer = setTimeout(() => {
    if (!fallback) return mountPreview(html, true);
    $("status").className = "error";
    $("status").textContent = "Preview didn't start. Select Run to retry.";
  }, fallback ? 5000 : 1500);
}
function render() {
  if (!draft) return;
  clearTimeout(timer);
  renderID = crypto.randomUUID();
  $("status").textContent = "Starting preview…";
  $("status").className = "";
  const l = lightness($("accent").value);
  $("contrast").textContent =
    "Button contrast " +
    Math.max(1.05 / (l + 0.05), (l + 0.05) / 0.05).toFixed(2) +
    ":1";
  try {
    sessionStorage.setItem(
      "topcoat-theme",
      JSON.stringify(
        ["preset", "accent", "surface", "radius"].map((id) => $(id).value),
      ),
    );
  } catch {}
  $("tokens").textContent = stylesheet();
  TopcoatCode.colorize($("tokens"), "css");
  mountPreview(page(embeddedTheme()));
}
function preset() {
  const [a, s, r] = presets[$("preset").value];
  $("accent").value = a;
  $("surface").value = s;
  $("radius").value = r;
  render();
}
function save(content, ext) {
  const url = URL.createObjectURL(new Blob([content], { type: "text/plain" }));
  const a = document.createElement("a");
  a.download = "topcoat-" + current + "." + ext;
  a.href = url;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}
window.addEventListener("message", (e) => {
  if (e.source !== $("preview").contentWindow || e.data?.id !== renderID) return;
  if (embeddedTheme() && Number.isSafeInteger(e.data.height) && e.data.height > 0) {
    $("preview").style.height = Math.min(e.data.height, 20000) + "px";
  } else if (typeof e.data.error === "string") {
    clearTimeout(previewTimer);
    $("status").className = "error";
    $("status").textContent = e.data.error.slice(0, 250);
  } else if (e.data.ready && $("status").textContent === "Starting preview…") {
    clearTimeout(previewTimer);
    $("status").textContent = "Preview updated";
  }
});
$("search").oninput = () => {
  if (index) filter();
};
$("method").onchange = commands;
for (const b of document.querySelectorAll("[data-tab]"))
  b.onclick = () => selectTab(b.dataset.tab);
$("editor").oninput = () => {
  clearTimeout(previewTimer);
  draft[tab] = editor.value;
  paintEditor();
  clearTimeout(timer);
  $("status").textContent = "Pending changes";
  if ($("auto").checked) timer = setTimeout(render, 420);
};
$("auto").onchange = () => {
  clearTimeout(timer);
  if ($("auto").checked) render();
};
$("editor").onkeydown = (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
    e.preventDefault();
    render();
  }
};
$("reset").onclick = () => {
  if (
    Object.keys(original).some((k) => draft[k] !== original[k]) &&
    !confirm("Discard edits to this example?")
  )
    return;
  Object.assign(draft, original);
  selectTab(tab);
  render();
};
$("run").onclick = render;
$("preset").onchange = preset;
for (const key of ["accent", "surface", "radius"]) $(key).oninput = render;
$("palette").addEventListener("dropdownaction", ({ detail }) => {
  if (detail === "css") save(stylesheet(), "css");
  if (detail === "json") save(JSON.stringify(theme(), null, 2), "json");
  if (detail === "html") save(page(), "html");
});
document.addEventListener("click", event => {
  const link = event.target.closest("nav a, #play");
  if (!index || !link || event.defaultPrevented || event.button !== 0 ||
      event.ctrlKey || event.shiftKey || event.metaKey || event.altKey ||
      link.origin !== location.origin || !["/docs", "/playground", "/themes"].includes(link.pathname)) return;
  event.preventDefault();
  history.pushState(null, "", link.href);
  $("search").value = "";
  load().catch(fail);
});
window.onpopstate = () => load().catch(fail);
preset();
try {
  const values = JSON.parse(sessionStorage.getItem("topcoat-theme"));
  if (Array.isArray(values) && Object.hasOwn(presets, values[0]))
    ["preset", "accent", "surface", "radius"].forEach(
      (id, i) => ($(id).value = values[i]),
    );
} catch {}
read("/docs-index.json", true)
  .then((data) => {
    index = data;
    return load();
  })
  .catch(fail);
