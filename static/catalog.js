(function catalog() {
  const root = document.querySelector("#catalog");
  const find = root.querySelector("#find");
  const cards = root.querySelector("#cards");
  const more = root.querySelector("#more");
  const filters = [...root.querySelectorAll("[data-category]")];
  const groups = {
    foundations: "foundations",
    forms:
      "select calendar datepicker color forms auth settings upload onboarding signature",
    navigation: "breadcrumbs command sidebar tabs tour tree",
    data: "grid filters databuilder query inspector pivot sheet report files",
    charts: "graph gauge heatmap metrics sparkline map gantt",
    layout: "layout dock drawer popover modal",
    feedback: "notify reactions",
    editors:
      "flow editor code diff markdown slides canvas image media pdf terminal whiteboard",
    ai: "prompt agent artifacts reasoning",
    commerce: "pricing cart checkout",
    collaboration: "activity comments presence mentions inbox kanban timeline",
  };
  const special = {
    input_otp: "OTP input",
    json_inspector: "JSON inspector",
    kbd: "Keyboard shortcut",
    pdf_viewer: "PDF viewer",
    spark_line: "Sparkline",
    heat_map: "Heatmap",
    side_nav: "Side navigation",
    textarea: "Text area",
    menubar: "Menu bar",
  };
  const human = (id) =>
    special[id] || (id[0].toUpperCase() + id.slice(1)).replaceAll("_", " ");
  const entries = [];
  const uiNames = new Set(root.dataset.builtins.split(" ").filter(Boolean));
  function add(lib, module, builtin = false) {
    const id = lib === "foundations" ? module.replace(/^foundation_/, "") : module;
    const group = Object.keys(groups).find((key) =>
      groups[key].split(" ").includes(lib),
    );
    const foundation = lib === "foundations";
    entries.push({
      module,
      lib,
      id,
      builtin,
      customized: foundation && !builtin && uiNames.has(id),
      group,
      title: module === "foundation_select" ? "Select (Foundations)" : human(id),
      demo: `/${lib}` + (foundation ? `#${id}` : ""),
      code: `/code/${{ graph: "forecast", prompt: "prompt" }[lib] || "topcoat-" + lib}.html`,
      command: (builtin ? "topcoat ui add " : "topcoat-blocks add ") + module,
    });
  }
  for (const [lib, ids] of Object.entries(registry))
    ids.forEach((id) => add(lib, id));
  for (const id of uiNames) {
    if (!entries.some(row => row.lib === "foundations" && row.id === id))
      add("foundations", id, true);
  }
  const featured = [
    "select",
    "area_chart",
    "date_picker",
    "data_grid",
    "prompt_input",
    "slider",
    "kanban_board",
    "color_picker",
    "bar_chart",
    "file_upload",
    "tab_group",
    "command_palette",
  ];
  function rank(row) {
    const i = featured.indexOf(row.id);
    return row.builtin || row.customized || i < 0 ? featured.length : i;
  }
  entries.sort((a, b) => rank(a) - rank(b) || a.title.localeCompare(b.title));
  const templates = [
    "sales-dashboard:dashboard",
    "studio-ide:ide",
    "team-workspace:workspace",
    "document-review:review",
    "publishing-desk",
    "data-lab",
    "traffic-monitor",
    "account-center",
    "brand-studio",
    "traffic-dashboard:calendar",
    "file-workspace:tree",
    "support-inbox:layout",
  ].map((pair) => {
    const [id, path = id] = pair.split(":");
    return {
      id,
      title: human(id.replaceAll("-", "_")).replace("Ide", "IDE"),
      group: "templates",
      demo: `/${path}`,
      code: `/code/${["layout", "tree", "calendar"].includes(path) ? "topcoat-" + path : id}.html`,
      image: `/${id}.jpg`,
    };
  });

  const glyph = (path) =>
    `<svg viewBox="0 0 24 24" aria-hidden="true">${path}</svg>`;
  const source = glyph('<path d="m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16"/>');
  const copy = glyph(
    '<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M15 5V4a1 1 0 0 0-1-1H4a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h1"/>',
  );
  const arrow = glyph('<path d="M6 18 18 6M6 6h12v12"/>');
  const check = glyph('<path d="m4 12 5 5L20 6"/>');
  const down = glyph('<path d="m6 9 6 6 6-6"/>');

  function thumbnail({ id, image }) {
    if (image) return `<img loading="lazy" src="${image}" alt="">`;
    const plate = (inner) => `<div class="plate">${inner}</div>`;
    const line = (text, right = "") =>
      `<div class="mini-row">${text}<span>${right}</span></div>`;
    const list = (...items) =>
      plate(items.map((item) => line(...item)).join(""));
    const chip = (text) => `<b class="mini-tag">${text}</b>`;
    const bars = [30, 57, 39, 72, 50, 81, 65, 96, 70, 88, 59, 95];
    const colors = [
      "#f54916",
      "#f7a224",
      "#12ae87",
      "#339dec",
      "#6366f1",
      "#b66ad9",
      "#eb6298",
    ];
    switch (id) {
      case "select":
      case "search_select":
      case "model_selector":
      case "branch_picker":
        return `<div class="mini-select">${plate(line(id === "model_selector" ? "Choose model" : id === "branch_picker" ? "Branch" : "Framework", down))}${list(["Topcoat", check], ["Leptos"], ["Dioxus"])}</div>`;
      case "date_picker":
      case "date_range_picker":
        return plate(
          line("December 2026", "‹　 ›") +
            `<div class="mini-days">${["S", "M", "T", "W", "T", "F", "S", "", "", ...Array.from({ length: 31 }, (_, i) => i + 1)].map((n) => `<span class="${n === 17 ? "picked" : id === "date_range_picker" && n > 17 && n < 22 ? "range" : ""}">${n}</span>`).join("")}</div>`,
        );
      case "area_chart":
      case "line_chart":
      case "chart":
      case "spark_line":
        return `<div class="mini-plot">${line("Weekly visitors", chip("+18.4%"))}<strong>24,816</strong><svg viewBox="0 0 220 70" aria-hidden="true">
          <path d="M0 57Q12 56 21 45T44 41T66 33T88 29T108 39T132 23T154 19T176 24T196 15T220 4${id === "line_chart" ? "" : "V70H0Z"}" fill="${id === "line_chart" ? "none" : "currentColor"}" fill-opacity=".13" stroke="none"/>
          <path d="M0 57Q12 56 21 45T44 41T66 33T88 29T108 39T132 23T154 19T176 24T196 15T220 4"/></svg></div>`;
      case "bar_chart":
      case "chart_axis":
      case "chart_tooltip":
      case "chart_legend":
        return `<div class="mini-plot">${line("Downloads", "Last 12 months")}<div class="mini-bars">${bars.map((h) => `<i style="height:${h}%"></i>`).join("")}</div></div>`;
      case "radial_gauge":
      case "pie_chart":
        return `<div class="mini-pie"><b>72%</b></div>`;
      case "heat_map":
        return `<div class="mini-heat">${Array.from({ length: 84 }, (_, i) => `<i style="opacity:${(((i * 13) % 19) + 2) / 21}"></i>`).join("")}</div>`;
      case "color_picker":
        return plate(
          `<div class="mini-color"></div>${line("#FC5A1B", colors.map((c) => `<i style="background:${c}"></i>`).join(""))}`,
        );
      case "slider":
      case "progress":
      case "context_meter":
        return plate(
          line(id === "slider" ? "Default slider" : "Progress", "65%") +
            `<div class="mini-track ${id}"></div>`,
        );
      case "prompt_input":
      case "mention_input":
      case "message_edit":
      case "textarea":
        return plate(
          `<p>Ask a question…</p><br>${line("＋　 Attach", '<b class="mini-send">↑</b>')}`,
        );
      case "input_otp":
        return `<div class="mini-otp">${[4, 2, 8, "", "", ""].map((n) => `<b>${n}</b>`).join("")}</div>`;
      case "kanban_board":
      case "project_timeline":
      case "gantt_chart":
        return `<div class="mini-board">${["To do", "In progress", "Done"].map((t, i) => `<div>${t}${plate(["Design", "Review", "Build"][i] + `<i style="background:${colors[i]}"></i>`)}${i === 1 ? "" : plate(i ? "Plan" : "Write")}</div>`).join("")}</div>`;
      case "data_grid":
      case "table":
      case "spreadsheet":
      case "pivot_table":
        return list(
          ["Project　 ↓", "Status"],
          ["Website", chip("Active")],
          ["Studio", chip("Active")],
          ["Research", "Draft"],
        );
      case "file_upload":
      case "prompt_file_upload":
      case "attachment":
        return `<div class="mini-drop">${glyph('<path d="M12 16V3m-6 6 6-6 6 6M4 15v5h16v-5"/>')}Drop files here</div>`;
      case "button_group":
        return plate('<b class="mini-action">Previous</b>　 2 / 5　 Next');
      case "toggle_group":
        return plate('Left　 <b class="mini-action">Center</b>　 Right');
      case "tabs":
      case "tab_group":
      case "navigation_menu":
      case "menubar":
        return plate(
          `<b class="mini-action">Overview</b>　　 Activity　　 Team`,
        );
      case "checkbox_group":
        return plate(line("Design", '<b class="mini-checkbox">✓</b>') +
          line("Research", '<b class="mini-checkbox"></b>'));
      case "switch":
      case "toggle":
      case "checkbox":
      case "radio_group":
        return plate(line("Notifications", `<b class="mini-${id}">✓</b>`));
      case "button":
      case "copy_button":
        return `<b class="mini-action">${id === "button" ? "Save changes" : "Copy code"}</b>`;
      case "command_palette":
        return list(
          ["⌕　Search…", "Esc"],
          ["New file", "⌘ N"],
          ["Open project", "⌘ O"],
          ["Settings", "⌘ ,"],
        );
      case "dropdown":
      case "dropdown_menu":
      case "context_menu":
      case "action_popover":
      case "popover":
        return list(["Edit", "⌘ E"], ["Duplicate", "⌘ D"], ["Delete", "⌫"]);
      case "collapsible":
      case "accordion":
      case "scroll_area":
        return list(
          ["Getting started", down],
          ["Configuration", down],
          ["Deployment", down],
        );
      case "breadcrumb":
      case "breadcrumb_trail":
        return plate("Home　 /　 Projects　 /　 Studio");
      case "pagination":
      case "carousel":
        return plate(`‹　　 1　 <b class="mini-action">2</b>　 3　　 ›`);
      case "avatar":
      case "presence_bar":
      case "hover_card":
        return `<div class="mini-people">${["JD", "AM", "RL"]
          .slice(0, id === "avatar" ? 1 : 3)
          .map((n, i) => `<b style="background:${colors[i + 2]}">${n}</b>`)
          .join("")}</div>`;
      case "badge":
      case "item":
        return chip("●　Active");
      case "kbd":
        return plate("⌘　 K");
      case "toast":
      case "alert":
      case "notification_center":
        return plate(line("✓　Changes saved", "×"));
      case "confirm_modal":
      case "alert_dialog":
      case "dialog":
      case "tool_approval":
        return plate(
          "Confirm changes?<br><br>Cancel　　 <b class='mini-action'>Confirm</b>",
        );
      case "file_tree":
      case "file_browser":
      case "side_nav":
      case "sidebar":
        return list(
          ["⌄　Workspace"],
          ["　　 Assets", "12"],
          ["　　 Projects", "3"],
          ["　　 Archive", "8"],
        );
      case "spinner":
      case "loader":
        return '<div class="mini-spinner"></div>';
      case "skeleton":
        return plate("━━━━━━<br>━━━━━━━━━━━━━━<br>━━━━━━━━━");
      case "reaction_bar":
      case "feedback_bar":
        return plate("♡　12　　 +1　 4　　 ＋");
      case "input_group":
      case "field":
      case "input":
      case "label":
      case "floating":
        return `<div>Email address${plate("name@example.com")}</div>`;
      case "separator":
        return "━━━━━━　 or　 ━━━━━━";
      case "typography":
      case "direction":
        return '<strong style="font-size:46px">Aa</strong>';
      case "aspect_ratio":
      case "image":
      case "media_gallery":
      case "image_editor":
        return '<div class="mini-landscape">16 ∶ 9</div>';
      case "tooltip":
        return '<b class="mini-action">Add to favorites</b>';
      case "empty":
        return plate("No results found");
      case "code_editor":
      case "code_block":
      case "terminal_console":
      case "code_diff":
      case "diff":
      case "json_inspector":
        return plate(
          `<code>${id === "terminal_console" ? "$ topcoat dev<br>  Ready on localhost" : id.includes("diff") ? "− let count = 1;<br>+ let count = 2;" : "fn main() {<br>　 render(view);<br>}"}</code>`,
        );

      case "activity_feed":
        return list(
          ["Alex joined", "Now"],
          ["Sam shared a file", "2m"],
          ["Draft saved", "8m"],
        );
      case "auth_panel":
        return list(
          ["Sign in"],
          ["name@example.com"],
          ["••••••••", chip("Continue")],
        );
      case "settings_panel":
        return list(
          ["Preferences", down],
          ["Language", "English"],
          ["Theme", "System"],
        );
      case "form_wizard":
        return list(["Account", "1 of 3"], ["Name", "Alice"], ["Next", arrow]);
      case "onboarding_checklist":
        return list(
          ["✓　Create project"],
          ["✓　Add a file"],
          ["○　Invite teammates"],
        );
      case "guided_tour":
        return list(
          ["Explore your project", "1 / 4"],
          ["Skip tour", chip("Next")],
        );
      case "flow_canvas":
        return `<div class="mini-flow">${plate("Start")} → ${plate("Review")}</div>`;
      case "drawing_canvas":
      case "drawing_board":
      case "signature_pad":
        return plate(
          `<svg class="sketch" viewBox="0 0 160 78"><path d="${id === "signature_pad" ? "M10 48Q52 -10 38 30T55 38T64 48Q84 8 76 46T118 38Q87 68 148 39L28 59" : "M28 51L47 18L66 51ZM82 18H116V51H82Z"}"/></svg>`,
        );
      case "marker_map":
        return `<div class="mini-landscape street-map">${glyph('<path d="M12 22Q4 13 4 9a8 8 0 1 1 16 0q0 4-8 13Z"/><circle cx="12" cy="9" r="3"/>')}</div>`;
      case "shopping_cart":
        return list(
          ["Your cart", "2 items"],
          ["Sketchbook", "−　1　+"],
          ["Pencil", "−　1　+"],
        );
      case "checkout_review":
        return list(["Subtotal", "$42"], ["Shipping", "$6"], ["Total", "$48"]);
      case "plan_picker":
        return list(
          ["Starter", "Free"],
          ["Pro", chip("$24 / mo")],
          ["Team", "$60 / mo"],
        );
      case "comment_thread":
      case "conversation":
        return list(["Jo", "Ready to ship?"], ["Alex", chip("Looks good!")]);
      case "message_inbox":
        return list(
          ["Inbox", chip("2 unread")],
          ["Alex　 Design review", "9:21"],
          ["May　 Launch", "8:30"],
        );
      case "data_builder":
        return list(
          ["Field", "Type"],
          ["Title", "Text"],
          ["Price", "Number"],
          ["+ Add field"],
        );
      case "query_builder":
      case "filter_builder":
        return list(
          ["Where", "＋"],
          ["Status　 is", chip("Active")],
          ["Owner　 is", "Sam"],
        );
      case "dock_workspace":
      case "side_drawer":
      case "split_layout":
        return plate(
          `<div class="mini-panes"><i></i><i></i>${id === "dock_workspace" ? "<i></i>" : ""}</div>`,
        );
      case "markdown_editor":
        return plate("<code># Hello world<br><br>**Edit** your draft.</code>");
      case "markdown_reader":
      case "markdown":
        return plate(
          "<strong>Getting started</strong><br><br>1.　Create a project<br>2.　Install a block",
        );
      case "metric_strip":
        return list(
          ["Visitors", "14,290"],
          ["Conversion", chip("+4.6%")],
          ["Sales", "$42,900"],
        );
      case "pdf_viewer":
      case "print_report":
      case "slide_deck":
        return list(
          ["Quarterly report", id === "pdf_viewer" ? "PDF" : "Q4"],
          ["Revenue", "$20,440"],
          ["Expenses", "$8,200"],
          ["‹　　 1 / 5　　 ›"],
        );
      case "agent_run":
      case "steps":
      case "chain_of_thought":
      case "reasoning":
      case "decision_log":
        return list(
          ["✓　Read project"],
          ["✓　Compare options"],
          ["○　Review results", id === "agent_run" ? "Pause" : ""],
        );
      case "sources":
        return list(
          ["Sources", "2"],
          ["1. Topcoat docs", arrow],
          ["2. Rust reference", arrow],
        );
      case "system_message":
        return plate("Conversation started");
      case "suggestion":
        return plate("Summarize this chat　 ↗");
      case "text_shimmer":
      case "thinking_bar":
        return plate("Thinking　 • • •");
      case "message":
        return plate("How can I help?");
      case "tool_call":
        return list(["Search files", chip("Done")], ["12 results", down]);
      case "token_usage":
        return list(
          ["Input", "512"],
          ["Output", "824"],
          ["Total", "1,336 tokens"],
        );
      case "artifact_viewer":
      case "artifact":
        return list(["Project brief", "v2"], ["Draft.md", arrow]);
      default:
        return plate(human(id));
    }
  }

  function card(row) {
    const { id, title, demo, code, command, builtin, image, lib } = row;
    const el = document.createElement("article");
    const label = title + (builtin ? " (Topcoat UI)" : "");
    const note = builtin ? "Topcoat UI" : image ? "Template" : "";
    el.innerHTML = `<button class="sample" aria-label="Preview ${label}">
        <span aria-hidden="true">${row.lib === "foundations" ? '<iframe loading="lazy" tabindex="-1" inert title="' + label + '" src="/modules/foundations/' + id + '.html"></iframe>' : thumbnail(row)}</span>
      </button>
      <div class="catalog-caption">
        <a href="${route(row)}" title="Open ${label} demo">${title}</a>
        ${note ? `<small>${note}</small>` : ""}
        <a href="${route(row)}/source" title="View source" aria-label="View ${label} source">${source}</a>
        ${
          image
            ? `<a download href="/${id}.zip" aria-label="Download ${title} ZIP" title="Download ZIP">${glyph('<path d="M12 3v13m-6-6 6 6 6-6M4 18v3h16v-3"/>')}</a>`
            : `<button class="install" aria-label="Copy install command for ${label}" title="${command}">${copy}</button>`
        }
      </div>`;
    el.querySelector(".sample").onclick = () => navigate(route(row));
    el.querySelector(".catalog-caption").append(star(row));
    if (command) {
      const button = el.querySelector(".install");
      button.onclick = async () => {
        try {
          await navigator.clipboard.writeText(command);
          button.innerHTML = check;
          announce("Copied " + command);
          setTimeout(() => (button.innerHTML = copy), 1800);
        } catch {
          window.prompt("Copy the install command", command);
        }
      };
    }
    return el;
  }

  const status = document.createElement("div");
  status.role = "status";
  status.className = "catalog-status";
  root.append(status);
  let timeout;
  function announce(text) {
    clearTimeout(timeout);
    status.textContent = text;
    timeout = setTimeout(() => (status.textContent = ""), 3000);
  }
  const batchSize = 12;
  let category = "all",
    limit = batchSize;
  // Batches load ahead of the viewport. Reveal each new card only on entry.
  const revealCards = window.IntersectionObserver && new IntersectionObserver(entries => {
    for (const { target, isIntersecting } of entries) {
      if (!isIntersecting) continue;
      target.classList.remove("pending-card");
      revealCards.unobserve(target);
    }
  });
  const moreCards = window.IntersectionObserver && new IntersectionObserver(
    (entries) => {
      if (!entries.some(e => e.isIntersecting && e.target === cards.lastElementChild)) return;
      limit += batchSize;
      render(true);
      remember();
    },
    { rootMargin: "0px 0px 480px" },
  );
  const normalize = (text) => text.toLowerCase().replace(/[_-]/g, " ").trim();
  function render(append = false, restore = batchSize) {
    const q = normalize(find.value);
    const terms = q.split(/\s+/);
    const matches = (row) => {
      const haystack = normalize(
        [
          row.title,
          row.id,
          row.lib,
          row.group,
          row.builtin ? "topcoat ui built-in" : "topcoat blocks",
          filters.find((btn) => btn.dataset.category === row.group)
            ?.textContent,
          row.command,
        ].join(" "),
      );
      return terms.every((term) => haystack.includes(term));
    };
    const blocks = entries.filter(
      (row) =>
        (category === "all" ||
          row.group === category ||
          (category === "favorites" && favorites.has(route(row)))) &&
        matches(row),
    );
    const apps =
      category === "favorites"
        ? templates.filter((row) => favorites.has(route(row)) && matches(row))
        : category === "templates" || (category === "all" && q)
          ? templates.filter(matches)
          : [];
    // Match the sidebar on All components, including when Categories is collapsed.
    // Search results keep exact matches first.
    const grouped = category === "all" && !q;
    const rows = grouped ? catalogSections : [...blocks, ...apps];
    if (q)
      rows.sort(
        (a, b) =>
          Number(normalize(b.title) === q) - Number(normalize(a.title) === q),
      );
    const heading = root.querySelector(".catalog-info h2");
    heading.textContent = q
      ? `${rows.length} result${rows.length === 1 ? "" : "s"}`
      : category === "templates"
        ? `${apps.length} templates`
        : category === "favorites"
          ? `${rows.length} favorite${rows.length === 1 ? "" : "s"}`
          : `${blocks.length} component${blocks.length === 1 ? "" : "s"}`;
    more.href = category === "templates" ? "/docs/templates" : "/docs/install";
    more.innerHTML =
      (category === "templates" ? "Run a template" : "Build install command") +
      arrow;
    root.querySelector("#no-match p").textContent =
      category === "favorites" && !q
        ? "Star a component or template to save it here."
        : "No matches in this category.";
    moreCards?.disconnect();
    if (!append) {
      revealCards?.disconnect();
      limit = moreCards ? restore : rows.length;
      cards.replaceChildren();
    }
    const start = cards.querySelectorAll(":scope > article").length;
    let previous = rows[start - 1]?.group;
    for (const row of rows.slice(start, limit)) {
      if (grouped && previous !== row.group) {
        const section = document.createElement("h3");
        section.className = "catalog-section";
        section.textContent = groupsByName.get(row.group);
        cards.append(section);
        previous = row.group;
      }
      const item = card(row);
      if (append) {
        item.classList.add("pending-card");
        revealCards.observe(item);
      }
      cards.append(item);
    }
    if (rows.length > limit) moreCards.observe(cards.lastElementChild);
    root.querySelector("#no-match").hidden = rows.length > 0;
  }
  if (!/Mac|iPhone|iPad/.test(navigator.platform))
    root.querySelector("kbd").textContent = "Ctrl K";
  const setup = root.querySelectorAll("#start details");
  for (const panel of setup)
    panel.ontoggle = () => {
      if (panel.open)
        for (const other of setup) if (panel !== other) other.open = false;
    };
  document.addEventListener("click", (e) => {
    if (!e.target.closest("#start"))
      setup.forEach((panel) => (panel.open = false));
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") setup.forEach((panel) => (panel.open = false));
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      find.focus();
      find.select();
    }
  });

  const title = root.querySelector("h1");
  const backToTop = root.querySelector("#back-to-top");
  const updateBackToTop = () => {
    backToTop.inert = window.scrollY < 400;
  };
  window.addEventListener("scroll", updateBackToTop, { passive: true });
  updateBackToTop();
  backToTop.onclick = () => {
    title.focus({ preventScroll: true });
    window.scrollTo({
      top: 0,
      behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "instant" : "smooth",
    });
  };
  const reader = root.querySelector("#reader");
  const results = root.querySelector(".results");
  const sidebar = root.querySelector("aside");
  const fav = root.querySelector("#favorites");
  const browse = document.createElement("button");
  browse.id = "browse";
  browse.textContent = "Categories";
  browse.setAttribute("aria-expanded", "false");
  browse.onclick = () =>
    browse.setAttribute("aria-expanded", sidebar.classList.toggle("expanded"));
  fav.after(browse);
  const all = [...entries, ...templates];
  const groupsByName = new Map(
    filters.map((btn) => [btn.dataset.category, btn.textContent.trim()]),
  );
  groupsByName.set("favorites", "Favorites");
  const sectionRows = key => all.filter(row => row.group === key)
    .sort((a, b) => a.title.localeCompare(b.title));
  const catalogSections = Object.keys(groups).flatMap(sectionRows);
  const route = (row) =>
    row.image ? `/templates/${row.id}` : `/components/${row.lib}/${row.id}`;
  const modulePath = (row) => `/modules/${row.lib}/${row.id}`;
  const storage = {
    get(key) {
      try {
        return JSON.parse(localStorage.getItem("tb-" + key));
      } catch {
        return null;
      }
    },
    set(key, value) {
      try {
        localStorage.setItem("tb-" + key, JSON.stringify(value));
      } catch {
        announce("Preferences are available for this session only.");
      }
    },
  };
  const favorites = new Set(
    (storage.get("favorites") || []).map(path => path.replace(/^#/, "/")),
  );
  function star(row) {
    const btn = document.createElement("button");
    btn.className = "save-item";
    btn.innerHTML = glyph(
      '<path d="m12 2 3 6.5 7 1-5 5 1.2 7-6.2-3.4-6.2 3.4 1.2-7-5-5 7-1Z"/>',
    );
    const key = route(row);
    const sync = () => {
      btn.setAttribute("aria-pressed", favorites.has(key));
      btn.title = favorites.has(key)
        ? "Remove from favorites"
        : "Add to favorites";
      btn.setAttribute("aria-label", btn.title + ": " + row.title);
    };
    sync();
    btn.onclick = () => {
      if (favorites.has(key)) favorites.delete(key);
      else favorites.add(key);
      storage.set("favorites", [...favorites]);
      sync();
      if (category === "favorites" && !results.hidden) render(false, limit);
    };
    return btn;
  }
  function applyTheme(dark) {
    document.documentElement.classList.toggle("dark", dark);
    document.getElementById("theme").setAttribute("aria-pressed", dark);
    for (const frame of reader.querySelectorAll("iframe")) syncFrame(frame);
  }
  applyTheme(storage.get("dark") === true);
  document.getElementById("theme").addEventListener("click", () => {
    const dark = !document.documentElement.classList.contains("dark");
    storage.set("dark", dark);
    applyTheme(dark);
  });
  const galleryLink = (key) =>
    key === "templates"
      ? "/templates"
      : key === "all"
        ? "/components"
        : "/category/" + key;

  function openGallery(key) {
    find.value = "";
    sidebar.classList.remove("expanded");
    browse.setAttribute("aria-expanded", "false");
    const path = galleryLink(key);
    if (expanded === key && location.pathname === path && key !== "all") {
      const list = sidebar.querySelector(".subitems");
      if (list) {
        list.hidden = !list.hidden;
        filters
          .find((btn) => btn.dataset.category === key)
          .setAttribute("aria-expanded", String(!list.hidden));
        return;
      }
    }
    if (location.pathname === path) {
      history.replaceState(null, "");
      showPage();
    } else navigate(path);
  }
  for (const btn of filters)
    btn.onclick = () => openGallery(btn.dataset.category);
  fav.onclick = () => openGallery("favorites");
  root.querySelector("#no-match button").onclick = () => {
    openGallery("all");
    find.focus();
  };
  function remember() {
    history.replaceState({ ...history.state, limit, search: find.value }, "");
  }
  find.oninput = () => {
    if (results.hidden || category !== "all") {
      history.pushState({ search: find.value }, "", "/components");
      showPage();
    } else {
      render();
      remember();
      window.scrollTo(0, 0);
    }
  };
  let expanded;
  function outline(selected, active) {
    fav.setAttribute("aria-pressed", selected === "favorites");
    const old = sidebar.scrollTop;
    if (expanded !== selected) sidebar.querySelector(".subitems")?.remove();
    for (const btn of filters) {
      const key = btn.dataset.category;
      btn.setAttribute("aria-pressed", key === selected);
      if (key === "all") continue;
      btn.setAttribute("aria-expanded", key === selected);
      if (key !== selected || expanded === selected) continue;
      const list = document.createElement("div");
      list.className = "subitems";
      for (const row of sectionRows(key)) {
        const link = document.createElement("a");
        link.href = route(row);
        link.textContent = row.title;
        list.append(link);
      }
      btn.after(list);
    }
    const children = sidebar.querySelector(".subitems");
    if (children) children.hidden = false;
    expanded = selected;
    sidebar.scrollTop = old;
    for (const link of sidebar.querySelectorAll(".subitems a")) {
      if (active && link.pathname === route(active)) {
        link.setAttribute("aria-current", "page");
        if (innerWidth > 840) {
          const box = link.getBoundingClientRect(),
            rail = sidebar.getBoundingClientRect();
          if (box.top < rail.top + 65 || box.bottom > rail.bottom)
            sidebar.scrollTop += box.top - rail.top - 110;
        }
      } else link.removeAttribute("aria-current");
    }
  }
  const docLinks = {
    start: "Getting started",
    install: "Installation",
    skill: "Agent skill",
    themes: "Theming",
    templates: "Run a template",
  };
  const docMenu = document.createElement("div");
  docMenu.className = "doc-menu";
  docMenu.innerHTML = Object.entries(docLinks)
    .map(([key, text]) => `<a href="/docs/${key}">${text}</a>`)
    .join("");
  sidebar.append(docMenu);
  const copyable = TopcoatCode.create;
  function syncFrame(frame) {
    const doc = frame.contentDocument;
    if (!doc || !doc.body) return;
    const dark = document.documentElement.classList.contains("dark");
    if (frame.dataset.native || frame.dataset.shell === "studio") {
      const family = getComputedStyle(document.body).fontFamily;
      doc.documentElement.style.setProperty("--font-sans", family);
      doc.body.style.fontFamily = family;
      doc.documentElement.classList.toggle("dark", dark);
    }
    if (frame.dataset.shell) {
      if (doc.getElementById("features"))
        doc.documentElement.classList.toggle("dark", dark);
      doc.documentElement.classList.toggle("explorer-dark", dark);
      if (!doc.querySelector("#frame-style")) {
        const css = doc.createElement("style");
        css.id = "frame-style";
        css.textContent = `body>header,body>nav,main>aside,#head,#description,body>a:first-child,body>h1,#rust{display:none!important}
          body,main,main>article{padding:0!important;margin:0!important;max-width:none!important;width:100%!important}
          main{display:block!important}body{padding:14px!important;box-sizing:border-box}
          .explorer-dark body{background:#171719;color:#eee;--line:#444;color-scheme:dark}
          .explorer-dark :is(h1,h2,h3,p,summary,label,a){color:inherit}
          .explorer-dark :is(button,select,input,#palette,#palette .tb-action-dropdown > div){background:#252528;color:#fafafa}
          .explorer-dark #tabs button[aria-pressed=true],.explorer-dark #run{background:#b93706;color:#fff}
          .explorer-dark #studio :is(p,output){color:#ccc}
          main:has(#features)>:is(h1,p){display:none}
          main:has(#features) .builder{margin-top:0}
          body.themes{padding:0!important;background:transparent;display:flow-root}
          body.themes #palette{padding:0;border:0;background:transparent;margin-top:0}
          body.themes #preview{border:0;border-radius:0;background:transparent}
          @media(min-width:760px){#studio #panes{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr)}body.themes #studio #panes{grid-template-columns:1fr}}`;
        doc.head.append(css);
        if (frame.dataset.shell === "studio") {
          const observer = new doc.defaultView.ResizeObserver(([entry]) => {
            frame.style.height = Math.ceil(entry.contentRect.height) + "px";
          });
          observer.observe(doc.body);
        }
      }
    }
  }
  function embed(panel, url, label, kind = "demo") {
    const frame = document.createElement("iframe");
    frame.className = "reader-frame view-" + kind;
    frame.title = label;
    if (kind === "studio" || kind === "guide") frame.dataset.shell = kind;
    frame.onload = () => syncFrame(frame);
    frame.src = url;
    panel.append(frame);
    return frame;
  }
  const cargo = "cargo install topcoat-blocks-cli --locked";
  function docs(topic) {
    if (!Object.hasOwn(docLinks, topic)) topic = "start";
    title.textContent = docLinks[topic];
    for (const a of docMenu.children)
      a.setAttribute(
        "aria-current",
        a.pathname === "/docs/" + topic ? "page" : "false",
      );
    const panel = document.createElement("div");
    panel.className = "prose";
    reader.append(panel);
    if (topic === "install") {
      panel.innerHTML =
        "<p>Install the CLI once, then choose the blocks to add to your project.</p>";
      panel.append(copyable(cargo));
      panel.insertAdjacentHTML("beforeend", '<p>Starting in 0.1.10, <code>topcoat-blocks upgrade</code> updates the CLI and the <a href="/docs/skill">shared agent skill</a>.</p>');
      embed(panel, "/topcoat-blocks", "Install builder", "guide");
    } else if (topic === "themes") {
      panel.innerHTML =
        "<p>Choose colors and a corner radius, then export the theme for your project.</p>";
      embed(panel, "/themes?library=select", "Theme editor", "studio");
    } else if (topic === "skill") {
      panel.innerHTML =
        "<p>Install the shared Topcoat Blocks skill for Codex, Claude Code and Antigravity CLI. Use Install agent skill above to select just one client.</p>";
      panel.append(
        copyable(
          "curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- --global",
        ),
      );
      panel.insertAdjacentHTML("beforeend",
        "<h2>Automatic updates</h2><p>With CLI 0.1.10 or later, upgrade the CLI and refresh your shared skill together.</p>");
      panel.append(copyable("topcoat-blocks upgrade", "sh"));
      panel.insertAdjacentHTML("beforeend",
        "<p>After a direct Cargo upgrade, the next CLI command checks the shared skill offline. The CLI leaves project skills and edited files untouched.</p>");
      panel.insertAdjacentHTML(
        "beforeend",
        '<a href="/install.sh">Inspect installer</a> · <a href="/skills/topcoat-blocks.zip">Download ZIP</a>',
      );
    } else if (topic === "templates") {
      panel.innerHTML =
        '<p>Open a <a href="/templates">template</a> to try the app and download its ZIP. Extract the project, then run these commands in its root directory.</p>';
      panel.append(
        copyable(
          "cd site\ntopcoat asset bundle\nHOST=127.0.0.1 PORT=4000 cargo run --locked",
        ),
      );
    } else {
      panel.innerHTML =
        '<p>Browse the <a href="/components">component gallery</a> to preview a block, see its Rust API and copy its install command.</p><h2>Start a Topcoat app</h2>';
      panel.append(
        copyable(
          "topcoat new demo --minimal --ui --interaction topcoat --tailwind --icons iconify\ncd demo",
        ),
      );
      panel.insertAdjacentHTML(
        "beforeend",
        "<h2>Add a block</h2><p>Install the CLI once. Run the add command in your app directory to get editable Rust files in <code>src/components</code>.</p>",
      );
      panel.append(
        copyable(cargo + "\ntopcoat-blocks add select\ntopcoat dev"),
      );
      panel.insertAdjacentHTML(
        "beforeend",
        '<p>See <a href="/components/select/select/usage">Select usage</a> for the component example. Use <code>topcoat-blocks add input input_group</code> for the password toggle or <code>topcoat-blocks add dialog</code> for backdrop dismissal. Unmodified Topcoat UI controls use <code>topcoat ui add</code>.</p><h2>Next steps</h2><p><a href="/docs/skill">Set up an agent skill</a> · <a href="/docs/themes">Customize a theme</a> · <a href="/docs/templates">Run a template</a></p>',
      );
    }
  }

  async function read(path) {
    // A local rebuild can briefly disconnect an already-open catalog.
    // Retry network failures only. Missing files and invalid JSON fail immediately.
    const delays = [250, 750, 1500, 3000, 5000, 5000];
    let response;
    for (let attempt = 0; ; attempt++) {
      try {
        response = await fetch(path);
        break;
      } catch (error) {
        if (!(error instanceof TypeError) || attempt >= delays.length) throw error;
        await new Promise(resolve => setTimeout(resolve, delays[attempt]));
      }
    }
    if (!response.ok) throw new Error(`Could not load ${path}`);
    return response.json();
  }
  // Summarize only known fields. Event payloads can contain form values,
  // document contents, or entire exported images.
  const previewEvents = {
    agent: { agentchange: d => d.state },
    breadcrumbs: { trailchange: i => "Level " + (i + 1) },
    canvas: { canvasexport: () => "Drawing exported" },
    checkout: { checkoutpreview: () => "Order previewed" },
    color: { colorchange: d => d.hex },
    command: { commandselect: d => d.label },
    comments: { commentchange: op => op.kind },
    databuilder: { datasetready: rows => rows.length + " rows" },
    datepicker: { datechange: d => d.valid ? [d.start, d.end].filter(Boolean).join(" – ") || "Cleared" : "Invalid date" },
    drawer: { drawerchange: result => result },
    files: { fileopen: () => "Opened", filemove: () => "Moved", filereset: () => "Reset" },
    filters: { filterschange: d => d.count + " matches" },
    forms: { formvalidated: () => "Validated" },
    heatmap: { heatselect: d => "Value " + d.value },
    image: { imageexport: () => "Image exported" },
    inbox: { inboxchange: d => d.archived ? "Archived" : d.unread ? "Unread" : "Read" },
    kanban: { boardchange: () => "Board updated" },
    map: { mapselect: d => d.label },
    mentions: { mention: () => "Mention added" },
    modal: { modalchange: result => result },
    notify: { noticechange: d => d.action },
    onboarding: { onboardingchange: d => d.done + " completed" },
    pdf: { pdfopenend: d => d.pages + " pages", pdfsaved: () => "Saved" },
    pricing: { planchange: d => "Plan " + (d.i + 1) + (d.annual ? " · Annual" : " · Monthly") },
    query: { queryresult: rows => rows.length + " rows" },
    reactions: { reactionchange: d => d.active ? "Added" : "Removed" },
    select: {
      selectionchange: items => items.join(", ") || "Cleared",
      dropdownaction: action => action,
    },
    settings: { settingssave: () => "Saved" },
    sidebar: { sectionchange: i => "Section " + (i + 1) },
    signature: { signatureexport: () => "Signature exported" },
    slides: { slidechange: i => "Slide " + (i + 1) },
    tabs: { tabchange: i => "Tab " + (i + 1) },
    tour: { tourchange: d => d.state === "step" ? "Step " + (d.index + 1) : d.state },
    upload: { uploadchange: d => d.files.length ? d.files.map(f => f.state).join(", ") : "Cleared" },
    tree: {
      treeselect: d => d.ids.length + " selected",
      treeopen: () => "Opened",
      treechange: () => "Tree updated",
    },
  };

  function watchControl(doc, id, log) {
    const sample = doc.querySelector(".fb-preview");
    if (!sample) return;
    const listen = (type, selector, describe) => {
      sample.addEventListener(type, event => {
        const target = event.target.closest(selector);
        if (target) log(type, describe(target, event));
      }, true);
    };
    switch (id) {
      case "alert":
        sample.addEventListener("click", e => {
          const trigger = e.target.closest('[aria-controls="save-alert"]');
          if (trigger) log("alert", trigger.ariaExpanded === "true" ? "Shown" : "Hidden");
        });
        break;
      case "toast": {
        const toast = sample.querySelector("[role=status] > div");
        new MutationObserver(() => log("toast", toast.hidden ? "Dismissed" : "Shown"))
          .observe(toast, { attributes: true, attributeFilter: ["hidden"] });
        break;
      }
      case "dialog": case "alert_dialog": case "sheet":
        listen("toggle", "dialog", (_, e) => e.newState === "open" ? "Opened" : "Dismissed");
        break;
      case "popover": case "floating": case "dropdown_menu":
        listen("toggle", "[popover]", (_, e) => e.newState === "open" ? "Opened" : "Closed");
        if (id === "dropdown_menu") listen("click", "[popover] button", b => b.textContent);
        break;
      case "accordion": case "collapsible":
        listen("toggle", "details", el => el.open ? "Expanded" : "Collapsed");
        break;
      case "menubar": case "context_menu":
        listen("menuaction", "[role=menubar], .tf-context_menu", (_, e) => e.detail.action);
        break;
      case "toggle_group":
        listen("change", "input", el =>
          [...el.closest(".tf-toggle_group").querySelectorAll("input:checked")]
            .map(item => item.getAttribute("aria-label") || item.value).join(", ") || "None");
        break;
      case "button": case "button_group": case "tabs": case "pagination":
        listen("click", "button, a", el => el.getAttribute("aria-label") || el.textContent.trim());
        if (id === "button_group")
          listen("change", "select, input[type=checkbox]", el => el.type === "checkbox" ? (el.checked ? "On" : "Off") : el.value);
        break;
      case "carousel": {
        const position = sample.querySelector("[data-controls] span");
        new MutationObserver(() => log("carousel", position.textContent))
          .observe(position, { childList: true });
        break;
      }
      case "checkbox": case "checkbox_group": case "switch": case "field":
        listen("change", "input[type=checkbox], input[type=radio]", el => {
          const group = el.closest(".tf-checkbox_group");
          if (group) return [...group.querySelectorAll("input:checked:enabled:not([data-select-all])")]
            .map(item => item.value).join(", ") || "None";
          if (el.type === "radio") return el.value;
          const state = el.checked ? "On" : "Off";
          return el.name ? el.name + " · " + state : state;
        });
        break;
      case "label": case "toggle":
        listen("change", "input", el => el.checked ? "On" : "Off");
        break;
      case "radio_group": case "select": case "slider":
        listen("change", "input, select", el => el.value);
        break;
      default: return;
    }
    return true;
  }

  function previewLog(frame, row) {
    const doc = frame.contentDocument;
    if (!doc) return;
    const box = document.createElement("section");
    box.className = "preview-events";
    box.innerHTML = '<strong>Event log</strong><ol aria-live="polite" aria-relevant="additions"></ol><p>Waiting for an action…</p>';
    const list = box.querySelector("ol");
    let count = 0;
    function log(type, result) {
      const entry = document.createElement("li");
      entry.textContent = `#${++count}  ${type} → ${result}`;
      list.prepend(entry);
      if (list.children.length > 3) list.lastElementChild.remove();
    }
    if (row.lib === "foundations") {
      if (!watchControl(doc, row.id, log)) return;
    } else if (row.lib === "auth" || (row.lib === "prompt" &&
        ["feedback_bar", "tool_approval", "copy_button", "suggestion"].includes(row.id))) {
      // A click in a mock preview doesn't imply a successful operation.
      doc.addEventListener("click", e => {
        const button = e.target.closest("button");
        if (!button) return;
        const label = button.getAttribute("aria-label") || button.textContent.trim();
        if (label) log("click", label);
      }, true);
    } else {
      const events = previewEvents[row.lib];
      if (!events) return;
      for (const [type, describe] of Object.entries(events)) {
        doc.addEventListener(type, e => {
          if (e instanceof doc.defaultView.CustomEvent) log(type, describe(e.detail));
        }, true);
      }
      if (row.lib === "select") doc.addEventListener("change", e => {
        if (e.target.matches("select")) log("change", e.target.selectedOptions[0].textContent);
      });
    }
    const picker = frame.parentElement.querySelector('select[aria-label="Example"]');
    picker?.addEventListener("change", () => {
      count = 0;
      list.replaceChildren();
    });
    frame.after(box);
  }

  function preview(row, ref, panel) {
    const foundation = row.lib === "foundations";
    const native = ref.examples?.length;
    const url = foundation
      ? modulePath(row) + ".html"
      : row.image
        ? row.demo
        : native
          ? `/${row.lib}/docs/${row.id.replace(/^prompt_file_upload$/, "file_upload")}`
          : `${row.demo}?embed=1`;
    const frame = embed(
      panel,
      url,
      row.title + " preview",
      foundation ? "control" : row.image ? "app" : "demo",
    );
    if (row.lib === "select") {
      frame.onload = () => {
        const doc = frame.contentDocument;
        if (!doc) return;
        const sheet = doc.createElement("style");
        sheet.textContent =
          "body.embed{padding:20px;background:transparent}main>h1{display:none}main{display:grid;gap:12px}";
        doc.head.append(sheet);
      };
    }
    if (native) {
      frame.dataset.native = row.lib;
      const picker = document.createElement("select");
      picker.setAttribute("aria-label", "Example");
      for (const [key, label] of ref.examples)
        picker.add(new Option(label, key));
      if (picker.length > 1) panel.prepend(picker);
      function focusExample() {
        const doc = frame.contentDocument;
        if (!doc) return;
        syncFrame(frame);
        const section = doc.getElementById(picker.value);
        if (!section) return;
        if (foundation) {
          for (const example of doc.querySelectorAll("[data-example]"))
            example.hidden = example !== section;
          return;
        }
        // Leave runtime bindings intact. Limit the native docs view to this example.
        doc.querySelector("#current-example")?.remove();
        const style = doc.createElement("style");
        style.id = "current-example";
        style.textContent = `body :is(main,main *):has(#${picker.value}){width:100%!important;max-width:none!important;margin:0!important;padding:0!important}
          :is(body,body *):has(#${picker.value}) > :not(:has(#${picker.value})):not(#${picker.value}){display:none!important}
          #${picker.value}{padding:1rem!important;margin:0!important}
          #${picker.value}>:is(h3,a),#${picker.value} [role="tablist"]:first-of-type{display:none!important}`;
        doc.head.append(style);
        frame.contentWindow.scrollTo(0, 0);
        frame.style.height =
          Math.min(780, Math.max(320, section.offsetHeight + 4)) + "px";
      }
      picker.onchange = focusExample;
      frame.onload = focusExample;
    }
    frame.addEventListener("load", () => {
      panel.querySelector(".preview-events")?.remove();
      previewLog(frame, row);
    });
    if (row.command) {
      const label = document.createElement("h2");
      label.textContent = "Installation";
      panel.append(label, copyable(row.command));
    }
  }
  const supportsBackdrop = row =>
    row.customized && ["dialog", "alert_dialog", "sheet"].includes(row.id);

  function usage(row, ref, panel) {
    const heading = document.createElement("h2");
    heading.textContent = row.title + " in Rust";
    panel.append(heading);
    const actionExamples = row.lib === "foundations" && ["button", "button_group", "toggle", "toggle_group", "checkbox", "checkbox_group", "radio_group", "switch", "field"].includes(row.id);
    if (actionExamples) {
      const [guide, imports] = {
        button: [
          'Choose a variant and size, then pass text or an icon as children. Give icon-only buttons an <code>aria-label</code>. Use <code>type="button"</code> for actions inside forms and <code>type="submit"</code> to submit. Use an anchor with <code>button_variants</code> for navigation.',
          "button::*, spinner::spinner",
        ],
        button_group: [
          'Give related actions a shared label. Set the size on each button. Place menu and popover triggers inside the group and their panels outside it. Nest groups to separate sets of actions. For persistent selections, use Toggle Group.',
          "button::*, button_group::*, checkbox::checkbox, dropdown_menu::*, floating::FloatingAlign, foundation_popover::*, foundation_select::select, input::input, input_group::*",
        ],
        checkbox: [
          'Pass <code>checked</code>, <code>required</code> or <code>disabled</code> through attrs. Give the input a label. Use <code>indeterminate: true</code> for a partial selection. Checkbox Group maintains the parent state automatically for lists and tables.',
          "checkbox::checkbox, checkbox_group::checkbox_group, field::*",
        ],
        checkbox_group: [
          'Give each checkbox a distinct value. Pass a shared name to the group and read selections with <code>new FormData(form).getAll(name)</code>. Add an unnamed checkbox with <code>data-select-all</code> for a parent that reflects all enabled children.',
          "checkbox::checkbox, checkbox_group::checkbox_group, field::*",
        ],
        radio_group: [
          'Use one name per group. Pass <code>value</code> and label content directly to each item. For a choice card or an external label, pass the native value inside <code>attrs</code> instead. Group defaults and form reset use the shared script.',
          "radio_group::*, field::*",
        ],
        switch: [
          'Use a switch for a setting that takes effect immediately. Pass <code>checked</code> for an initial on state and listen for <code>change</code> to read <code>event.target.checked</code>. The thumb follows the text direction.',
          "switch::{switch, SwitchSize}, field::*",
        ],
        field: [
          'Wrap one control and its text in <code>field_choice</code> for a clickable card. Use spans inside the label and link supporting text with <code>aria-describedby</code>.',
          "field::*, input::input, checkbox::checkbox, radio_group::*, switch::switch, textarea::textarea, foundation_select::select, slider::slider, input_group::*",
        ],
        toggle: [
          'Use a toggle for an action that stays on until you switch it off. Add <code>checked</code> to start selected and listen for the native <code>change</code> event. Give an icon-only toggle an <code>aria-label</code>. The bookmark example uses <code>peer-checked:fill-current</code> to fill the icon when selected.',
          "toggle::{toggle, ToggleSize, ToggleVariant}",
        ],
        toggle_group: [
          'Installing Toggle Group includes Toggle. Use the group module explicitly because the layout helper in <code>toggle</code> is deprecated. Give each checkbox toggle the same name and a distinct value. Mark initial selections with <code>checked</code>. Read <code>FormData.getAll(name)</code> on submit or listen for <code>change</code> as in the font weight example.</p><p>Tab into the group, use the arrow keys to move focus, and press Space to change a selection. Home and End move to the first and last enabled items.',
          "toggle::{toggle, ToggleSize, ToggleVariant}, toggle_group::{toggle_group, ToggleGroupMode, ToggleGroupOrientation}",
        ],
      }[row.id];
      panel.insertAdjacentHTML("beforeend", "<p>" + guide + "</p><p>Keep the imports your example uses. Place the example inside <code>view!</code>.</p>");
      panel.append(copyable(`use crate::components::{${imports}};\nuse topcoat::{icon::{icon, iconify::iconify_icon}, view::{attributes, view}};`, "rust"));
    }
    if (row.lib === "foundations" && row.id === "field")
      panel.insertAdjacentHTML("beforeend",
        "<p>Choose one example below. Match each label’s <code>for</code> to the control’s <code>id</code> and link supporting text with <code>aria-describedby</code>. Responsive fields switch to a row when their <code>field_group</code> has enough space.</p>");
    if (row.lib === "foundations" && row.id === "input_group") {
      panel.insertAdjacentHTML("beforeend",
        "<p>Place the input or textarea first so keyboard users reach it before any actions. Use <code>InlineStart</code> and <code>InlineEnd</code> for the sides, or <code>BlockStart</code> and <code>BlockEnd</code> for rows above and below. Set <code>disabled</code> on the group to disable every control.</p><p>For password visibility, start with <code>type=&quot;password&quot;</code> and place <code>input_group_password_toggle()</code> in an end addon. Add <code>input_group_copy_button()</code> alongside it to copy the current value, even while masked. Clipboard access requires HTTPS or localhost.</p>");
      panel.append(copyable("use crate::components::{input::input, input_group::*};\nuse topcoat::view::{attributes, view};", "rust"));
    }
    if (row.lib === "foundations" && row.id === "input_otp") {
      panel.insertAdjacentHTML("beforeend",
        "<p>Choose one example below. Each uses a single field, so pasting <code>123-456</code> into a grouped numeric input submits <code>123456</code>. Separators are visual only.</p>");
      panel.append(copyable("use crate::components::input_otp::{input_otp, OtpPattern};\nuse topcoat::view::{attributes, view};", "rust"));
    }
    if (row.lib === "foundations" && row.id === "slider")
      panel.insertAdjacentHTML("beforeend",
        "<p>Default slider has no scale. Step slider moves in increments of 20, with a label at each step. Labeled slider moves by 1 and shows a label every 25 units.</p>");
    if (ref.usageCss) {
      panel.insertAdjacentHTML(
        "beforeend",
        '<p>Pass a class through <code>attrs</code> on the outer avatar. The custom example overrides the medium preset for both the photo and the initials.</p>',
      );
      panel.append(copyable('avatar(\n    attrs: attributes! { class="profile-avatar" },\n    avatar_fallback("JR")\n)', "rust"));
      panel.insertAdjacentHTML(
        "beforeend",
        "<h2>Custom size in CSS</h2><p>Load this rule after the component styles. Keep width and height equal for a circle. Font size controls the initials.</p>",
      );
      panel.append(copyable(ref.usageCss, "css"));
      panel.insertAdjacentHTML("beforeend", "<h2>All four sizes</h2>");
    }
    if (row.lib === "prompt" && row.id === "copy_button") {
      panel.insertAdjacentHTML("beforeend",
        "<p>Pass the value to <code>text</code> and name the action with <code>label</code>. After a successful copy, the icon shows a checkmark for two seconds. Clipboard access requires HTTPS or localhost.</p>");
      panel.append(copyable('copy_button(text: "https://example.com/invite", label: "Copy invite link")', "rust"));
      panel.insertAdjacentHTML("beforeend",
        "<h2>Copy from an editable input</h2><p>Place <code>input_group_copy_button()</code> in an end addon to copy the current value, including edits. Load the Foundations stylesheet for the group.</p>");
      panel.append(copyable("topcoat-blocks add input input_group"));
      panel.append(copyable(`input_group(
    label: "Share link",
    input(attrs: attributes! { aria-label="Link" value="https://example.com/share" })
    input_group_addon(
        align: InputGroupAlign::InlineEnd,
        input_group_copy_button()
    )
)`, "rust"));
      panel.insertAdjacentHTML("beforeend",
        "<h2>Copy a read-only link</h2><p>The preview uses a separate Copy Button and Input with the same link. When the app generates a new link, render both again with the updated value.</p>");
      panel.append(copyable("topcoat-blocks add input copy_button"));
      panel.append(copyable(ref.usage, "rust"));
      return;
    }
    if (actionExamples) {
      for (const example of ref.usage.split(/^\/\/ /m).filter(Boolean)) {
        const title = document.createElement("h3");
        const [name, ...code] = example.split("\n");
        title.textContent = name;
        panel.append(title, copyable(code.join("\n").trim(), "rust"));
      }
      if (["button", "button_group"].includes(row.id) && ref.assets?.javascript) {
        panel.insertAdjacentHTML("beforeend", "<h2>Example interactions</h2><p>" +
          (row.id === "button" ? "The loading example disables the button while saving. Replace the timer with your save operation." :
          "The clipboard example uses local sample text. Export downloads a sample project. Connect the menu actions to your app.") + "</p>");
        panel.append(copyable(ref.assets.javascript, "js"));
      }
    } else if (ref.usage) panel.append(copyable(ref.usage, "rust"));
    if (row.lib === "foundations" && row.id === "input_group" && ref.assets?.javascript) {
      panel.insertAdjacentHTML("beforeend",
        "<h2>Example interactions</h2><p>These handlers format US phone numbers as you type and USD amounts on blur. The username check simulates a response. Try <code>admin</code> to see a taken name.</p>");
      panel.append(copyable(ref.assets.javascript, "js"));
    }
    if (row.lib === "foundations" && row.id === "field" && ref.assets?.javascript) {
      panel.insertAdjacentHTML("beforeend", "<h2>Website validation</h2>");
      panel.append(copyable(ref.assets.javascript, "js"));
    }
    if (row.lib === "foundations" && !row.builtin && !row.customized) {
      panel.insertAdjacentHTML("beforeend", "<h2>Installation</h2>");
      if (row.id === "checkbox_group") {
        panel.append(copyable(row.command, "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>Checkbox is included. For choice cards and descriptions also run <code>topcoat-blocks add field</code>.</p>");
      } else if (row.id === "button_group") {
        panel.append(copyable(row.command + " button", "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>For the mixed examples, add the controls you use.</p>");
        panel.append(copyable("topcoat-blocks add input input_group dropdown_menu foundation_select foundation_popover checkbox", "sh"));
      } else if (row.id === "input_group") {
        panel.insertAdjacentHTML("beforeend",
          "<p>The examples also use Input, Textarea, Kbd and Spinner. Install the controls you need.</p>");
        panel.append(copyable(row.command + " input\ntopcoat ui add textarea kbd spinner", "sh"));
      } else if (row.id === "carousel") {
        panel.insertAdjacentHTML("beforeend", "<p>Each direct child is one slide. This example uses Badge and Progress from Topcoat UI.</p>");
        panel.append(copyable(row.command + "\ntopcoat ui add badge progress", "sh"));
        panel.append(copyable("use crate::components::{badge::badge, carousel::carousel, progress::progress};\nuse topcoat::view::{attributes, view};", "rust"));
      } else {
        panel.append(copyable(row.command, "sh"));
      }
      panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::CSS</code> as a stylesheet and <code>crate::components::topcoat_foundations::JS</code> as a deferred script once per page.</p>");
      return;
    }
    if (row.builtin || row.customized) {
      panel.insertAdjacentHTML("beforeend", "<h2>Installation</h2>");
      if (["checkbox", "radio_group", "switch"].includes(row.id)) {
        panel.append(copyable(row.command, "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>For descriptions, errors and cards add <code>topcoat-blocks add field</code>.</p>");
        if (row.id === "checkbox")
          panel.insertAdjacentHTML("beforeend", "<p>For lists and tables add <code>topcoat-blocks add checkbox_group</code>.</p>");
        if (row.id !== "switch")
          panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::JS</code> once as a deferred script for mixed state and group behavior.</p>");
        return;
      }
      if (row.id === "field") {
        panel.insertAdjacentHTML("beforeend", "<p>Install only the controls your example uses. The password example combines Input with the visibility toggle from Input Group. For the Select example, import <code>foundation_select::select</code>. Load the Foundations stylesheet and deferred script once for grouped controls and Slider.</p>");
        panel.append(copyable(row.command + " textarea checkbox radio_group switch\ntopcoat-blocks add input foundation_select slider input_group", "sh"));
        return;
      }
      if (row.id === "button") {
        panel.append(copyable(row.command));
        panel.insertAdjacentHTML("beforeend", "<p>The loading example also uses Spinner.</p>");
        panel.append(copyable("topcoat-blocks add spinner"));
        return;
      }
      if (row.command.endsWith(" foundation_" + row.id))
        panel.append(copyable("use crate::components::foundation_" + row.id + "::*;", "rust"));
      if (row.id === "input")
        panel.insertAdjacentHTML("beforeend", "<p>Use <code>type=&quot;password&quot;</code> for a masked input. For a reveal or copy button, see <a href='/components/foundations/input_group/usage'>Input Group usage</a>.</p>");
      if (supportsBackdrop(row)) {
        panel.insertAdjacentHTML(
          "beforeend",
          "<p>Set <code>close_on_backdrop: true</code> to allow outside clicks. Open the modal with <code>showModal()</code>.</p>",
        );
        panel.append(copyable(row.command));
        panel.append(copyable(
          'const trigger = document.querySelector("[data-open]");\ntrigger.addEventListener("click", () => trigger.nextElementSibling.showModal());',
          "js",
        ));
        return;
      }
      panel.append(copyable(row.command));
      return;
    }
    if (ref.usage) {
      panel.insertAdjacentHTML("beforeend", "<h2>Installation</h2>");
      panel.append(copyable([row.command, ...(ref.exampleBlocks || [])].join(" ")));
      if (row.lib === "select") {
        const notes = {
          select: "The browser submits the selected value under the field name. Listen for the native change event.",
          dropdown: "Listen for dropdownaction on the menu or its parent. The action ID is in event.detail. Use the arrow keys to navigate and Escape to close.",
          search_select: "Pass true to Choices::new for multiple selections. Listen for selectionchange to get the selected labels. For remote results, handle selectsearch and dispatch selectoptions with the new options.",
        };
        const note = document.createElement("p");
        note.textContent = notes[row.id];
        panel.append(note);
        panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_select::CSS</code> once per page." +
          (row.id === "select" ? "" : " Load <code>crate::components::topcoat_select::JS</code> as a deferred script.") + "</p>");
      }
      return;
    }
    const text = ref.usageGuide;
    for (const [i, part] of text
      .replace(/^---[\s\S]*?---\s*/, "")
      .split("```")
      .entries()) {
      if (i % 2) {
        const [lang, ...lines] = part.split("\n");
        panel.append(copyable(lines.join("\n").trim(), lang));
        continue;
      }
      for (const paragraph of part.trim().split(/\n\n+/)) {
        if (!paragraph || paragraph.startsWith("# ")) continue;
        const el = document.createElement(
          paragraph.startsWith("##") ? "h2" : "p",
        );
        el.textContent = paragraph
          .replace(/^#+ /, "")
          .replace(/`|\*\*/g, "")
          .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1");
        panel.append(el);
      }
    }
  }
  function showSource(panel, files) {
    if (!files.css && !files.javascript) {
      panel.append(copyable(files.rust, "rust"));
      return;
    }
    const languages = document.createElement("div");
    languages.className = "source-languages";
    languages.setAttribute("role", "group");
    languages.setAttribute("aria-label", "Source language");
    const viewer = document.createElement("div");
    panel.append(languages, viewer);
    const labels = { rust: "Rust", css: "CSS", javascript: "JavaScript" };
    for (const [lang, label] of Object.entries(labels)) {
      if (!files[lang]) continue;
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = label;
      button.onclick = () => {
        for (const item of languages.children)
          item.setAttribute("aria-pressed", String(item === button));
        viewer.replaceChildren(copyable(files[lang], lang));
      };
      languages.append(button);
    }
    languages.firstElementChild.click();
  }

  // Each set of registry names links both ways. Keep distinct controls such as
  // foundation_select and select separate even when their page IDs match.
  const relatedSets = [
    "input input_group input_otp field",
    "label field",
    "label checkbox",
    "input textarea",
    "input_group copy_button",
    "input_otp auth_panel",
    "textarea mention_input",
    "checkbox radio_group switch",
    "checkbox_group checkbox radio_group field",
    "checkbox_group toggle_group",
    "switch field",
    "switch label",
    "toggle toggle_group",
    "switch toggle",
    "toggle checkbox",
    "toggle_group foundation_tabs",
    "button button_group toggle toggle_group",
    "button spinner",
    "button_group dropdown_menu",
    "button_group input_group",
    "toggle_group radio_group",
    "toggle_group checkbox",
    "button copy_button",
    "button dropdown_menu",
    "foundation_select select search_select",
    "select dropdown",
    "dropdown dropdown_menu",
    "date_picker date_range_picker",
    "date_range_picker filter_builder",
    "form_wizard onboarding_checklist",
    "auth_panel settings_panel",
    "settings_panel onboarding_checklist",
    "slider progress",
    "color_picker image_editor drawing_canvas",
    "signature_pad drawing_canvas",
    "drawing_board drawing_canvas",
    "drawing_board flow_canvas",

    "accordion collapsible",
    "collapsible foundation_sidebar",
    "foundation_sidebar side_nav navigation_menu",
    "breadcrumb breadcrumb_trail",
    "breadcrumb_trail file_tree",
    "navigation_menu menubar",
    "menubar context_menu dropdown_menu",
    "kbd command_palette",
    "command_palette search_select",
    "foundation_tabs tab_group",
    "tab_group dock_workspace",
    "split_layout dock_workspace",
    "foundation_sidebar sheet",
    "sheet side_drawer dialog",
    "dialog alert_dialog confirm_modal",
    "foundation_popover action_popover floating",
    "foundation_popover hover_card tooltip",
    "tooltip guided_tour",
    "guided_tour onboarding_checklist",

    "alert toast notification_center",
    "alert alert_dialog",
    "notification_center message_inbox activity_feed",
    "progress spinner skeleton",
    "spinner loader",
    "card item empty",
    "item avatar badge",
    "avatar presence_bar",
    "separator typography",
    "separator item",
    "typography direction",
    "aspect_ratio carousel media_gallery",
    "carousel slide_deck",
    "scroll_area pagination",
    "scroll_area table",
    "pagination table data_grid",
    "data_grid pivot_table spreadsheet",
    "query_builder filter_builder data_builder",
    "data_builder json_inspector",
    "pivot_table print_report",
    "print_report pdf_viewer",
    "file_tree file_browser file_upload",
    "file_browser context_menu",
    "file_upload prompt_file_upload",
    "media_gallery image image_editor",
    "pdf_viewer signature_pad",

    "chart chart_axis chart_legend chart_tooltip",
    "chart bar_chart",
    "line_chart area_chart bar_chart",
    "bar_chart pie_chart",
    "pie_chart chart_legend",
    "line_chart spark_line",
    "spark_line metric_strip radial_gauge",
    "heat_map marker_map",
    "heat_map pivot_table",
    "gantt_chart project_timeline kanban_board",
    "kanban_board activity_feed",
    "plan_picker shopping_cart checkout_review",

    "code_editor code_diff terminal_console",
    "code_diff diff",
    "diff code_block",
    "copy_button code_block",
    "json_inspector code_editor",
    "markdown_editor markdown_reader markdown",
    "markdown code_block sources",
    "message_inbox comment_thread mention_input",
    "comment_thread reaction_bar feedback_bar",
    "presence_bar activity_feed",
    "conversation message system_message",
    "message message_edit branch_picker",
    "conversation prompt_input",
    "prompt_input suggestion model_selector",
    "prompt_input attachment",
    "attachment prompt_file_upload image",
    "artifact artifact_viewer",
    "loader text_shimmer thinking_bar",
    "thinking_bar reasoning",
    "reasoning chain_of_thought steps",
    "steps agent_run decision_log",
    "tool_call tool_approval agent_run",
    "token_usage context_meter model_selector",
  ];
  const byModule = new Map(entries.map(row => [row.module, row]));
  const related = new Map();
  for (const names of relatedSets) {
    const family = names.split(" ").map(name => byModule.get(name)).filter(Boolean);
    for (const row of family) {
      if (!related.has(row)) related.set(row, new Set());
      for (const other of family) {
        if (other !== row) related.get(row).add(other);
      }
    }
  }
  const relatedLabels = {
    checkbox_group: "Checkbox Group",
    radio_group: "Radio Group",
    toggle_group: "Toggle Group",
    button_group: "Button Group",
    input_group: "Input Group",
    input_otp: "Input OTP",
  };
  let currentRow;
  let reference;

  async function detail(row, tab) {
    const path = route(row);
    if (tab === "code") tab = "source";
    const tabs = row.image
      ? ["preview", "source"]
      : ["preview", "source", "usage", "api"];
    if (!tabs.includes(tab)) tab = "preview";
    if (currentRow !== row) {
      currentRow = row;
      reference = null;
      title.textContent = row.title;
      reader.innerHTML = `<div class="byline"><a href="${galleryLink(row.group)}">${groupsByName.get(row.group)}</a> / ${row.builtin ? "Topcoat UI" : row.image ? "Starter app" : "Topcoat Blocks"}</div>
        <p class="description"></p>
        <div class="view-tabs">${tabs.map((t) => `<a href="${path}/${t}">${t === "api" ? "API" : human(t)}</a>`).join("")}
        <a class="open-original" href="${row.demo}" target="_blank" rel="noopener">Open demo ${arrow}</a></div>
        <div class="panels"></div>`;
      reader.querySelector(".byline").append(star(row));
      const siblings = related.get(row);
      if (siblings?.size) {
        const links = [...siblings].map(other =>
          `<a href="${route(other)}/preview">${relatedLabels[other.module] || other.title}</a>`);
        reader.querySelector(".description").insertAdjacentHTML("afterend",
          `<nav class="see-also" aria-label="See also"><span>See also</span>${links.join("")}</nav>`);
      }
      if (row.image)
        reader.querySelector(".description").innerHTML =
          `<a download href="/${row.id}.zip">Download ZIP</a> · <a href="/docs/templates">Run locally</a>`;
    }
    const tabsBar = reader.querySelector(".view-tabs");
    for (const a of tabsBar.children)
      a.setAttribute(
        "aria-current",
        a.pathname === path + "/" + tab ? "page" : "false",
      );
    for (const child of reader.querySelector(".panels").children)
      child.hidden = child.dataset.view !== tab;
    if (reader.querySelector(`[data-view="${tab}"]`)) return;
    const panel = document.createElement("div");
    panel.className = "prose";
    panel.dataset.view = tab;
    panel.textContent = "Loading…";
    reader.querySelector(".panels").append(panel);
    try {
      if (!row.image && !reference) {
        const request = read(modulePath(row) + ".json");
        reference = request;
        request.catch(() => {
          if (reference === request) reference = null;
        });
      }
      const ref = row.image ? {} : await reference;
      if (!panel.isConnected) return;
      if (!row.image) {
        const summary = reader.querySelector(".description");
        summary.textContent = ref.description;
      }
      panel.replaceChildren();
      if (tab === "preview") preview(row, ref, panel);
      if (tab === "usage") usage(row, ref, panel);
      if (tab === "api") {
        panel.innerHTML =
          "<h2>Public Rust functions</h2><p>Arguments marked <code>#[default]</code> are optional.</p>";
        if (row.lib === "foundations") {
          const guide = {
            checkbox: 'The native checkbox accepts <code>name</code>, <code>value</code>, checked, required and disabled through <code>attrs</code>. <code>indeterminate</code> defaults to false. The script sets the DOM property on load and reset. The mixed mark is visual and does not change the submitted checked value.',
            checkbox_group: '<code>label</code> names the fieldset. An optional <code>name</code> applies to its children. Set <code>min</code> for form validation and <code>max</code> to cap selections. Both default to zero (no limit). The <code>data-select-all</code> checkbox counts enabled items only, selects up to the cap and clears the selection on the next click. The parent is never submitted. Set <code>disabled: true</code> to disable the entire group.',
            radio_group: '<code>name</code> groups the native radios. Supply <code>label</code> or aria-labelledby. <code>default_value</code> matches an item value. <code>disabled</code> and <code>required</code> default to false. <code>RadioGroupOrientation</code> supports Vertical (default) and Horizontal. <code>spacing</code> defaults to 3 in quarter-rem units. Pass a nonempty <code>value</code> to create an inline label around the item and its children. Without it, the item renders the original standalone control.',
            switch: '<code>SwitchSize</code> supports Sm, Md (default) and Lg. Pass name, value, checked, disabled and required through <code>attrs</code>. The input has <code>role="switch"</code>. Use a class on the wrapper to customize <code>--primary</code> for the on color.',
            field: '<code>field_choice</code> renders a label around one control and its text. It reflects checked, disabled, focus and invalid states. Pass extra label attributes through <code>attrs</code>. Avoid nesting other labels or buttons inside it.',
          }[row.id];
          if (guide) panel.insertAdjacentHTML("beforeend", "<p>" + guide + "</p><p>Set <code>aria-invalid=&quot;true&quot;</code> on an invalid input and connect its error message with <code>aria-describedby</code>.</p>");
        }
        if (row.lib === "foundations" && row.id === "button")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>ButtonVariant</code> defaults to <code>Primary</code>. Other styles are Secondary, Outline, Ghost, Destructive and Link.</p>' +
            '<p><code>ButtonSize</code> supports Xs, Sm, Md (default), Lg, IconXs, IconSm, Icon and IconLg. The square sizes match the four text heights.</p>' +
            '<p><code>child</code> holds the label and icons. Mark icons with <code>data-icon="inline-start"</code> or <code>data-icon="inline-end"</code> for direction-aware padding. Pass native attributes such as type, disabled and aria-busy through <code>attrs</code>. Add <code>style="border-radius:9999px"</code> for a pill.</p>' +
            '<p><code>button_variants(variant, size)</code> returns the same classes for links and other controls. Link changes appearance only.</p>');
        if (row.lib === "foundations" && row.id === "button_group")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>label</code> names the group. <code>orientation</code> accepts <code>ButtonGroupOrientation::Horizontal</code> (default) or <code>Vertical</code>. Pass <code>dir="rtl"</code> through <code>attrs</code> or inherit direction.</p>' +
            '<p>Direct children share edges. Each control owns its size, disabled state and events. <code>button_group_text</code> wraps a label or value. <code>button_group_separator</code> draws a decorative divider across the group. Nested groups keep their own corners.</p>');
        if (row.lib === "foundations" && row.id === "toggle")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>ToggleVariant</code> supports <code>Default</code> and <code>Outline</code>. <code>ToggleSize</code> supports Sm, Md (default) and Lg. Pass text, icons or both as children.</p>' +
            '<p><code>ToggleKind::Independent</code> (default) uses a checkbox. <code>Exclusive</code> uses a radio input with a shared name. Use independent children inside Toggle Group.</p>' +
            '<p>Pass name, value, checked, disabled and aria-label through <code>attrs</code>. The class attribute styles the label. Set <code>--primary</code> and <code>--primary-foreground</code> there to customize the selected colors. Direct children can use <code>peer-checked:</code> styles.</p>' +
            '<p><code>toggle::toggle_group</code> is deprecated. Use <a href="/components/foundations/toggle_group/api">Toggle Group</a> for managed selection.</p>');
        if (row.lib === "foundations" && row.id === "toggle_group")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>label</code> names the fieldset. <code>ToggleGroupMode::Single</code> (default) permits one checked option. <code>Multiple</code> allows several. Set <code>required: true</code> to prevent clearing the last selection and reject empty submissions.</p>' +
            '<p><code>variant: ToggleVariant::Outline</code> outlines all items. Default preserves individual borders. Set <code>size</code> to ToggleSize::Sm, Md or Lg to override the child sizes. <code>spacing</code> defaults to 2 in quarter-rem units. Zero joins adjacent borders.</p>' +
            '<p><code>ToggleGroupOrientation</code> supports Horizontal (default) and Vertical. The older <code>vertical: true</code> still forces vertical layout. Arrow keys follow the axis and text direction, skip disabled items and wrap unless <code>loop_focus: false</code>.</p>' +
            '<p>Pass fieldset attributes through <code>attrs</code>. Set <code>disabled: true</code> on the group to disable every input or pass disabled to a single toggle. Both disabled and required default to false. The shared script manages selection and keyboard focus.</p>');
        if (row.lib === "foundations" && row.id === "input_group")
          panel.insertAdjacentHTML("beforeend",
            "<p><code>InputGroupAlign</code> supports <code>InlineStart</code> (default), <code>InlineEnd</code>, <code>BlockStart</code> and <code>BlockEnd</code>.</p>" +
            "<p><code>InputGroupButtonSize</code> supports <code>Xs</code>, <code>Sm</code> (default), <code>IconXs</code> and <code>IconSm</code>. Buttons default to <code>type=button</code>. Give icon buttons an accessible name with <code>aria-label</code>.</p>" +
            "<p>Use <code>input_group_text</code> inside an addon for prefixes and suffixes. Wrap a custom editor in <code>input_group_control</code> to receive focus when a passive addon is clicked.</p>" +
            "<p><code>input_group_password_toggle()</code> switches a password input between masked and visible. <code>input_group_copy_button()</code> copies the current input or textarea value, including read-only text. Both take optional button attributes through <code>attrs</code> and act only on their own group. Clipboard access requires HTTPS or localhost.</p>");
        if (row.lib === "foundations" && row.id === "input_otp")
          panel.insertAdjacentHTML("beforeend",
            "<p><code>digits</code> sets the length from 1 to 12 characters and defaults to 6. Set <code>group_size</code> to 0 for no grouping or 3 for groups of three. The default separator is an en dash (–).</p><p><code>OtpPattern::Digits</code> accepts 0–9 and uses a numeric keyboard. <code>OtpPattern::Letters</code> accepts A–Z and a–z. <code>OtpPattern::Alphanumeric</code> accepts both letters and digits. Letter case is preserved.</p>");
        if (row.lib === "foundations" && row.id === "slider")
          panel.insertAdjacentHTML("beforeend",
            "<p><code>show_labels</code> defaults to <code>false</code>. Set it to <code>true</code> to show a scale starting at <code>min</code>.</p>" +
            "<p><code>label_step</code> sets the distance between labels. If omitted or zero, it uses <code>step</code>. Only <code>step</code> controls how far the thumb moves. The scale skips intermediate labels when they would overlap.</p>");
        if (row.lib === "foundations" && row.id === "input")
          panel.insertAdjacentHTML("beforeend",
            "<p>Pass native attributes and event handlers through <code>attrs</code>. The default type is <code>text</code>. Use <code>type=&quot;password&quot;</code> to mask text and <code>aria-invalid=&quot;true&quot;</code> for the error style. Add actions with <a href='/components/foundations/input_group/api'>Input Group</a>.</p>");
        if (supportsBackdrop(row))
          panel.insertAdjacentHTML(
            "beforeend",
            `<p><code>close_on_backdrop</code> defaults to <code>false</code>. Set it to <code>true</code> to dismiss the modal with an outside click or tap.</p>`,
          );
        for (const fn of ref.api) panel.append(copyable(fn, "rust"));
      }
      if (tab === "source") {
        if (row.image) embed(panel, row.code, "Template source", "guide");
        else {
          const assets = ref.sharedAssets
            ? await read('/modules/' + row.lib + '/_assets.json')
            : ref.assets;
          showSource(panel, { rust: ref.source, ...assets });
        }
      }
    } catch (error) {
      panel.textContent = "This reference couldn’t load. ";
      const retry = document.createElement("button");
      retry.textContent = "Retry";
      retry.onclick = () => {
        panel.remove();
        reference = null;
        detail(row, tab);
      };
      panel.append(retry);
      console.error(error);
    }
  }
  function navigate(path) {
    history.pushState(null, "", path);
    showPage();
  }
  function showPage() {
    // Preserve shared links from the original hash router and ordinary in-page anchors.
    const fragment = location.hash.slice(1);
    if (/^(home|components|category|templates|docs)(\/|$)/.test(fragment)) {
      const path = fragment === "home" ? "/" : fragment === "docs" ? "/docs/start" : "/" + fragment;
      history.replaceState(history.state, "", path);
    }
    const [page, lib, id, tab] = location.pathname.slice(1).split("/");
    setup.forEach((panel) => (panel.open = false));
    const row =
      page === "templates"
        ? templates.find((x) => x.id === lib)
        : page === "components"
          ? entries.find((x) => x.lib === lib && x.id === id)
          : null;
    const guide = page === "docs";
    const target = document.getElementById(location.hash.slice(1));
    const legacy = target?.closest("#examples,#grid,#prompt");
    root.parentElement.classList.toggle("legacy", !!legacy);
    if (legacy) requestAnimationFrame(() => target.scrollIntoView());
    const inReader = !!row || guide;

    reader.hidden = !inReader;
    results.hidden = inReader;
    root.classList.toggle("reading", inReader);
    sidebar.classList.toggle("guides", guide);
    const nav = guide
      ? "docs"
      : page === "templates"
        ? "templates"
        : "components";
    for (const link of document.querySelectorAll("[data-page]"))
      link.setAttribute(
        "aria-current",
        link.dataset.page === nav ? "page" : "false",
      );
    category =
      row?.group ||
      (page === "category" && groupsByName.has(lib)
        ? lib
        : page === "templates"
          ? "templates"
          : "all");
    outline(category, row);
    if (inReader) {
      moreCards?.disconnect();
      revealCards?.disconnect();
      cards.replaceChildren();
    }
    if (!row) {
      reader.replaceChildren();
      currentRow = null;
    }
    if (guide) docs(lib);
    else if (row) detail(row, row.image ? id : tab);
    else {
      title.textContent =
        category === "all"
          ? "UI components for Topcoat"
          : groupsByName.get(category);
      find.value = history.state?.search || "";
      render(false, history.state?.limit || batchSize);
    }
    document.title = title.textContent + " · Topcoat Blocks";
    if (
      ["", "components", "templates", "docs", "category", "home"].includes(page)
    ) {
      if (!inReader && history.state?.scroll)
        window.scrollTo(0, history.state.scroll);
      else window.scrollTo(0, 0);
    }
  }
  root.addEventListener(
    "click",
    (e) => {
      if (!results.hidden && e.target.closest("#cards .sample,#cards a")) {
        history.replaceState({ ...history.state, scroll: window.scrollY }, "");
      }
    },
    true,
  );
  document
    .querySelector('[data-page="components"]')
    .addEventListener("click", (e) => {
      if (location.pathname === "/components" && !e.metaKey && !e.ctrlKey) {
        e.preventDefault();
        openGallery("all");
      }
    });
  document.addEventListener("click", (event) => {
    const link = event.target.closest("a[href]");
    if (!link || event.defaultPrevented || event.button !== 0 || event.metaKey ||
        event.ctrlKey || event.shiftKey || event.altKey || link.target || link.hasAttribute("download") ||
        link.origin !== location.origin || link.search || link.hash) return;
    if (!/^\/(?:$|(?:components|templates|category)(?:\/|$)|docs\/.)/.test(link.pathname)) return;
    event.preventDefault();
    navigate(link.pathname);
  });
  window.addEventListener("popstate", showPage);
  window.addEventListener("hashchange", showPage);
  showPage();
})();
