// Keep the live DOM in place so switching tabs preserves edits and iframe state.
(() => {
  const style = document.createElement("style");
  style.textContent = `
@import url("/dropdowns.css");

.skill-command{display:flex;gap:9px;align-items:center;flex-wrap:wrap;font:500 14px/1.5 system-ui;margin:14px 0}
.skill-command > button,.skill-command select{background:transparent;color:inherit;font:inherit;border:1px solid #87929880;border-radius:6px;padding:6px;cursor:pointer}
.tb-local{margin:16px 0}.tb-local summary{cursor:pointer;font-weight:600}
.tb-home,.tb-related{font:500 14px/1.5 system-ui,sans-serif;letter-spacing:normal}
.tb-home{display:inline-block;color:inherit;text-decoration:none;margin:0 0 20px}
.tb-related{margin:40px 0 10px;padding-top:22px;border-top:1px solid #7774}
.tb-related a{color:inherit;text-decoration:none}
.tb-related>div{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(210px,100%),1fr));gap:12px;margin-top:14px}
.tb-related>div a{display:grid;gap:4px;border:1px solid #8885;border-radius:12px;padding:18px}
.tb-related span{font-weight:400;opacity:.8}
.tb-home:hover,.tb-related>a:hover{text-decoration:underline}
.tb-related>div a:hover{border-color:currentColor}
main.h-dvh>.tb-example-tabs{padding:0 16px;margin:0;position:relative;z-index:45;flex-shrink:0}
main.h-dvh>.tb-example-tabs .tb-home{margin:0 auto 0 0}
.tb-example-tabs summary{cursor:pointer}
.tb-example-tabs .tb-related{position:absolute;right:12px;top:100%;background:Canvas;color:CanvasText;border:1px solid #8885;border-radius:12px;padding:15px;margin:0;max-width:92vw}
@media(max-width:550px){main.h-dvh>.tb-example-tabs{gap:5px 12px}main.h-dvh>.tb-example-tabs .tb-home{width:100%;padding-top:6px}}
.tb-example-tabs,.tb-file{display:flex;align-items:center;gap:12px;font:500 14px/1.4 system-ui,sans-serif;flex-wrap:wrap}
.tb-example-tabs{color:inherit;border-bottom:1px solid #85858542;margin-bottom:14px}
.demo>.tb-example-tabs,.example>.tb-example-tabs{margin:0;padding:0 16px}
.tb-example-tabs button,.tb-file button{cursor:pointer;border:0;color:inherit;background:transparent;font:inherit;padding:11px 4px;border-bottom:2px solid transparent}
.tb-example-tabs button[aria-selected=true]{border-color:currentColor;font-weight:650}
.tb-example-tabs button[aria-selected=false]{opacity:.68}
.tb-example-tabs a{margin-left:auto;color:inherit;font-size:13px;text-decoration:none}
.tb-example-tabs a:hover{text-decoration:underline}
.tb-code{background:#172126;color:#eef4f2;border-radius:12px;overflow:hidden;min-width:0;margin:12px 0}
.tb-code .tb-file{padding:8px 16px;border-bottom:1px solid #ffffff30}
.tb-file select{min-width:0;max-width:100%;background:#25363e;color:white;padding:6px 9px;border:1px solid #ffffff40;border-radius:6px;font:inherit}
.tb-file .tb-native-select{flex:1 1 14rem;min-width:0}
.tb-file select{width:100%}
.tb-file .tb-native-select span,.skill-command .tb-native-select span{position:absolute;clip-path:inset(50%);width:1px;height:1px;overflow:hidden}
.tb-file button{margin-left:auto;padding:6px}
.tb-code pre{margin:0;padding:18px;background:transparent;color:inherit;white-space:pre;overflow:auto;max-height:min(65vh,680px);font:13px/1.65 ui-monospace,monospace;tab-size:4;text-align:left}
.tb-code[hidden],.tb-away{display:none!important}
`;
  document.head.append(style);
  function mount(slug, preview, github, label, extra) {
    if (!preview.length) return;
    const id = "tb-" + slug;
    const bar = document.createElement("div");
    bar.className = "tb-example-tabs";
    bar.innerHTML =
      '<div role="tablist"><button type="button" role="tab">Preview</button> <button type="button" role="tab">Code</button></div>';
    bar.firstChild.setAttribute("aria-label", label);
    {
      const a = document.createElement("a");
      a.href = github || "/code/" + slug + ".html";
      a.target = "_blank";
      a.rel = "noopener";
      a.textContent = github ? "GitHub ↗" : "Open source ↗";
      bar.append(a);
    }
    const panel = document.createElement("div");
    panel.className = "tb-code";
    panel.id = id + "-code";
    panel.setAttribute("role", "tabpanel");
    panel.innerHTML = `<div class="tb-file"><!-- source --></div>`;
    const block = TopcoatCode.create("", "plain", false);
    panel.append(block);
    const file = panel.querySelector("select"),
      copy = block.querySelector("button"),
      code = block.querySelector("code");
    let loading = false;
    async function load() {
      if (loading) return;
      loading = true;
      copy.disabled = true;
      code.textContent = "Loading source…";
      try {
        const [response, syntax] = await Promise.all([
          fetch("/code/" + slug + ".html"),
          import("/language-picker.js").catch(() => null),
        ]);
        if (!response.ok) throw Error();
        const page = new DOMParser().parseFromString(
          await response.text(),
          "text/html",
        );
        const docs = Array.from(page.querySelectorAll("section"), (s) => [
          s.querySelector("h2").firstChild.textContent.trim(),
          s.querySelector("code"),
        ]);
        if (!docs.length) throw Error();
        let picker;
        function showFile(index) {
          const source = docs[index][1];
          if (syntax) {
            picker?.remove();
            picker = syntax.languagePicker(code, source);
            if (picker) panel.querySelector(".tb-file").append(picker);
          } else code.textContent = source.textContent;
          code.parentElement.scrollTo(0, 0);
          block.firstElementChild.firstElementChild.textContent = source.dataset.language || "plain";
        }
        const titles = docs.map(([title]) => title);
        if (syntax?.filePicker) {
          file.closest("label").replaceWith(syntax.filePicker(titles, showFile));
        } else {
          titles.forEach((title, i) => file.add(new Option(title, i)));
          file.onchange = () => showFile(file.selectedIndex);
        }
        showFile(0);
        copy.disabled = false;
      } catch {
        loading = false;
        code.textContent = "Source unavailable. Reopen Code to retry.";
      }
    }
    const tabs = [...bar.querySelectorAll("button")];
    if (!preview[0].id) preview[0].id = id + "-preview";
    preview[0].before(bar, panel);
    panel.setAttribute("aria-labelledby", id + "-tab-1");
    function select(index) {
      tabs.forEach((tab, i) => {
        tab.setAttribute("aria-selected", String(index === i));
        tab.tabIndex = index === i ? 0 : -1;
      });
      for (const el of [...preview, ...extra])
        el.classList.toggle("tb-away", index === 1);
      panel.hidden = index === 0;
      if (index) load();
    }
    tabs.forEach((tab, i) => {
      tab.id = id + "-tab-" + i;
      tab.setAttribute(
        "aria-controls",
        i
          ? panel.id
          : preview
              .map((el, j) => el.id || (el.id = id + "-part-" + j))
              .join(" "),
      );
      tab.onclick = () => select(i);
      tab.onkeydown = (e) => {
        if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(e.key)) return;
        e.preventDefault();
        const next = e.key === "Home" ? 0 : e.key === "End" ? 1 : 1 - i;
        select(next);
        tabs[next].focus();
      };
    });
    select(0);
  }
  const pairings = {
    sidebar: ["tabs", "breadcrumbs", "layout"],
    tabs: ["sidebar", "breadcrumbs", "layout"],
    breadcrumbs: ["sidebar", "tabs", "layout"],
    agent: ["artifacts", "reasoning", "prompt"],
    artifacts: ["agent", "reasoning", "prompt"],
    reasoning: ["agent", "artifacts", "prompt"],
    pricing: ["cart", "checkout", "grid"],
    cart: ["pricing", "checkout", "grid"],
    checkout: ["pricing", "cart", "grid"],
    inbox: ["mentions", "reactions", "comments"],
    mentions: ["inbox", "reactions", "comments"],
    reactions: ["inbox", "mentions", "comments"],
    modal: ["drawer", "popover", "forms"],
    drawer: ["modal", "popover", "forms"],
    popover: ["modal", "drawer", "forms"],
    markdown: ["slides", "canvas", "editor"],
    slides: ["markdown", "canvas", "media"],
    canvas: ["markdown", "slides", "whiteboard"],
    databuilder: ["query", "inspector", "grid"],
    query: ["databuilder", "inspector", "filters"],
    inspector: ["databuilder", "query", "tree"],
    heatmap: ["gauge", "sparkline", "graph"],
    gauge: ["heatmap", "sparkline", "metrics"],
    sparkline: ["heatmap", "gauge", "graph"],
    auth: ["settings", "onboarding", "forms"],
    settings: ["auth", "onboarding", "forms"],
    onboarding: ["auth", "settings", "tour"],
    select: ["datepicker", "color", "forms"],
    datepicker: ["select", "color", "forms"],
    color: ["select", "datepicker", "image"],
    comments: ["presence", "activity", "kanban"],
    presence: ["comments", "activity", "whiteboard"],
    activity: ["comments", "presence", "notify"],
    pdf: ["signature", "image", "files"],
    image: ["pdf", "media", "signature"],
    signature: ["pdf", "image", "forms"],
    gantt: ["timeline", "kanban", "calendar"],
    whiteboard: ["flow", "media", "dock"],
    media: ["image", "whiteboard", "files"],
    pivot: ["metrics", "report", "grid"],
    metrics: ["pivot", "report", "calendar"],
    report: ["pivot", "metrics", "sheet"],
    terminal: ["code", "files", "dock"],
    code: ["diff", "terminal", "files"],
    files: ["tree", "code", "upload"],
    dock: ["layout", "terminal", "code"],
    filters: ["grid", "sheet", "calendar"],
    tour: ["forms", "notify", "command"],
    grid: ["sheet", "graph", "filters"],
    sheet: ["grid", "graph", "upload"],
    calendar: ["graph", "grid", "timeline"],
    map: ["grid", "sheet", "tree"],
    notify: ["upload", "forms", "tour"],
    flow: ["whiteboard", "layout", "command"],
    forms: ["upload", "calendar", "notify"],
    kanban: ["timeline", "editor", "command"],
    editor: ["diff", "upload", "prompt"],
    tree: ["files", "command", "upload"],
    timeline: ["gantt", "kanban", "flow"],
    command: ["layout", "tree", "notify"],
    layout: ["dock", "editor", "command"],
    upload: ["forms", "notify", "media"],
    diff: ["editor", "tree", "layout"],
    prompt: ["graph", "upload", "command"],
  };
  const summaries = {
    sidebar: "Navigate workspace sections with a collapsible sidebar",
    tabs: "Switch accessible panels with arrow keys and Home or End",
    breadcrumbs: "Collapse long breadcrumb trails and navigate to ancestors",
    agent: "Track task progress with pause, resume and cancellation controls",
    artifacts: "Inspect, compare and download versioned text artifacts",
    reasoning: "Show a reviewable decision summary with evidence and assumptions",
    pricing: "Compare monthly and annual plan prices with a billing toggle",
    cart: "Adjust quantities, remove items and calculate a subtotal",
    checkout: "Review delivery options and preview an order total without processing payments",
    inbox: "Search messages, filter unread conversations and archive threads",
    mentions: "Complete handles inside a message with keyboard suggestions",
    reactions: "Toggle named reactions and update counts for one viewer",
    modal: "Confirm or cancel an action in a native modal dialog",
    drawer: "Open a side panel for contextual details and actions",
    popover: "Reveal contextual actions in a dismissible nonmodal popup",
    markdown: "Render Markdown with a generated outline and downloadable source",
    slides: "Present slides with keyboard controls, speaker notes and fullscreen mode",
    canvas: "Draw freehand paths and shapes with undo, redo and PNG export",
    databuilder: "Generate repeatable datasets with typed columns and JSON export",
    query: "Filter and sort local data with a visual query builder",
    inspector: "Browse nested JSON, search values and copy JSON Pointer paths",
    heatmap: "Explore values in a labeled heatmap with a shared color scale",
    gauge: "Compare a live reading against a target and warning threshold",
    sparkline: "Draw compact line and area charts with accessible point values",
    auth: "Build a sign-in and account menu around your identity provider",
    settings: "Edit grouped preferences and review unsaved changes",
    onboarding: "Track setup steps, prerequisites and completion progress",
    select: "Select a value, open an action dropdown or search grouped options",
    datepicker: "Pick a single date or range with local times and presets",
    color: "Convert colors, build gradients and measure text contrast",
    comments: "Discuss tasks in threads",
    presence: "See teammates and live cursors",
    activity: "Filter a project history",
    pdf: "Read and annotate PDFs",
    image: "Crop and resize images",
    signature: "Draw or type a signature",
    gantt: "Schedule dependent tasks",
    whiteboard: "Draw and arrange notes",
    media: "Browse images, audio and video",
    pivot: "Group records and inspect totals",
    metrics: "Compare trends and targets",
    report: "Print paginated statements",
    terminal: "Stream command output",
    code: "Edit source files",
    files: "Browse folders and previews",
    dock: "Move and resize tab groups",
    filters: "Combine nested query rules",
    tour: "Guide a user through a page",
    grid: "Sort and filter tables",
    sheet: "Edit spreadsheet formulas",
    calendar: "Pick a date range",
    graph: "Plot interactive charts",
    prompt: "Build a chat interface",
    upload: "Add file attachments",
    tree: "Browse nested folders",
    editor: "Write and preview Markdown",
    diff: "Compare code changes",
    notify: "Show alerts and progress",
    layout: "Arrange resizable panels",
    timeline: "Plan project milestones",
    kanban: "Move tasks between columns",
    command: "Search actions and shortcuts",
    flow: "Connect workflow steps",
    forms: "Validate multi-step forms",
  };
  function promote(main, name) {
    const back = document.createElement("a");
    back.className = "tb-home";
    back.href = "/";
    back.textContent = "← Back to Topcoat Blocks";
    const related = document.createElement("div");
    related.className = "tb-related";
    related.innerHTML =
      '<a href="/docs?library=' + name + '">Browse docs ↗</a> · <a href="/">More from Topcoat Blocks ↗</a><div></div>';
    for (const app of pairings[name]) {
      const link = document.createElement("a");
      link.href = "/" + app;
      link.innerHTML =
        "<strong>topcoat-" +
        app +
        " ↗</strong><span>" +
        summaries[app] +
        "</span>";
      related.lastChild.append(link);
    }
    if (["select", "datepicker", "color"].includes(name)) {
      const link = document.createElement("a");
      link.href = "/brand-studio";
      link.textContent = "Try the Brand studio template ↗";
      main.querySelector("#api").append(link);
    }
    if (["auth", "settings", "onboarding"].includes(name)) {
      const link = document.createElement("a");
      link.href = "/account-center";
      link.textContent = "Try the Account center template ↗";
      main.querySelector("#api").append(link);
    }
    if (["heatmap", "gauge", "sparkline"].includes(name)) {
      const link = document.createElement("a");
      link.href = "/traffic-monitor";
      link.textContent = "Try the Traffic monitor template ↗";
      main.querySelector("#api").append(link);
    }
    if (["databuilder", "query", "inspector"].includes(name)) {
      const link = document.createElement("a");
      link.href = "/data-lab";
      link.textContent = "Try the Data lab template ↗";
      main.querySelector("#api").append(link);
    }
    if (["markdown", "slides", "canvas"].includes(name)) {
      const link = document.createElement("a");
      link.href = "/publishing-desk";
      link.textContent = "Try the Publishing desk template ↗";
      main.querySelector("#api").append(link);
    }
    if (["comments", "presence", "activity"].includes(name)) {
      const workspace = document.createElement("p");
      workspace.innerHTML = 'Try live collaboration in the <a href="/workspace">team workspace ↗</a>.';
      main.querySelector("#api").append(workspace);
    }
    if (["pdf", "image", "signature"].includes(name)) {
      const review = document.createElement("p");
      review.innerHTML = 'Try all three tools in the <a href="/review">document review template ↗</a>.';
      main.querySelector("#api").append(review);
      if (name === "pdf") {
        const licenses = document.createElement("a");
        licenses.href = "/pdf/licenses.txt";
        licenses.textContent = "PDF.js and pdf-lib licenses";
        review.after(licenses);
      }
    }
    if (name === "prompt") {
      const bar = main.querySelector(".tb-example-tabs");
      bar.prepend(back);
      const more = document.createElement("details");
      more.innerHTML = "<summary>Libraries</summary>";
      more.append(related);
      bar.append(more);
    } else {
      main.prepend(back);
      main.append(related);
    }
  }
  const downloads = document.querySelectorAll('a[href*="/skills/topcoat-"][href$=".zip"]');
  for (const link of downloads) {
    if (link.pathname !== "/skills/topcoat-blocks.zip" || link.closest(".skills")) continue;
    const row = document.createElement("div");
    row.dataset.skill = "topcoat-blocks";
    link.before(row);
    link.textContent = "Download skill ZIP";
    if (row.parentElement.matches("p")) {
      const text = row.parentElement;
      text.before(row);
      text.replaceChildren(link);
    }
    const source = document.createElement("a");
    source.href = "/install.sh";
    source.textContent = "Inspect installer";
    link.before(source, " · ");
  }
  for (const row of document.querySelectorAll("[data-skill]")) {
    row.classList.add("skill-command");
    row.insertAdjacentHTML("afterbegin", `<!-- client -->`);
    const field = row.querySelector("label");
    const selector = field.querySelector("select");
    const blocks = row.querySelectorAll('[data-slot="code-block"][data-client]');
    if (blocks.length) {
      row.prepend("Install Topcoat Blocks skill");
      selector.onchange = () => {
        for (const block of blocks) block.hidden = block.dataset.client !== selector.value;
      };
      selector.onchange();
      continue;
    }
    const block = TopcoatCode.create("");
    const code = block.querySelector("code");
    selector.onchange = () => {
      code.textContent = "curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- " + selector.value;
      TopcoatCode.colorize(code, "sh");
    };
    row.replaceChildren("Install Topcoat Blocks skill", field, block);
    selector.onchange();
  }
  const name = document.getElementById("catalog") ? "" : location.pathname.split("/")[1];
  if (name === "foundations") {
    for (const install of document.querySelectorAll(".fb-sample > .fb-copy")) {
      const command = install.querySelector("code").textContent;
      install.replaceWith(TopcoatCode.create(command));
    }
    return;
  }
  const template = document.querySelector("#demo > .work");
  if (template) {
    mount(name, [template], null, document.title.split(" · ")[0], []);
    return;
  }
  if (name === "workspace") {
    const main = document.querySelector("#workspace");
    mount("team-workspace", [...main.children], null, "Team workspace", []);
    return;
  }
  if (name === "review") {
    const main = document.querySelector("#review");
    mount("document-review", [...main.children], null, "Document review", []);
    return;
  }
  if (name === "dashboard") {
    const main = document.querySelector("#fieldwork");
    mount("sales-dashboard", [...main.children], null, "Sales dashboard", []);
    return;
  }
  if (name === "ide") {
    const main = document.querySelector("#studio");
    mount(
      "studio-ide",
      [...main.children].filter((el) => !el.matches("footer")),
      null,
      "Studio IDE",
      [],
    );
    return;
  }
  if (name === "prompt") {
    const main = document.querySelector("main");
    const slug = location.pathname.split("/").filter(Boolean).pop();
    const source = main.querySelector('a[href*="/blob/main/site/src/"]');
    const content = [...main.children].filter(
      (el) => !el.matches("style,script,a"),
    );
    mount("prompt-" + slug, content, source?.href, "Prompt", []);
    if (source?.parentElement === main) source.remove();
    promote(main, name);
    return;
  }
  if (name) {
    if (document.body.classList.contains("embed")) return;
    const main = document.querySelector("main");
    const nodes = [...main.children];
    promote(main, name);
    const end = nodes.findIndex((el) => el.matches("article,.docs,.guide"));
    if (end < 1) return;
    // Only upgrade documentation, never a live editor or its preview.
    for (const pre of main.querySelectorAll("article.guide > section > pre, article > pre, .docs > pre")) {
      if (pre.querySelector("code")) {
        const shell = pre.textContent.trimStart().startsWith("topcoat");
        TopcoatCode.upgrade(pre, shell ? "sh" : "rust", true);
      }
    }
    const start = name === "grid" || name === "calendar" ? 2 : 0;
    mount(
      "topcoat-" + name,
      nodes.slice(start, end),
      "https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-" + name + "/site/src/" +
        name +
        ".rs",
      name,
      [],
    );
    return;
  }
  for (const box of document.querySelectorAll(
    "#prompt,#grid,#examples .example",
  )) {
    const head = box.querySelector(".caption,.tools");
    const link = [...head.querySelectorAll("a")].find((a) =>
      a.textContent.includes("View code"),
    );
    if (!link) continue;
    const local = link.pathname.startsWith("/code/");
    const slug = box.id.endsWith("-example") && !local
      ? "topcoat-" + box.id.slice(0, -"-example".length)
      : box.id;
    const preview = [...box.children].filter((el) => el !== head);
    mount(slug, preview, local ? null : link.href, box.id, [
      ...head.querySelectorAll("button"),
    ]);
    link.remove();
  }
})();
