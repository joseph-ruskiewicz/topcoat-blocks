(function catalog() {
  const root = document.querySelector("#catalog");
  const find = root.querySelector("#find");
  const cards = root.querySelector("#cards");
  const more = root.querySelector("#more");
  const filters = [...root.querySelectorAll("[data-category]")];
  const { groups, blockGroups, componentGroups, special, featured, docLinks, guides, order } = JSON.parse(document.getElementById("navigation-data").textContent);
  const human = (id) =>
    special[id] || (id[0].toUpperCase() + id.slice(1)).replaceAll("_", " ");
  const entries = [];
  const uiNames = new Set(root.dataset.builtins.split(" ").filter(Boolean));
  function add(lib, module, builtin = false) {
    const id = lib === "foundations" ? module.replace(/^foundation_/, "") : module;
    const group = componentGroups[`${lib}/${id}`] ?? Object.keys(groups).find((key) =>
      groups[key].split(" ").includes(lib),
    );
    const foundation = lib === "foundations";
    entries.push({
      module,
      lib,
      id,
      builtin,
      block: blockGroups.includes(group),
      customized: foundation && !builtin && uiNames.has(id),
      group,
      title: special[module] || human(id),
      demo: `/${lib}`,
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
  function rank(row) {
    const i = featured.indexOf(row.id);
    return row.builtin || row.customized || i < 0 ? featured.length : i;
  }
  entries.sort((a, b) => rank(a) - rank(b) || a.title.localeCompare(b.title));
  const templates = []; // Template browsing is paused during component review.
  const glyph = (path) =>
    `<svg viewBox="0 0 24 24" aria-hidden="true">${path}</svg>`;
  const source = glyph('<path d="m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16"/>');
  const copy = glyph(
    '<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M15 5V4a1 1 0 0 0-1-1H4a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h1"/>',
  );
  const arrow = glyph('<path d="M6 18 18 6M6 6h12v12"/>');
  const check = glyph('<path d="m4 12 5 5L20 6"/>');
  const down = glyph('<path d="m6 9 6 6 6-6"/>');

  function chartThumbnail(id) {
    const accent = "var(--accent)", teal = "#0d9488", navy = "#256080";
    let drawing;
    switch (id) {
      case "radial_gauge":
        drawing = `<path d="M14 86a66 66 0 0 1 132 0" stroke="var(--line)" stroke-width="16" fill="none"/>
          <path d="M14 86a66 66 0 0 1 132 0" stroke="${accent}" stroke-width="16" fill="none" pathLength="100" stroke-dasharray="72 100"/>
          <text x="80" y="86" fill="currentColor" font-size="25" text-anchor="middle">72%</text>`;
        break;
      case "line_chart":
        drawing = '<path d="M4 86L34 49L65 62L96 23L127 43L156 7" fill="none" stroke="var(--accent)" stroke-width="3"/>' +
          [86,49,62,23,43,7].map((y,i) => `<circle cx="${[4,34,65,96,127,156][i]}" cy="${y}" r="4"/>`).join("");
        break;
      case "chart_axis":
        drawing = `<path d="M28 8V89H158M28 9H158M28 49H158" stroke="var(--line)" fill="none"/>
          <g fill="currentColor" font-size="12"><text x="1" y="14">100</text><text x="8" y="53">50</text>
          <text x="15" y="92">0</text><text x="29" y="106">Jan</text><text x="82" y="106">Feb</text><text x="134" y="106">Mar</text></g>
          <path d="M38 75L92 38L146 20" stroke="${accent}" stroke-width="3" fill="none"/>`;
        break;
      case "chart_label":
      case "chart_plot":
      case "chart_reference":
      case "chart_tooltip":
        drawing = [34,68,49,84].map((h,i) =>
          `<rect x="${i*40+4}" y="${106-h}" width="32" height="${h}" rx="3" opacity="${id==="chart_label"?1:.48}"/>` +
          (id === "chart_label" ? `<text x="${i*40+20}" y="${100-h}" text-anchor="middle" font-size="13" fill="currentColor">${h}</text>` : "")).join("");
        if (id === "chart_plot")
          drawing += `<path d="M0 84L60 66L100 75L160 22V106H0Z" fill="${teal}" fill-opacity=".32"/><path d="M0 62L60 25L100 44L160 11" stroke="${navy}" stroke-width="3" fill="none"/>`;
        if (id === "chart_reference")
          drawing += '<path d="M0 46H160" stroke="currentColor" stroke-dasharray="5 3" stroke-width="2"/><text x="2" y="30" fill="currentColor" font-size="12">Goal 60</text>';
        if (id === "chart_tooltip")
          drawing += '<path d="M60 33V106" stroke="currentColor"/><circle cx="60" cy="38" r="4"/><path d="M12 0H108V26H66L60 32L54 26H12Z" fill="var(--ink)"/><text x="26" y="18" fill="var(--paper)" font-size="13">Feb　68</text>';
        break;
      case "histogram":
        drawing = [14,28,61,95,80,48,36,10].map((h,i) => `<rect x="${i*20}" y="${105-h}" width="19" height="${h}"/>`).join("");
        break;
      case "calendar_heatmap":
        drawing = Array.from({length:30},(_,i) => `<rect x="${(i+2)%7*22+4}" y="${Math.floor((i+2)/7)*22+2}" width="18" height="18" rx="3" opacity="${.15+((i*7)%11)/13}"/>`).join("");
        break;
      case "waterfall_chart":
        drawing = [[55,100],[19,55],[19,36],[36,62],[40,62],[40,100]].map(([y,b],i) => `<rect x="${i*27+1}" y="${y}" width="23" height="${b-y}" fill="${i===2||i===3?teal:accent}"/>`).join("");
        break;
      case "bullet_chart":
        drawing = [90,125,70].map((w,i) => `<g transform="translate(4 ${10+i*34})"><rect width="152" height="23" opacity=".15"/><rect y="6" width="${w}" height="11"/><path d="M108 0V23" stroke="currentColor" stroke-width="3"/></g>`).join("");
        break;
      case "candlestick_chart":
        drawing = [46,30,37,21,27,12].map((y,i) => `<g transform="translate(${14+i*26} ${y})" style="color:${i%2?accent:teal}"><path d="M0 -11V50" stroke="currentColor" stroke-width="2"/><rect x="-8" width="16" height="35" fill="currentColor"/></g>`).join("");
        break;
      case "box_plot":
        drawing = [32,54,23].map((x,i) => `<g transform="translate(${x} ${19+i*36})" stroke="${navy}" stroke-width="2">
          <path d="M-15 -6V6M-15 0H83M83 -6V6"/>
          <rect y="-12" width="60" height="24" fill="var(--paper)"/>
          <path d="M${20+i*8} -12v24" stroke="${teal}" stroke-width="4"/></g>`).join("");
        break;
      case "chart_controls":
      case "chart_export":
        drawing = `<path d="M4 61L30 45L60 55L86 21L120 34L156 7" fill="none" stroke="${accent}" stroke-width="4"/>` +
          (id==="chart_controls" ? '<rect x="4" y="81" width="152" height="20" opacity=".22"/><path d="M25 78V104M123 78V104" stroke="currentColor" stroke-width="6"/>' : '<text x="80" y="97" text-anchor="middle" font-size="15" fill="currentColor">SVG　PNG　CSV</text>');
        break;
      case "composed_chart":
        drawing = [31,52,34,69,55,86].map((h,i) => `<rect x="${i*27+4}" y="${100-h}" width="19" height="${h}" rx="2"/>`).join("") +
          `<path d="M13 79L40 67L67 71L94 54L121 46L148 26" stroke="${teal}" stroke-width="4" fill="none"/>`;
        break;
      case "scatter_chart":
        drawing = [[12,80,7],[34,64,10],[60,81,6],[63,49,14],[94,54,8],[104,20,10],[128,38,13],[150,10,6]].map(([x,y,r],i) =>
          `<circle cx="${x}" cy="${y}" r="${r}" fill="${i%2?teal:accent}" opacity=".85"/>`).join("");
        break;
      case "radar_chart":
        drawing = `<path d="M80 2L135 26V84L80 108L25 84V26Z M80 2V108M25 26L135 84M25 84L135 26" fill="none" stroke="var(--line)"/>
          <path d="M80 11L111 42L128 80L80 89L47 74L37 32Z" fill-opacity=".24" stroke="${accent}" stroke-width="2"/>
          <path d="M80 29L128 30L101 68L80 101L34 79L56 43Z" stroke="${teal}" fill="${teal}" fill-opacity=".18" stroke-width="2"/>`;
        break;
      case "radial_bar_chart":
      case "sunburst_chart":
        drawing = [accent,teal,navy].map((c,i) =>
          `<circle cx="80" cy="55" r="${46-i*14}" transform="rotate(-90 80 55)" stroke="${c}" fill="none" pathLength="100" stroke-width="12" stroke-dasharray="${id==="sunburst_chart"?"30 3.33":(85-i*17)+" 100"}"/>`).join("");
        break;
      case "funnel_chart":
        drawing = [accent,teal,navy,"#f7a224"].map((c,i) =>
          `<path d="M${i*15} ${i*27}h${160-i*30}l-14 24H${i*15+14}Z" fill="${c}"/>`).join("");
        break;
      case "treemap":
        drawing = `<rect width="80" height="105" rx="3"/><rect x="84" width="76" height="62" rx="3" fill="${teal}"/><rect x="84" y="66" width="46" height="39" rx="3" fill="${navy}"/><rect x="134" y="66" width="26" height="39" rx="3" fill="#f7a224"/>`;
        break;
      case "sankey":
        drawing = `<g fill="none" opacity=".65"><path d="M8 27C83 27 73 71 152 71" stroke="${accent}" stroke-width="37"/><path d="M8 79C83 79 73 24 152 24" stroke="${teal}" stroke-width="23"/></g>
          <path d="M0 8h9v38H0zM151 52h9v38h-9z"/><path d="M0 67h9v24H0zM151 12h9v24h-9z" fill="${teal}"/>`;
    }
    return `<svg class="chart-thumbnail" viewBox="0 0 160 110" aria-hidden="true" style="width:170px;height:116px;fill:${accent};stroke:none">${drawing}</svg>`;
  }

  function thumbnail({ id, image }) {
    if (image) return `<img loading="lazy" src="${image}" alt="">`;
    const plate = (inner) => `<div class="plate">${inner}</div>`;
    const line = (text, right = "") =>
      `<div class="mini-row">${text}<span>${right}</span></div>`;
    const list = (...items) =>
      plate(items.map((item) => line(...item)).join(""));
    const landscape = (sky, hill, overlay = "") =>
      `<svg class="mini-photo" viewBox="0 0 160 90" style="background:${sky};stroke:none"><circle cx="123" cy="24" r="12" fill="#fff"/><path d="M0 80L56 20L96 63L121 42L160 81V90H0Z" fill="${hill}"/>${overlay}</svg>`;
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
        return `<div class="mini-select">${plate(line("Framework", down))}${list(["Topcoat", check], ["Leptos"], ["Dioxus"])}</div>`;
      case "search_select":
        return list(["⌕　San…", "×"], ["San Diego", check], ["San Jose"], ["San Francisco"]);
      case "model_selector":
        return list(["Choose model", down], ["Fast", "Low latency"], ["Reasoning", check]);
      case "branch_picker":
        return plate(line("‹　 2 of 3　 ›", "Regenerate"));
      case "date_picker":
      case "date_range_picker":
        return plate(
          line("December 2026", "‹　 ›") +
            `<div class="mini-days">${["S", "M", "T", "W", "T", "F", "S", "", "", ...Array.from({ length: 31 }, (_, i) => i + 1)].map((n) => `<span class="${n === 17 ? "picked" : id === "date_range_picker" && n > 17 && n < 22 ? "range" : ""}">${n}</span>`).join("")}</div>`,
        );
      case "box_plot":
      case "bullet_chart":
      case "calendar_heatmap":
      case "candlestick_chart":
      case "histogram":
      case "waterfall_chart":
      case "chart_controls":
      case "chart_export":
      case "composed_chart":
      case "scatter_chart":
      case "radar_chart":
      case "radial_bar_chart":
      case "funnel_chart":
      case "treemap":
      case "sunburst_chart":
      case "sankey":
        return chartThumbnail(id);
      case "live_chart":
        return plate(line("Requests / s", chip("● Live")) +
          '<svg class="sketch" viewBox="0 0 160 78"><path d="M2 54H25L32 27L40 61L46 39L53 54H86L98 9L106 68L116 33L121 54H154"/><circle cx="154" cy="54" r="4" fill="currentColor"/></svg>');
      case "spark_line":
        return plate(line("Sales<br><strong>$4,210</strong>",
          '<svg style="width:82px;height:32px;color:var(--accent)" viewBox="0 0 82 32"><path d="M1 28L13 17L22 24L35 9L43 15L57 6L69 13L81 2"/></svg>'));
      case "chart":
        return plate(line("Revenue", "Quarterly") +
          '<div class="mini-bars">' + [35,57,42,79].map(h =>
            `<i style="height:${h}%"></i><i style="height:${h+16}%;background:#0d9488"></i>`).join("") + '</div>');
      case "line_chart":
        return chartThumbnail(id);
      case "area_chart":
        return `<div class="mini-plot">${line("Weekly visitors", chip("+18.4%"))}<strong>24,816</strong><svg viewBox="0 0 220 70" aria-hidden="true">
          <path d="M0 57Q12 56 21 45T44 41T66 33T88 29T108 39T132 23T154 19T176 24T196 15T220 4V70H0Z" fill="currentColor" fill-opacity=".13" stroke="none"/>
          <path d="M0 57Q12 56 21 45T44 41T66 33T88 29T108 39T132 23T154 19T176 24T196 15T220 4"/></svg></div>`;
      case "bar_chart":
        return `<div class="mini-plot">${line("Downloads", "Last 12 months")}<div class="mini-bars">${bars.map((h) => `<i style="height:${h}%"></i>`).join("")}</div></div>`;
      case "chart_label":
      case "chart_plot":
      case "chart_reference":
      case "chart_axis":
      case "chart_tooltip":
        return chartThumbnail(id);
      case "chart_legend":
        return list(...["Desktop", "Mobile", "Tablet"].map((name, i) =>
          [`<b style="color:${colors[i+2]}">●</b>　${name}`, ["52%", "32%", "16%"][i]]));
      case "radial_gauge":
        return chartThumbnail(id);
      case "pie_chart":
        return '<div class="mini-pie" style="background:conic-gradient(var(--accent) 52%,#0d9488 52% 84%,#f7a224 84%)"></div>';
      case "heat_map":
        return `<div class="mini-heat">${Array.from({ length: 84 }, (_, i) => `<i style="opacity:${(((i * 13) % 19) + 2) / 21}"></i>`).join("")}</div>`;
      case "color_picker":
        return plate(
          `<div class="mini-color"></div>${line("#FC5A1B", colors.map((c) => `<i style="background:${c}"></i>`).join(""))}`,
        );
      case "context_meter":
        return plate(line("Context", "65% used") + '<div class="mini-track"></div>83k / 128k tokens');
      case "prompt_input":
        return plate(`<p>Ask a question…</p><br>${line("＋　 Attach", '<b class="mini-send">↑</b>')}`);
      case "mention_input":
        return list(["Review with " + chip("@al")], ["Alex Chen", check], ["Ali Park"]);
      case "message_edit":
        return plate('Update the launch date…<br><br>Cancel　　 <b class="mini-action">Save edit</b>');
      case "input_otp":
        return `<div class="mini-otp">${[4, 2, 8, "", "", ""].map((n) => `<b>${n}</b>`).join("")}</div>`;
      case "kanban_board":
        return `<div class="mini-board">${["To do", "In progress", "Done"].map((t, i) => `<div>${t}${plate(["Design", "Review", "Build"][i] + `<i style="background:${colors[i]}"></i>`)}${i === 1 ? "" : plate(i ? "Plan" : "Write")}</div>`).join("")}</div>`;
      case "project_timeline":
        return plate(line("Project schedule", "May") +
          '<svg class="sketch" viewBox="0 0 160 78"><path d="M42 15H57V39H74M98 39H113V63H127" style="stroke:currentColor"/><path d="M6 15H42M74 39H98M127 63H154" style="stroke-width:10"/></svg>');
      case "gantt_chart":
        return plate(line("Tasks", "M　T　W　T　F") +
          ["Plan","Build","Test"].map((task,i) => line(task, `<i style="width:110px;border-radius:3px;background:var(--soft)"><b style="display:block;height:11px;border-radius:3px;margin-left:${i*30}%;width:40%;background:${colors[i+2]}"></b></i>`)).join(""));
      case "data_grid":
        return list(["Project　 ↓", "Status"], ["Website", chip("Active")], ["Studio", chip("Active")], ["Research", "Draft"]);
      case "spreadsheet":
        return plate(line("B3", "fx　=SUM(B1:B2)") +
          '<div class="mini-cells"><b></b><b>A</b><b>B</b><b>1</b><span>Paper</span><span>12</span><b>2</b><span>Ink</span><span>24</span><b>3</b><span>Total</span><strong>36</strong></div>');
      case "pivot_table":
        return list(["Region", "Q1　　 Q2"], ["⌄ West", "$12k　 $18k"], ["　 LA", "$7k　 $10k"], ["　 SF", "$5k　　 $8k"], ["› East", "$14k　 $16k"]);
      case "attachment":
        return plate(line(chip("PDF") + "Brief.pdf", "×"));
      case "prompt_file_upload":
        return plate(`<p>Review these files…</p><br>${line('<b class="mini-action">Attach files</b>', '<b class="mini-send">↑</b>')}`);
      case "file_upload":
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
        return list(["Workspace", down], ["New project", "⌘ N"], ["Import…"], ["Settings", "⌘ ,"]);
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
        return list(["Notifications", chip("2 new")], ["Invite received", "2m"], ["Build complete", "8m"]);
      case "confirm_modal":
        return plate('Discard draft?<br><br>Keep editing　　 <b class="mini-action">Discard</b>');
      case "alert_dialog":
      case "dialog":
      case "tool_approval":
        return plate(
          "Allow file search?<br><br>Deny　　 <b class='mini-action'>Allow</b>",
        );
      case "file_tree":
        return list(["⌄　src"], ["　　 main.rs"], ["　⌄　views"], ["　　　 home.rs"], ["　Cargo.toml"]);
      case "file_browser":
        return plate(line("Files / Assets", "＋") + '<br>▰　 Photos　　 ▰　 Logos');
      case "side_nav":
      case "sidebar":
        return list(
          ["⌄　Workspace"],
          ["　　 Assets", "12"],
          ["　　 Projects", "3"],
          ["　　 Archive", "8"],
        );
      case "loader":
        return plate(line("Waiting for response", "●　●　●"));
      case "skeleton":
        return plate("━━━━━━<br>━━━━━━━━━━━━━━<br>━━━━━━━━━");
      case "reaction_bar":
        return plate("♡　12　　 +1　 4　　 ＋");
      case "feedback_bar":
        return plate(line("Helpful?", glyph('<path d="M2 10h4v11H2zM6 10l6-8q3 0 2 7h6q2 0 1 4l-2 8H6"/>') +
          glyph('<path transform="rotate(180 12 12)" d="M2 10h4v11H2zM6 10l6-8q3 0 2 7h6q2 0 1 4l-2 8H6"/>') + "　×"));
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
      case "image":
        return landscape("#bae6fd", "#0d9488");
      case "media_gallery":
        return `<div class="mini-gallery">${landscape("#bae6fd","#256080")}${landscape("#fed7aa","#b45309")}${landscape("#ddd6fe","#6d28d9")}</div>`;
      case "image_editor":
        return plate(line("Crop", "Rotate　 Reset") + landscape("#d1fae5","#047857", '<rect x="34" y="8" width="92" height="72" style="stroke:white;stroke-dasharray:4 2;fill:none"/>'));
      case "tooltip":
        return '<b class="mini-action">Add to favorites</b>';
      case "empty":
        return plate("No results found");
      case "code_editor":
        return plate(line("main.rs", "×") + "<code>1　 fn main() {<br>2　　　 render(view);▏<br>3　 }</code>");
      case "code_block":
        return plate(line("Shell", "Copy") + "<br><code>cargo add topcoat</code>");
      case "terminal_console":
        return plate("<code>$ topcoat dev<br>  Ready on localhost</code>");
      case "code_diff":
        return plate(line("Before", "After") + '<code><del>v1.0.0</del>　　 ' + chip("v1.1.0") + '</code>');
      case "diff":
        return plate("<code>− let count = 1;<br>+ let count = 2;</code>");
      case "json_inspector":
        return list(["⌄　user", "{2}"], ["　　 name", '"Alex"'], ["　 ›　roles", "[3]"]);
      case "activity_feed":
        return list(
          ["Alex joined", "Now"],
          ["Sam shared a file", "2m"],
          ["Draft saved", "8m"],
        );
      case "login_form":
        return list(["Welcome back"], ["Email", "you@example.com"], [chip("Sign in")]);
      case "registration_form":
        return list(["Join Studio"], ["Name", "Alex Park"], ["Password", "••••••••"], [chip("Create account")]);
      case "analytics_dashboard":
        return list(["Store overview", "Latest"], ["Orders", "126"], ["Customers", chip("+28")]);
      case "chat_workspace":
        return list(["Research assistant"], ["What should we investigate?"], [chip("Find sources"), "Send"]);
      case "ai_workflow_builder":
        return list(["Draft an answer"], [chip("Question"), "→", chip("Search")], ["Output", "Draft"]);
      case "order_checkout":
        return list(["Canvas tote", "$28.00"], ["Delivery", "$4.00"], ["Total", chip("$32.00")]);
      case "account_settings":
        return list(["Account settings"], ["Notifications", "Weekly"], ["Reset", chip("Save changes")]);
      case "app_navigation":
        return list(["Studio", chip("Menu")], ["Overview", "3 projects"], ["Team", "2 online"]);
      case "task_planner":
        return list(["Launch checklist", "1 of 3"], ["✓ Review copy"], ["□ Test on mobile"], ["□ Publish"]);
      case "auth_panel":
        return list(
          ["Sign in"],
          [chip("Continue with SSO")],
          ["GitHub", "Google"],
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
        return plate('<svg class="sketch" viewBox="0 0 160 78"><path d="M6 61C44 3 70 17 41 51S70 73 96 35S152 22 147 59"/></svg>');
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
        return list(["Alex", "2 replies"], ["Update the title?"], ["　Jo", chip("Resolved")]);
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
        return list(["From", chip("Orders")], ["Select", "SUM(total)"], ["Group by", "Month"], ["Run query", arrow]);
      case "filter_builder":
        return list(
          ["Where", "＋"],
          ["Status　 is", chip("Active")],
          ["Owner　 is", "Sam"],
        );
      case "side_drawer":
        return plate('<div class="mini-panes"><i></i><div>Details　　 ×<br><br>Owner　 Jo<br>Status　 Draft</div></div>');
      case "dock_workspace":
      case "split_layout":
        return plate(
          `<div class="mini-panes"><i></i><i></i>${id === "dock_workspace" ? "<i></i>" : ""}</div>`,
        );
      case "markdown_editor":
        return plate("<code># Hello world<br><br>**Edit** your draft.</code>");
      case "markdown_reader":
        return list(["Contents", down], ["01　Introduction", "1"], ["02　Setup", "3"], ["03　Examples", "7"]);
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
        return list(["Quarterly report", "PDF"], ["Revenue", "$20,440"], ["Expenses", "$8,200"], ["‹　　 1 / 5　　 ›"]);
      case "print_report":
        return plate(line("Print report", "A4") + '<hr>Annual sales<br><strong>$82,400</strong><hr>' + line("Page 1", "Print"));
      case "slide_deck":
        return plate('<div class="mini-landscape"><strong>Launch plan</strong></div>' + line("‹　 1 / 5　 ›", "Present"));
      case "workflow_canvas":
        return `<div class="mini-flow">${plate("Ask")} → ${plate("Answer")}</div>`;
      case "workflow_connection":
        return plate(line("Question ● · · · · ○", "Reply") + line("Choose an input", chip("Esc")));
      case "workflow_controls":
        return plate(line("−　100%　+", chip("Fit") + "　Lock"));
      case "workflow_edge":
        return list(["Search ─────→", "Docs"], ["Fallback · · · ⇢", "Agent"]);
      case "workflow_node":
        return list(["Search docs", chip("Running")], ["3 matches", "84%"]);
      case "workflow_panel":
        return list(["Run 42", chip("Live")], ["Steps complete", "1 of 2"]);
      case "workflow_toolbar":
        return plate(line(chip("▶　Run") + "　Stop", "Reset"));
      case "audio_player":
        return list(["Bell recording", chip("1.25×")], ["▶　━━●──────", "0:02 / 0:06"]);
      case "mic_selector":
        return list(["Microphone", "⌄"], ["Built-in microphone"], ["USB microphone", "✓"]);
      case "speech_input":
        return list([chip("Listening…"), "Stop"], ["Draft a reply to Alex…"]);
      case "transcription":
        return list(["0:00　Welcome back."], [chip("0:03　Ready to start?")], ["0:05　Yes, let’s go."]);
      case "voice_selector":
        return list(["Voice", "⌄"], ["Brook", "English (US)"], [chip("▶　Preview voice")]);
      case "open_in_chat":
        return list(["Open in chat", "⌄"], ["ChatGPT", "↗"], ["Claude", "↗"]);
      case "agent_terminal":
        return plate(line("$ cargo test", chip("Exit 0")) + "<code>24 passed · 1.4 s</code>");
      case "file_changes":
        return list(["Changed files", "3"], ["M　main.rs", "+8 −2"], ["A　config.rs", "+14"], ["D　old.rs", "−7"]);
      case "web_preview":
        return plate(line("Preview", "↗") + '<div class="mini-landscape">North Studio</div>');
      case "sandbox":
        return list(["Generated card", chip("Ready")], ["›　Source", "HTML"], ["›　Build log", "42 ms"]);
      case "schema_display":
        return list(["⌄　Profile", "2 fields"], ["name", "string"], ["age", "integer"]);
      case "package_info":
        return list(["studio-kit", chip("1.3.0")], ["Installed", "1.2.0"], ["Update package", arrow]);
      case "environment_variables":
        return list(["Environment", "3 keys"], ["APP_MODE", "preview"], ["API_KEY", "••••••"], ["REGION", "Missing"]);
      case "snippet":
        return plate(line("<code>$ cargo add topcoat</code>", copy));
      case "agent_run":
        return list(["✓　Read project"], ["✓　Compare options"], ["○　Review results", "Pause"]);
      case "steps":
        return list(["1　Gather sources", check], ["2　Draft response", chip("Current")], ["3　Verify links"]);
      case "chain_of_thought":
        return list(["Research trail", down], ["　├　Search docs", "4 hits"], ["　└　Read guide", "1.2 s"]);
      case "reasoning":
        return plate(line("Thought for 8 seconds", down));
      case "decision_log":
        return list(["Decision", chip("Reviewed")], ["Use local storage"], ["Evidence", "3 sources"]);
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
        return plate('<strong class="mini-shimmer">Generating response…</strong>');
      case "thinking_bar":
        return plate(line("Thinking…", chip("Answer now")));
      case "message":
        return plate("How can I help?");
      case "checkpoint":
        return list(["Draft 2", chip("Restore")], ["Before edits", "10:34"]);
      case "plan":
        return plate(line("Release plan", chip("1 of 3")) +
          '<div class="mini-track" style="background:linear-gradient(90deg,var(--accent) 33%,var(--line) 33%)"></div>' +
          line("Run tests", "Running"));
      case "queue":
        return list(["Remaining", chip("2")], ["Completed", down]);
      case "task":
        return list(["Check links", chip("1.3 s")], ["16 links", "Running"]);
      case "trace":
        return list(["Search project", down], ["Read guide.md", chip("Done")]);
      case "subagent":
        return list(["Reviewer", chip("Done")], ["Check labels", down]);
      case "stack_trace":
        return list(["Missing field", down], ["config.rs", "Line 42"]);
      case "test_results":
        return list(["Cart totals", chip("2 tests")], ["1 passed", "1 failed"]);
      case "questionnaire":
        return list(["Export as", ""], [chip("PDF"), "Markdown"]);
      case "tool_call":
        return list(["Search files", chip("Done")], ["12 results", down]);
      case "token_usage":
        return list(
          ["Input", "512"],
          ["Output", "824"],
          ["Total", "1,336 tokens"],
        );
      case "artifact_viewer":
        return list(["Draft.md", "v1 → v2"], ["Compare versions", down], ["Download", "↓"]);
      case "artifact":
        return list(["Project brief", "v2"], ["Draft.md", arrow]);
      default:
        return plate(human(id));
    }
  }

  function card(row) {
    const { id, title, code, command, builtin, image, lib } = row;
    const el = document.createElement("article");
    const label = title + (builtin ? " (Topcoat UI)" : "");
    const note = builtin ? "Topcoat UI" : image ? "Template" : "";
    el.innerHTML = `<div class="catalog-caption">
        <a href="${route(row)}" title="View ${label}">${title}</a>
        ${note ? `<small>${note}</small>` : ""}
        <a href="${route(row)}/source" title="View source" aria-label="View ${label} source">${source}</a>
        ${
          image
            ? `<a download href="/${id}.zip" aria-label="Download ${title} ZIP" title="Download ZIP">${glyph('<path d="M12 3v13m-6-6 6 6 6-6M4 18v3h16v-3"/>')}</a>`
            : `<button class="install" aria-label="Copy install command for ${label}" title="${command}">${copy}</button>`
        }
      </div>
      <button class="sample" aria-label="Preview ${label}">
        <span aria-hidden="true">${row.lib === "foundations" ? '<iframe loading="lazy" tabindex="-1" inert title="' + label + '" src="/modules/foundations/' + id + '.html"></iframe>' : thumbnail(row)}</span>
      </button>`;
    const frame = el.querySelector("iframe");
    if (frame) frame.onload = () => syncFrame(frame);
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
        ((category === "all" && (!row.block || q)) ||
          (category === "blocks" && row.block) ||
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
    const grouped = ["all", "blocks"].includes(category) && !q;
    const rows = grouped ? (category === "blocks" ? blockSections : catalogSections) : [...blocks, ...apps];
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
          : `${blocks.length} ${inBlocks() ? "block" : "component"}${blocks.length === 1 ? "" : "s"}`;
    more.href = category === "templates" ? "/docs/templates" : "/docs/install";
    more.innerHTML =
      (category === "templates" ? "Run a template" : "Build install command") +
      arrow;
    root.querySelector("#no-match p").textContent =
      category === "favorites" && !q
        ? "Star a component to save it here."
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
  const blockSections = blockGroups.flatMap(sectionRows);
  const inBlocks = () => category === "blocks" || blockGroups.includes(category);
  const catalogSections = order.flatMap(sectionRows);
  const route = (row) =>
    row.image ? `/templates/${row.id}` : `/${row.block ? "blocks" : "components"}/${row.lib}/${row.id}`;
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
  const canonicalPath = path => {
    const [, page, lib, id] = path.split("/");
    return page === "components" && entries.some(row => row.block && row.lib === lib && row.id === id)
      ? path.replace("/components/", "/blocks/") : path;
  };
  const favorites = new Set(
    (storage.get("favorites") || []).map(path => canonicalPath(path.replace(/^#/, "/"))),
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
    for (const frame of document.querySelectorAll("#reader iframe, #cards iframe")) syncFrame(frame);
  }
  applyTheme(storage.get("dark") === true);
  document.getElementById("theme").addEventListener("click", () => {
    const dark = !document.documentElement.classList.contains("dark");
    storage.set("dark", dark);
    applyTheme(dark);
  });
  const galleryLink = key => {
    if (key === "blocks" || key === "templates") return "/" + key;
    return key === "all" ? "/components" : "/category/" + key;
  };

  function openGallery(key) {
    find.value = "";
    sidebar.classList.remove("expanded");
    browse.setAttribute("aria-expanded", "false");
    const path = galleryLink(key);
    if (expanded === key && location.pathname === path && !["all","blocks"].includes(key)) {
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
    openGallery(inBlocks() ? "blocks" : "all");
    find.focus();
  };
  function remember() {
    history.replaceState({ ...history.state, limit, search: find.value }, "");
  }
  find.oninput = () => {
    if (results.hidden || !["all", "blocks"].includes(category)) {
      history.pushState({ search: find.value }, "", inBlocks() ? "/blocks" : "/components");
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
      btn.hidden = inBlocks() !== (key === "blocks" || blockGroups.includes(key));
      if (key === "all" || key === "blocks") continue;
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
    if (frame.closest("#cards")) {
      doc.documentElement.classList.toggle("dark", dark);
      doc.documentElement.style.background = "transparent";
      doc.documentElement.style.colorScheme = dark ? "dark" : "light";
      doc.body.style.background = "transparent";
      const gallery = doc.querySelector(".fb-gallery");
      if (gallery) {
        gallery.style.background = "transparent";
        gallery.style.color = getComputedStyle(document.body).color;
        if (!gallery.dataset.thumbnail) {
          gallery.dataset.thumbnail = "";
          const style = doc.createElement("style");
          style.textContent = `
            html, body { overflow: hidden }
            .fb-gallery {
              height: 100vh;
              grid-template: minmax(0, 1fr) / minmax(0, 1fr);
              --background: #fff;
              --card: var(--background);
              --border: #bdc2cb;
              --muted-foreground: #525866;
              --preview-shadow: 0 1px 2px #10182812, 0 3px 9px #1018280a;
            }
            .dark .fb-gallery {
              --background: #28282e;
              --border: #60606b;
              --muted-foreground: #c2c2cd;
              --preview-shadow: 0 2px 8px #0005;
            }
            .fb-gallery .fb-preview {
              margin: 14px;
              padding: 16px;
              border: 1px solid var(--border);
              border-radius: 11px;
              background: var(--background);
              box-shadow: var(--preview-shadow);
            }
            .fb-preview:not(:has(> .w-full:not([hidden]))),
            :is(#badge, #alert_dialog, #dialog, #sheet, #kbd, #toast, #aspect_ratio) .fb-preview {
              align-self: center;
              max-width: calc(100% - 28px);
            }
            :is(#accordion, #collapsible) .fb-preview { padding-block: 0 }
            #card .fb-preview { padding: 0; border: 0; background: transparent; box-shadow: none }
            #collapsible .tf-collapsible { border: 0 }
            .fb-gallery .fb-preview :is(button[data-open], button.bg-transparent, input.bg-transparent, textarea.bg-transparent,
              .tf-toast > button, .tf-context_menu > button, .tf-input_group, .tf-item, .tf-empty, .tf-scroll_area) {
              background-color: var(--background);
              border-color: var(--border);
              box-shadow: var(--preview-shadow);
            }
            .fb-preview > [data-example].w-full:not(.flex, .grid) { display: grid; justify-items: center; grid-template-columns: minmax(0,1fr) }
            .fb-gallery .tf-aspect_ratio { margin-inline: auto }
            #accordion .fb-preview > div { block-size: auto; scrollbar-gutter: auto }
            #navigation_menu.fb-sample { min-width: 360px }
            #navigation_menu .fb-preview { min-height: 0; align-items: center }
            #navigation_menu .fb-preview > nav { margin: 0 }
          `;
          doc.head.append(style);
          const sample = gallery.querySelector(".fb-sample");
          if (sample) {
            const fit = new ResizeObserver(() => {
              const scale = Math.min(1, gallery.clientHeight / sample.offsetHeight,
                gallery.clientWidth / sample.scrollWidth);
              sample.style.transform = scale < 1 ? `scale(${scale})` : "";
            });
            fit.observe(sample);
            fit.observe(gallery);
          }
        }
      }
      return;
    }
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
  function docs(topic) {
    if (!Object.hasOwn(docLinks, topic)) topic = "start";
    title.textContent = docLinks[topic];
    for (const a of docMenu.children)
      a.setAttribute(
        "aria-current",
        a.pathname === "/docs/" + topic ? "page" : "false",
      );
    let panel = reader.querySelector(`[data-guide="${topic}"]`);
    if (!panel) {
      panel = document.createElement("div");
      panel.className = "prose";
      panel.dataset.guide = topic;
      panel.innerHTML = guides[topic];
      reader.replaceChildren(panel);
    }
    for (const pre of panel.querySelectorAll("pre:not([data-slot] pre)"))
      pre.replaceWith(copyable(pre.textContent));
    const frame = panel.querySelector("iframe");
    if (frame) {
      frame.onload = () => syncFrame(frame);
      if (frame.contentDocument?.readyState === "complete" && frame.contentDocument.URL !== "about:blank")
        syncFrame(frame);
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
          if (e.target.closest("[data-notice] button")) log("alert", e.target.textContent.trim() === "Dismiss" ? "Dismissed" : "Shown");
          if (trigger) log("alert", trigger.ariaExpanded === "true" ? "Shown" : "Hidden");
        });
        break;
      case "toast":
        for (const toast of sample.querySelectorAll(".tf-toast [role=status] > div"))
          new MutationObserver(() => log("toast", toast.hidden ? "Dismissed" : "Shown"))
            .observe(toast, { attributes: true, attributeFilter: ["hidden"] });
        listen("toastaction", ".tf-toast", (_, e) => e.detail.action);
        break;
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
      case "tabs":
        listen("tabchange", '[role="tab"]', el => el.textContent.trim());
        break;
      case "button": case "button_group": case "pagination":
        listen("click", "button, a", el => el.getAttribute("aria-label") || el.textContent.trim());
        if (id === "button_group")
          listen("change", "select, input[type=checkbox]", el => el.type === "checkbox" ? (el.checked ? "On" : "Off") : el.value);
        break;
      case "carousel":
        listen("slidechange", ".tf-carousel", (_, e) => e.detail.position);
        listen("change", 'input[name="saved-trails"]', input => (input.checked ? "Saved " : "Removed ") + input.value);
        break;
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
      case "calendar":
        listen("calendarchange", ".tf-calendar", (_, e) => e.detail.dates.join(" – ") || "Cleared");
        listen("change", "input[type=time]", el => el.value);
        break;
      case "select": case "combobox":
        listen("change", "select", el => [...el.selectedOptions].filter(o => o.value).map(o => o.textContent).join(", ") || "None");
        break;
      case "radio_group": case "slider":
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
        ["feedback_bar", "tool_approval", "copy_button", "suggestion", "checkpoint", "questionnaire"].includes(row.id))) {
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
        : row.lib === "patterns" ? `/patterns/${row.id}.html`
        : native && !row.block && !["tree", "terminal"].includes(row.lib)
          ? `/${row.lib}/docs/${row.id.replace(/^prompt_file_upload$/, "file_upload")}`
          : `${row.demo}?embed=1`;
    // Keep the server's iframe alive, including any early focus or interaction.
    const existing = panel.querySelector("iframe");
    const frame = existing || embed(
      panel,
      url,
      row.title + " preview",
      foundation ? "control" : row.image ? "app" : "demo",
    );
    if (existing) frame.onload = () => syncFrame(frame);
    if (row.lib === "grid" || row.lib === "calendar") {
      // Both native GET submissions and AJAX updates rebuild the query from the form.
      const keepEmbedded = event => event.formData.set("embed", "1");
      const bindForm = () => frame.contentDocument?.addEventListener("formdata", keepEmbedded);
      bindForm();
      frame.addEventListener("load", bindForm);
    }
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
    if (row.block) {
      const expand = document.createElement("button");
      expand.type = "button";
      expand.className = "block-expand";
      expand.textContent = "Full screen";
      const syncExpand = () => {
        const full = document.fullscreenElement === panel || panel.classList.contains("expanded-block");
        expand.textContent = full ? "Exit full screen" : "Full screen";
        expand.setAttribute("aria-pressed", String(full));
      };
      expand.onclick = async () => {
        if (document.fullscreenElement === panel) return document.exitFullscreen();
        if (!panel.classList.contains("expanded-block") && document.fullscreenEnabled) {
          try {
            await panel.requestFullscreen();
            return;
          } catch { /* Use the fixed preview when fullscreen is restricted. */ }
        }
        panel.classList.toggle("expanded-block");
        syncExpand();
      };
      panel.onfullscreenchange = syncExpand;
      panel.addEventListener("keydown", event => {
        if (event.key === "Escape") {
          panel.classList.remove("expanded-block");
          syncExpand();
        }
      });
      panel.prepend(expand);
      const used = document.createElement("nav");
      used.className = "see-also block-parts";
      used.setAttribute("aria-label", "Components used");
      used.innerHTML = "<span>Components used</span>";
      for (const key of ref.componentsUsed) {
        const part = byModule.get(key);
        const link = document.createElement("a");
        link.href = route(part) + "/preview";
        link.textContent = part.title;
        used.append(link);
      }
      panel.append(used);
    }
    if (native) {
      frame.dataset.native = row.lib;
      const picker = document.createElement("select");
      picker.setAttribute("aria-label", "Example");
      for (const [key, label] of ref.examples)
        picker.add(new Option(label, key));
      if (picker.length > 1) panel.prepend(picker);
      let resizeBlock;
      function focusExample() {
        const doc = frame.contentDocument;
        if (!doc) return;
        syncFrame(frame);
        const section = doc.getElementById(picker.value);
        if (!section) return;
        if (row.block || ["tree", "terminal"].includes(row.lib)) {
          for (const [id] of ref.examples) doc.getElementById(id).hidden = id !== picker.value;
          const resize = () => {
            if (section.offsetHeight) frame.style.height = Math.max(320, section.offsetHeight + 60) + "px";
          };
          resize();
          if (row.block) {
            resizeBlock?.disconnect();
            resizeBlock = new ResizeObserver(resize);
            resizeBlock.observe(section);
          }
          return;
        }
        if (foundation) {
          for (const example of doc.querySelectorAll("[data-example]")) {
            if (example !== section && !example.hidden) {
              for (const modal of example.querySelectorAll("dialog:modal")) modal.close();
              for (const toast of example.querySelectorAll(".tf-toast"))
                toast.dispatchEvent(new frame.contentWindow.Event("toasthide"));
              for (const menu of example.querySelectorAll(":popover-open")) menu.hidePopover();
            }
            example.hidden = example !== section;
          }
          if (["calendar", "select", "combobox", "alert_dialog", "context_menu", "menubar", "slider", "card",
               "dialog", "sheet", "sidebar", "popover", "breadcrumb", "table", "typography", "textarea", "accordion", "progress", "carousel"].includes(row.id))
            frame.style.height = Math.max(420, section.offsetHeight + 40) + "px";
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
    const log = () => {
      panel.querySelector(".preview-events")?.remove();
      previewLog(frame, row);
    };
    frame.addEventListener("load", log);
    if (existing && frame.contentDocument?.readyState === "complete" && frame.contentDocument.URL !== "about:blank") {
      frame.onload();
      log();
    }
    if (row.command) {
      const label = document.createElement("h2");
      label.textContent = "Installation";
      panel.append(label, copyable(row.command));
    }
  }
  const supportsBackdrop = row =>
    row.customized && ["dialog", "alert_dialog", "sheet"].includes(row.id);

  // Keep the installation instructions and the examples paired with each API.
  const foundationGuides = {
    accordion: {
      imports: "accordion::{accordion, accordion_content, accordion_item, accordion_trigger}",
      usage: "Set <code>open: true</code> on the item readers should see first. Give mutually exclusive items the same <code>name</code>. Leave it off to let readers compare answers side by side.",
      api: "The open flag on accordion_item defaults to false. Set name on each item to group related disclosures. Items sharing a nonempty name allow only one open panel. The accordion_trigger helper renders the summary and should come first.",
    },
    alert: {
      imports: "alert::{alert, alert_description, alert_title, AlertVariant}, button::{button, ButtonType, ButtonVariant}",
      usage: "Use a persistent notice for feedback that needs attention. The dismiss example announces a saved draft and returns focus to Save draft.",
      api: "The variant defaults to AlertVariant::Neutral. Use Destructive for errors. The alert_title and alert_description helpers accept child content and attributes. Set a live region explicitly for announcements. Use hidden=(true) in attrs to hide a notice until an action reveals it.",
      extra: "topcoat-blocks add button",
    },
    aspect_ratio: {
      imports: "aspect_ratio::aspect_ratio",
      usage: "Set the parent width and use object-cover to crop the image. Replace the demo URL and describe meaningful images. Use empty alt text for decoration.",
      api: "width and height default to 16 and 9. Both are positive ratio terms, with zero clamped to one. A 320px wide default frame is 180px tall.",
    },
    badge: {
      imports: "badge::{badge, badge_variants, BadgeVariant}, spinner::spinner",
      usage: "Pair a short status with a decorative icon. For navigation, apply the badge classes to an anchor with a real destination.",
      api: "The default variant is BadgeVariant::Primary. The badge_variants helper returns the classes for a given variant. Secondary, Outline and Destructive are alternatives to the default appearance.",
      extra: "topcoat-blocks add spinner",
    },
    breadcrumb: {
      imports: "breadcrumb::{breadcrumb, breadcrumb_ellipsis, breadcrumb_item, breadcrumb_link, breadcrumb_list, breadcrumb_page, breadcrumb_separator}, dropdown_menu::{dropdown_menu, dropdown_menu_content, dropdown_menu_item, dropdown_menu_trigger}",
      usage: "Mark the current page once. Collapse intermediate levels into a menu and keep decorative separators out of the accessible name.",
      api: "Pass href and an optional target to breadcrumb_link. breadcrumb_list groups items. Use breadcrumb_link for ancestors, breadcrumb_page for the current location and breadcrumb_ellipsis inside a named menu trigger. The example applies inert=(true) to the inactive page so its links stay out of the tab order.",
      extra: "topcoat-blocks add dropdown_menu",
    },
    collapsible: {
      imports: "collapsible::collapsible",
      usage: "Use the native summary to expand a section. When a second button controls it, listen for toggle so both controls stay in sync.",
      api: "The required title supplies the summary text. Pass open: true to start expanded. A nested checkbox has its own checked state. The native details element emits toggle when its state changes. Use attrs for an id and nest additional panels in the child content.",
    },
    dialog: {
      imports: "dialog::{dialog, dialog_content}",
      usage: "Call showModal() on a closed dialog. Focus the first editable field, keep actions visible during scrolling and restore focus to the opener on close.",
      api: "Set label to name the dialog or use aria-labelledby in attrs to reference a heading. The required open argument accepts a boolean or a runtime expression. Wrap the panel in dialog_content. Put autofocus=(true) on the control that should receive focus when the dialog opens. A form with method=dialog sets the dialog’s returnValue to the submit button’s value.",
    },
    direction: {
      imports: "direction::direction",
      usage: "Wrap related controls together. Set lang separately for pronunciation and check directional icons alongside text entry.",
      api: "rtl defaults to false. A nested direction with rtl set to false restores left-to-right order for codes inside a right-to-left section.",
    },
    kbd: {
      imports: "kbd::{kbd, kbd_group}, tooltip::{tooltip, tooltip_content}, input_group::{input_group, input_group_addon, InputGroupAlign}, input::{input, InputType}",
      usage: "Keep a readable action name next to the key hint. The slash shortcut skips editable fields so typing stays uninterrupted.",
      api: "kbd and kbd_group render key labels. Register shortcuts separately and set aria-keyshortcuts on the action. In the search example, hidden=(true) hides the input until the shortcut runs.",
      extra: "topcoat-blocks add tooltip input_group input",
    },
    label: {
      imports: "label::label, checkbox::checkbox",
      usage: "Click the label to focus a text field or toggle a checkbox. Keep the label next to its control or wrap the control directly.",
      api: "Set <code>for_id</code> to match the input’s <code>id</code>. A wrapping label associates its nested control without an id.",
      extra: "topcoat-blocks add checkbox",
    },
    pagination: {
      imports: "pagination::{pagination, pagination_content, pagination_item, pagination_link, pagination_next, pagination_previous}",
      usage: "Provide real page URLs in your app. The preview switches pages locally and removes href from unavailable arrows.",
      api: "pagination_link uses active to mark the current page. Set href on links and arrows. Set disabled: true at a boundary to omit the destination and mark the link unavailable.",
    },
    popover: {
      imports: "foundation_popover::{popover, popover_content, popover_trigger}, floating::FloatingAlign",
      usage: "Match the trigger target to the panel id. Focus the project name on open and use Escape to cancel changes.",
      api: "Set label on popover_content. Match the trigger’s target to the content’s id. The panel defaults to FloatingSide::Bottom and FloatingAlign::Center. Use Start or End to align an edge with the trigger. Put autofocus=(true) and required=(true) on the project input to focus it and require a value.",
    },
    progress: {
      imports: "progress::progress",
      usage: "Label the task, show the amount completed and omit value when the total is unknown. The interactive example advances in quarters.",
      api: "Use label for an accessible task name. The value is the completed amount out of max, which defaults to 100. An omitted value is indeterminate. Zero means work has yet to start.",
    },
    scroll_area: {
      imports: "scroll_area::scroll_area",
      usage: "Constrain the viewport and let its children exceed it along the intended axes. Focus the area and use arrow keys to scroll or Tab to leave.",
      api: "label names the focusable region. Use attrs to set width and height. Content dimensions determine which axes scroll.",
    },
    separator: {
      imports: "separator::{separator, SeparatorOrientation}",
      usage: "Separate groups of related actions. Hide purely decorative lines from assistive technology.",
      api: "SeparatorOrientation::Vertical needs a parent with height. The default horizontal line spans its container.",
    },
    sheet: {
      imports: "sheet::{sheet, sheet_content, SheetSide}",
      usage: "Open a panel from the edge closest to the action. Keep the close control above a scrollable body and name icon buttons.",
      api: "Pass label to name the sheet. The required open argument accepts a boolean or runtime expression. Use autofocus=(true) on the initial focus target inside the sheet. The side on sheet_content defaults to SheetSide::Right and also accepts Left, Top or Bottom.",
    },
    sidebar: {
      imports: "foundation_sidebar::{sidebar, sidebar_content, sidebar_menu, sidebar_menu_button, sidebar_menu_item, sidebar_menu_sub, sidebar_menu_sub_button, sidebar_menu_sub_item, sidebar_provider, sidebar_trigger, SidebarCollapsible}",
      usage: "Try Alt+B to toggle the navigation. Keep labels accessible in icon mode and restore focus after dismissing the mobile drawer.",
      api: "Use href on sidebar_menu_sub_button for nested destinations. The sidebar starts open on desktop and closed on mobile. The side defaults to Left. SidebarCollapsible defaults to Offcanvas and also accepts Icon or None. Pass drawer attributes through sheet_attrs. Set autofocus=(true) on the mobile close button to focus it when the drawer opens.",
    },
    skeleton: {
      imports: "skeleton::skeleton",
      usage: "Reserve the final layout while content loads. Replace the placeholders and clear aria-busy when the data arrives.",
      api: "Use attrs to set the size and corner radius of each skeleton. Hide decorative shapes and put the busy state on the containing region.",
    },
    spinner: {
      imports: "spinner::spinner, button::{button, ButtonType}, input_group::{input_group, input_group_addon, InputGroupAlign}, input::{input, InputType}, badge::{badge, BadgeVariant}",
      usage: "Use a single status message for loading. Hide the icon from assistive technology when the adjacent text already describes the work.",
      api: "The size defaults to Length::em(1.0) and the accessible label defaults to “Loading”. Use decorative: true when surrounding text announces the status. Pass loading: true to the button to prevent repeat submissions.",
      extra: "topcoat-blocks add button input_group input\ntopcoat ui add badge",
    },
    table: {
      imports: "table::{table, table_body, table_caption, table_cell, table_footer, table_head, table_header, table_row, TableScope}, badge::{badge, BadgeVariant}",
      extra: "topcoat ui add badge",
      usage: "Use a caption and column headers for readable data. On small screens, scroll the table inside its own region. For sorting or filtering, see Data Grid.",
      api: "Compose table_header, table_body and an optional table_footer with rows. Use label on a table without a caption. Set scope on header cells with TableScope::Row, Col, RowGroup or ColGroup. Use rowspan and colspan on table_cell to span multiple rows or columns.",
    },
    textarea: {
      imports: "textarea::textarea, field::{field, field_description, field_label}",
      usage: "Use <code>disabled: true</code> for archived notes and <code>required: true</code> for a message that cannot be empty. Connect instructions or validation errors with aria-describedby. Enter adds a line break. The submit button sends the full value to the local preview.",
      api: "The disabled and required flags default to false. Disabled fields are omitted from submission. Required fields need a value. Use name, rows, maxlength and placeholder to configure the field. Use readonly for selectable text that still submits. Set invalid to expose an error. Supply initial text as child content and read the live value from the form.",
      extra: "topcoat-blocks add field",
    },
    typography: {
      imports: "typography::typography",
      usage: "Wrap article content in a single reading column. Keep headings in order and allow wide tables and code samples to scroll within the text.",
      api: "typography styles its children. Use semantic headings, lists, blockquote, pre and table elements. Change the column width through attrs.",
    },
    alert_dialog: {
      imports: "alert_dialog::{alert_dialog, alert_dialog_actions, alert_dialog_media}, dialog::{dialog_content, dialog_description, dialog_header, dialog_title}",
      usage: "Open the dialog with showModal(). Use method=dialog actions and check returnValue on close. Only confirm should apply a destructive change. Reset the value before reopening.",
      api: "Pass label to name the alert dialog. The required open argument controls visibility. Set compact to true for a narrower panel. The alert_dialog_actions helper requires confirm text and defaults the cancel label to “Cancel”. Cancel receives initial focus. The buttons set returnValue to cancel or confirm.",
      install: "Includes Dialog. The examples simulate confirmation without changing data.",
    },
    avatar: {
      imports: "avatar::{avatar, avatar_count, avatar_fallback, avatar_group, avatar_image, avatar_status, AvatarSize}",
      usage: "Give the avatar one accessible name and leave its image alt empty when the wrapper already supplies it. The shared script hides unavailable images so the initials remain visible.",
      api: "Pass label to name the avatar as an image. Pass src and alt to avatar_image. AvatarSize defaults to Md and also accepts Sm and Lg. avatar_group takes a label and children. avatar_count describes the number of additional members. avatar_status takes a label and optional away flag.",
      install: "Replace the example photo with your own image.",
    },
    calendar: {
      imports: "calendar::{calendar, calendar_day, calendar_preset, CalendarMode}",
      usage: "Choose single, multiple or range selection. Pass ISO dates, use calendar_day for custom cells and calendar_preset for shortcuts relative to today.",
      api: "CalendarMode defaults to Single and also accepts Multiple and Range. Pass selected as comma-separated ISO dates. min, max, disabled_dates and disable_weekends also apply to presets. months accepts 1 or 2. week_start uses 0 for Sunday. time_zone takes an IANA zone for today and presets, falling back to local time. The start and optional end of calendar_preset are signed day offsets. Read event.detail.dates on calendarchange or use new FormData(form).getAll(name). Arrow keys move by day or week and Page Up or Down changes the month.",
    },
    card: {
      imports: "card::{card, card_action, card_content, card_description, card_footer, card_header, card_title}",
      usage: "Place card_action in the header beside the title and description. Put the main view in card_content and related controls in card_footer. Replace the image URL with your own asset.",
      api: "compact defaults to false. Set it to true for tighter padding and gaps. card_action accepts child content and attrs. Use a named button for an icon-only action.",
    },
    carousel: {
      imports: "carousel::carousel, badge::{badge, BadgeVariant}, toggle::{toggle, ToggleVariant}, progress::progress",
      usage: "Each article is one slide. The loop builds a trail card with an image, difficulty badge and bookmark toggle. Save a hike, move to the next slide and come back. The bookmark stays selected until you reload the page.",
      api: "vertical defaults to false, wrap to true and per_view to 1. Non-wrapping controls stop at the ends. slidechange bubbles with the current and previous zero-based indexes (index and previous), counts (visible and total) and a readable position. Inactive slides are inert.",
      install: "Use your own image paths. The trail guide uses Badge and Toggle. Mixed views uses Badge and Progress.",
      extra: "topcoat ui add badge\ntopcoat-blocks add toggle progress",
    },
    context_menu: {
      imports: "context_menu::{context_menu, menu_action, menu_group, menu_submenu}",
      usage: "Right-click, tap or press Shift+F10. Use the actions slice for plain labels or compose menu_action children for stable values, icons and state.",
      api: "menu_action accepts value, label, shortcut, disabled, destructive and optional icon content. Use checked: Some(false) for a checkbox or set radio_group for exclusive choices. menu_group names a section. menu_submenu nests actions. A shortcut such as Alt+S runs while the menu has focus. Listen for menuaction detail.value, action, menu and checked.",
    },
    menubar: {
      imports: "menubar::{menubar, menubar_menu}, context_menu::{menu_action, menu_group, menu_submenu}",
      usage: "Use the menus slice for simple commands. Compose menubar_menu with shared menu_action, menu_group and menu_submenu helpers for more control. Arrow keys navigate. Escape closes one level.",
      api: "menubar_menu takes a label and children. The included <a href='/components/foundations/context_menu/api'>Context Menu helpers</a> support icons, focused keyboard shortcuts, disabled, checked and radio_group. menuaction bubbles with detail.menu, action, value and checked.",
      install: "Includes the Context Menu helpers.",
    },
    empty: {
      imports: "empty::{empty, empty_actions, empty_header, empty_media}, avatar::{avatar, avatar_fallback}",
      usage: "Pass title and description for a simple notice. For a custom layout, order empty_media, empty_header and empty_actions inside empty.",
      api: "The empty helper renders nonempty title and description strings before its children. For a custom layout, empty_media, empty_header and empty_actions each accept attrs and child content.",
      install: "The team example also uses Avatar.", extra: "topcoat-blocks add avatar",
    },
    item: {
      imports: "item::{item, item_actions, item_content, item_group, item_media, ItemSize, ItemVariant}, avatar::{avatar, avatar_fallback}",
      usage: "Start with title and description or supply media, content and actions. Put the link inside item_content so the trailing button stays independently focusable.",
      api: "ItemSize accepts Sm, Md (default) and Lg. ItemVariant accepts Plain, Outline (default) and Muted. item_group stacks rows. item_media, item_content and item_actions accept child content and attrs.",
      install: "The media example also uses Avatar.", extra: "topcoat-blocks add avatar",
    },
    slider: {
      imports: "slider::{range_slider, slider}",
      usage: "Use slider for one value. Use range_slider with two names and starting values for an interval. Each thumb is independently focusable and submits its own value.",
      api: "range_slider takes names and values as pairs ordered lower then upper. Both sliders default to min 0, max 100 and step 1. The disabled and vertical flags default to false. The range clamps crossing thumbs. Use input for live updates and change for committed values.",
    },
    toast: {
      imports: "toast::{toast, toast_trigger, ToastKind}",
      usage: "Pass trigger and message together or target a separate region with toast_trigger. For async work, dispatch toastshow to update the same status region. Listen for toastaction to handle Undo.",
      api: "ToastKind defaults to Info and also supports Success, Error and Loading. duration_ms defaults to 5000. A duration of zero or the Loading kind keeps the toast open. Set action for a button. toastshow accepts detail.message, kind (lowercase), duration in milliseconds and action. toasthide dismisses it. toastdismiss reports detail.reason and toastaction reports detail.action.",
    },
  };

  // The catalog description names the component. Usage explains how to wire the example.
  const exampleNotes = {
    agent: {
      agent_run: "Pass the task labels to AgentRun::new in execution order. Handle agentrequest to start, pause or cancel work. Dispatch agentstate with state and count on the block. Listen for agentchange to track progress. The preview simulates progress without invoking tools or a model.",
    },
    auth: {
      auth_panel: "Handle authrequest to start sign-in and authlogout to end the session. Dispatch authstate with a display name after the server confirms the session. Disable preview mode in production and enforce permissions on the server.",
    },
    calendar: {
      date_range_picker: "The first click starts a range and the second completes it. Filter with picker.range, including both endpoints. Preserve start, end and compare when other filters submit a GET request.",
    },
    checkout: {
      checkout_review: "Pass the subtotal and delivery costs in US cents. Selecting “Confirm selection” emits checkoutpreview with the selected option’s index and the total in cents. The preview sends no order and takes no payment. Recalculate the total on your server before a real checkout.",
    },
    code: {
      code_editor: "Save event.detail.text from codechange under the current file name. To switch files, dispatch codeopen on the .tce element with the next file’s name and text in event.detail.",
    },
    dock: {
      dock_workspace: "Render each tab by its stable ID. When dockchange fires, save groups, active and split together from event.detail so you can restore the layout and selected tabs.",
    },
    drawer: {
      side_drawer: "Use the trigger to open details beside the current page. When the drawer closes, read event.detail on drawerchange to distinguish the action label from Dismissed.",
    },
    modal: {
      confirm_modal: "Give the confirmation button a specific action label. On modalchange, compare event.detail with that label before applying the change. Closing the dialog without confirming returns Dismissed.",
    },
    popover: {
      action_popover: "Place a short action next to its trigger. When the panel closes, popoverchange reports the action label or Dismissed in event.detail. Clicking outside closes the panel without running the action.",
    },
    pdf: {
      pdf_viewer: "Pass a title and a URL for an unencrypted PDF up to 25 MiB. Search uses embedded text. Select an annotation tool and click the page to mark it. Export creates a separate copy with flattened annotations.",
    },
    sheet: {
      spreadsheet: "Save event.detail.rows from sheetchange to preserve formulas when you reopen the sheet. The browser calculates values for cells A1 through Z500. CSV export contains the calculated values.",
    },
    slides: {
      slide_deck: "Give each slide a title, body and presenter note. Notes are included in the page and visible to anyone with access. Dispatch slidego with a zero-based index to navigate and listen for slidechange to track the current slide.",
    },
    terminal: {
      terminal_console: "Choose an interactive console for command history or pass command to show a collapsible run. Append output with terminalwrite and dispatch terminalexit with code and duration on completion.",
    },
    tree: {
      file_tree: "Give each node a stable ID and reference its parent folder by ID. Load file content on treeopen, save the node order on treechange and read checked IDs from treeselect. Pass changes to show file statuses and expandable patches.",
    },
    graph: {
      box_plot: "Pass the raw observations for each group. Use median labels to compare typical delivery times and keep outliers visible when investigating delays.",
      bullet_chart: "Give each row a name, actual result and target. Set the same maximum for all rows so their lengths are comparable.",
      calendar_heatmap: "Pass daily counts in order, starting with day one. Use zero for a quiet day. Set a shared maximum when comparing months.",
      candlestick_chart: "Create a Candle for each trading period in chronological order. Pass open, high, low and close in that order. The body shows the change and the wick shows the range.",
      histogram: "Pass individual measurements and choose bins in units that make sense for the data. Use cumulative percentages to see how many waits finish by a given time.",
      live_chart: "Start with the most recent readings. Replace the sample timer with TopcoatGraph.append(chart, label, value) from your event handler. Pause freezes the display while readings continue to arrive.",
      waterfall_chart: "Start with the opening balance. Pass positive amounts for income, negative amounts for costs and None to draw a subtotal from zero.",
      chart_controls: "Wrap a bar, line, area, composed chart or histogram. Drag the handles or use arrow keys to narrow the range. For linked tooltips, wrap both charts together and use identical categories in the same order.",
      chart_export: "Wrap one chart. Put chart_controls inside chart_export to download a selected range. Choose SVG for editable graphics, PNG for slides or CSV for a spreadsheet.",
      composed_chart: "Pair each series with one Mark in the same order. Show actual sales as bars and targets as a line. Use measures with the same units because all marks share one axis.",
      scatter_chart: "Use Point::new(x, y) for each observation. Group related points into a ScatterSeries. Enable bubbles and set Point::size to compare a third quantity by area.",
      radar_chart: "Choose at least three spokes and supply one value per category in clockwise order. Compare profiles using a consistent scale and category order.",
      radial_bar_chart: "Pass one named value per ring, starting with the outer ring. Set maximum to a shared goal, such as 100 for progress percentages.",
      funnel_chart: "List the stages in process order. Use conversion to show the share of initial visitors who reached each stage. Choose stepped for constant-width bars.",
      treemap: "Build groups with TreeNode::branch and terminal values with TreeNode::leaf. Compare rectangle areas for individual values or limit the depth to compare group totals.",
      sankey: "Supply one source, destination and positive amount per link. Reuse the same name to join flows at a node. Use distinct names for different stages and keep the graph acyclic.",
      sunburst_chart: "Pass the same TreeNode hierarchy as Treemap. Read from the center outward. Each sector divides its angle among its children according to their totals.",
      chart: "Name the figure and give it a height in pixels or a width-to-height ratio. Draw your marks as child content. Pass the same categories and series to chart once for screen readers.",
      chart_axis: "Use one layout for both axes and the grid. Pass its ticks to chart_value_axis and chart_grid. Use label_every to thin crowded category labels without dropping data.",
      chart_label: "Set show_labels on a finished chart to label every mark. For custom marks, place chart_label in a positioned plot and pass x and y as percentages.",
      chart_legend: "Use interactive_legend on a chart to let readers hide series. For a custom plot, match each item to a data-series attribute such as s0 or s1 in the same figure.",
      chart_plot: "List one Mark per series, in order. Bars and lines share category centers, colors, tooltips and a single value scale. Use the same units across series.",
      chart_reference: "Pass Reference values in the references list on a bar, line, area or mixed plot. Specify targets in the units of the value axis. Count categories from zero for dots and error intervals.",
      chart_tooltip: "Use value_format on a chart for consistent numbers. For a custom panel, connect chart_hit_bands and chart_tooltip to one hover signal and supply rows in series order.",
      bar_chart: "Use grouped bars to compare categories, stacked bars for totals, or percentage for shares. Add a goal with Reference::Line. Use horizontal bars for longer names.",
      line_chart: "Supply readings in category order. Use Curve::Step for values that stay constant until the next reading. Pass f64::NAN to break the line across missing readings.",
      area_chart: "Use stacked for cumulative totals or percentage for shares. To show a range, provide high and low readings as two series and set range to true.",
      pie_chart: "Create one PieSlice per part of the total. Use donut for center content, half for a semicircle, and slice_labels to customize text. Use active and exploded together to pull out one slice.",
    },
    prompt: {
      workflow_canvas: "Place steps and links inside a canvas. Give each step a stable ID and use the same IDs on the edges. Drag the background to pan and use Fit to bring every step back into view.",
      workflow_connection: "Add a connection to make ports appear on the steps. Select an output and then an input, or drag between them. Cancel a workflowconnect event to reject a proposed link.",
      workflow_controls: "Add controls to a canvas so readers can zoom, fit the diagram and lock editing. Omit the lock button when the surrounding app owns editing permissions.",
      workflow_edge: "Use an edge for an existing link. Set from and to to the node IDs and label the route when a step can lead to more than one outcome.",
      workflow_node: "Place each step inside a workflow canvas. Use the title for the operation and status for its current state. Add child content for details such as a progress indicator.",
      workflow_panel: "Place a legend, inspector or run summary in a corner of the canvas. The panel stays visible as the diagram moves.",
      workflow_toolbar: "Group related actions and handle workflowaction in your app. The examples update local status so you can try the controls without starting an agent.",
      audio_player: "Replace /media/bells.wav with your recording. Give the player a unique ID when linking it to a transcript.",
      transcription: "Set each cue’s start time in seconds. To enable playback, match the player ID to an audio element and replace /media/bells.wav with your recording.",
      mic_selector: "Supply a list of microphones or use the browser device list. The access button requests permission and releases the temporary stream after reading the device labels.",
      speech_input: "Try the sample without a microphone. Live dictation needs browser support and microphone permission. The browser may send audio to a recognition service. Keep the draft editable for manual input.",
      voice_selector: "Supply your own voices or list the browser’s speech synthesis voices. Use the locale filter to narrow the choices and preview a phrase before saving the selection.",
      open_in_chat: "Use trusted destinations and a prompt that’s safe to share in a URL. Handle the chatopen event to route the prompt to your own chat.",
      agent_terminal: "Pass the command and output from your runner. Append new chunks while the command is active. Set the exit code and elapsed time when it finishes.",
      file_changes: "List paths with their change labels and unified patches. Expand a row to inspect the diff or copy the patch.",
      web_preview: "Preview static markup with html or pass a trusted HTTPS page as url. The preview blocks scripts. Some websites restrict embedding.",
      sandbox: "Review generated HTML alongside the source and build logs. Run builds separately and pass the resulting markup or error into the panel.",
      schema_display: "Describe each field with a name, type, required flag and help text. Nest another schema for object properties.",
      package_info: "Supply package metadata from your project and include a copyable installation command when useful.",
      environment_variables: "Pass variable names with public display values. Use None for missing settings and Some(\"\") for configured secrets. Keep actual secrets on the server.",
      snippet: "Give the copy button a short command or configuration block. A visual shell prompt stays out of the copied text.",
      checkpoint: "Save the draft in your app before offering Restore. The example swaps local text. Confirm destructive changes and check ownership on the server before restoring a saved turn.",
      plan: "Supply the proposed steps in execution order. Replace their statuses as work finishes. The plan computes progress from the list so the count stays in sync.",
      questionnaire: "Ask a focused question before the next turn. Use a unique name per question and read the values with FormData.getAll(name). Send only answers the user confirms.",
      queue: "Pass the current queue from your application. Expand Completed to review finished items. A failed item stays in the remaining list until your app resolves it.",
      stack_trace: "Show a short error summary first. Supply frames in call order and remove secrets, private paths and customer data before rendering.",
      subagent: "Group events by worker ID. Give each subagent a short assignment and show its result below the supporting actions. Your app starts and monitors the work.",
      task: "Append trace_step children as your app receives task events. Update status and elapsed time from the same run. The log announces additions to assistive technology.",
      test_results: "Render one panel per suite. Pass structured cases from your test runner, keeping failure messages short and free of credentials. The component calculates totals.",
      trace: "Use one trace per operation. Show observable actions, timings and results that the reader can verify. Keep private model reasoning and sensitive logs out of the page.",
      artifact: "Give the preview a title and pass the content as children. Set open to true to show the document immediately.",
      attachment: "Place one attachment per file inside attachments. Supply a preview URL for thumbnails. If the chip is removable, handle the click through remove_attrs to update your file list too. In Send attachments, removing a chip also removes its file from the submission.",
      branch_picker: "Keep the selected answer number in your app. The example counts from one, then subtracts one to look up the text. Disable the previous or next button at each boundary with disabled: true.",
      chain_of_thought: "Group reader-facing progress updates into steps. Give each step a short trigger label and put supporting details in its content. Set default_open on the step readers should see first.",
      code_block: "Pass the original text as code and use language to label it. The copy button copies the original text, including line breaks.",
      context_meter: "Pass the tokens already used and the model’s context limit for the same conversation. Update both values when the user switches models. Use compact for a focusable breakdown and warn_at for a custom warning threshold.",
      conversation: "Give the conversation a bounded height so the message list can scroll. Append messages inside conversation_content. The list follows new messages while the reader is at the bottom. Use anchor_turn with conversation_turn for a question that stays near the top as the answer starts streaming.",
      diff: "Pass a unified diff as patch. Include the hunk header and preserve the leading plus and minus signs so added and removed lines are highlighted.",
      feedback_bar: "Handle the helpful, unhelpful and close actions separately. Save a vote against the relevant reply only when the reader chooses a rating.",
      image: "Pass an image URL as src or supply base64 data with its media_type. Describe the image in alt. If both sources are set, src takes precedence.",
      loader: "Show the loader while waiting for the first response. Choose one of the variants shown below and replace it when content arrives or the request fails.",
      markdown: "Pass Markdown text as source. The server renders the headings, lists, tables and fenced code blocks in the example.",
      message: "Set the role for each message and put its body in message_content. Add message_actions for controls that apply to that message.",
      message_edit: "Pass the original message as text. Track edits through input_attrs, save the draft on submit and use cancel_attrs to discard changes.",
      model_selector: "Supply native option elements and group models by provider with optgroup. Use effort_selector for a separate reasoning budget and offer only levels supported by the current model.",
      prompt_file_upload: "Wrap the composer in file_upload. Read the selected files on the input’s change event and handle uploads in your app. Set multiple to allow more than one attachment. Send attachments combines the picker with prompt_input and previews selected files as removable chips.",
      prompt_input: "Enter submits the form and Shift+Enter adds a line break. Set placeholder on prompt_input_textarea. Use readonly to keep a draft selectable and disabled to block interaction. Give icon buttons a label. In Send attachments, the form adds the selected files to FormData and shows a local receipt. Post the FormData to your upload endpoint in a real app. The combined composer sends model and effort with the draft. Set multipart for native file forms.",
      reasoning: "Use streaming while a public progress summary is updating. Set open: true to show the completed summary expanded when streaming finishes.",
      sources: "Pass the number of references as count and place a source with a title and URL inside sources_content for each reference. Use open: true to display the list immediately.",
      steps: "Use steps_trigger for the short summary and put the individual actions in the expandable section. Set default_open to show the list initially.",
      suggestion: "Set prompt to the full text of the suggestion. Read the button’s value on click to fill the draft or submit it. A shorter label can appear on the button.",
      system_message: "Choose the variant that matches the notice. Pass href to system_message_cta for a link, or attach a click handler to retry in place.",
      text_shimmer: "Wrap a short status label while work is in progress. Replace it with plain text or the result when the work finishes.",
      thinking_bar: "Show the bar while a response is pending. Set stop_label to offer an action and handle it through stop_attrs so your app can request an answer immediately.",
      token_usage: "Pass the total input tokens and generated output tokens for one reply. Cached tokens are already included in input, so don’t add them again.",
      tool_approval: "Describe the proposed action before it runs. Handle approval and rejection separately and wait for an explicit approval before starting the action. Disable the choices while saving. Switch to tool_call to display progress or a refusal.",
      tool_call: "Give each call a name and status. Set open: true to show the input and output immediately, for example when a call fails. Set StreamingInput while arguments arrive. Use AwaitingApproval, Approved or Denied to reflect the decision and Cancelled for interrupted work.",
    },
    select: {
      select: "Give the field a name and use stable option values. The browser submits the selected value under that name. Listen for change to respond immediately.",
      dropdown: "Use the arrow keys to navigate and Escape to close. Listen for dropdownaction on the menu or its parent and read the action ID from event.detail.",
      search_select: "Pass true to Choices::new for multiple selections. Read the selected labels from selectionchange. For remote results, handle selectsearch and dispatch selectoptions with the new options.",
    },
    foundations: {
      input: "Choose an InputType and pass name, placeholder, value and autocomplete directly. Use InputType::Password to mask a value. Keep a visible label or supply aria-label through attrs.",
      floating: "Floating supplies positioning options for panels. This example passes FloatingSide::Top to popover_content to open above its trigger. The browser can flip the panel if space is limited.",
      tabs: "Set hidden: true on inactive tabs_content panels. Match each tab’s aria-controls to its panel ID. Use the arrow keys, Home or End to select a panel and listen for tabchange. Set aria-orientation to vertical for Up and Down navigation.",
      dropdown_menu: "Match the trigger target to the menu ID. Use Up or Down to open the menu and move between actions. Escape closes the current menu and returns focus to its trigger.",
      tooltip: "Connect the trigger to the hint with aria-describedby. Keep the trigger’s own label meaningful when the hint is hidden. Escape dismisses the hint without moving focus.",
      hover_card: "Place a focusable link before hover_card_content. Hover over the link or focus it to show the card. Press Escape to close it.",
      navigation_menu: "Place navigation_menu_trigger and navigation_menu_content inside the same navigation_menu_item. Escape closes the panel and returns focus to its trigger.",
    },
  };

  function usageExamples(row, ref, panel) {
    if (ref.examples?.length > 1 && ref.usageExamples?.length && row.id !== "copy_button") {
      const first = document.createElement("h3");
      first.textContent = ref.examples[0][1];
      panel.append(first);
    }
    panel.append(copyable(ref.usage, "rust"));
    for (const [label, snippet, related] of ref.usageExamples || []) {
      const title = document.createElement("h3");
      title.textContent = label;
      panel.append(title);
      if (related?.length) {
        const note = document.createElement("p");
        note.append("This example also uses ");
        related.forEach((id, index) => {
          if (index) note.append(index === related.length - 1 ? " and " : ", ");
          const link = document.createElement("a");
          link.href = `/components/${row.lib}/${id}/usage`;
          link.textContent = human(id);
          note.append(link);
        });
        note.append(".");
        panel.append(note);
      }
      if (row.lib === "select")
        panel.insertAdjacentHTML("beforeend", "<p>For this example, also install <code>dropdown</code> and <code>search_select</code>. Load the shared Select script once.</p>");
      panel.append(copyable(snippet, "rust"));
    }
  }

  // Foundations snippets share one import block and sit inside an existing view!.
  function foundationImports(imports, usage) {
    const paths = imports.split(/, (?=\w+::)/);
    const lines = paths.map(path => {
      const statement = "use crate::components::" + path + ";";
      if (statement.length <= 100) return statement;
      return statement.replace(/\{(.+)\}/, (_, names) => {
        const rows = [];
        for (const name of names.split(", ")) {
          if (!rows.length || rows.at(-1).length + name.length > 94) rows.push("    " + name + ",");
          else rows[rows.length - 1] += " " + name + ",";
        }
        return "{\n" + rows.join("\n") + "\n}";
      });
    });
    const code = usage.replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*/g, "");
    const icons = [];
    if (/\bicon\s*\(/.test(code)) icons.push("icon");
    if (/\biconify_icon!/.test(code)) icons.push("iconify::iconify_icon");
    if (icons.length)
      lines.push("use topcoat::icon::" + (icons.length === 1 ? icons[0] : "{" + icons.join(", ") + "}") + ";");
    if (/\battributes!/.test(code)) lines.push("use topcoat::view::attributes;");
    return copyable(lines.join("\n"), "rust");
  }

  const chartTables = {
    chart: "The figure label becomes the table caption. Each category gets a row and each series gets a column. Leave series empty for a layout-only frame.",
    chart_axis: "Skipping axis labels leaves every category in the table.",
    chart_label: "Keep the full series on the chart even when only selected marks have visible labels.",
    chart_reference: "Reference lines annotate the plot. Include targets as a series if readers also need them in the table.",
    chart_tooltip: "Custom tooltip text does not change the table. Pass the underlying values to the chart for readers who cannot hover.",
    chart_legend: "Use the series names as legend labels so readers can match the legend to the table headers.",
    chart_controls: "The selected range determines which rows of the chart’s table are visible to screen readers.",
    chart_export: "CSV uses the chart’s existing table, including its column headings and the rows in the selected range.",
    live_chart: "Time labels and readings update together in the table as samples arrive. Pausing freezes the displayed rows.",
    pie_chart: "The table lists each slice by name and value. Use category_header and value_header to name its columns.",
    histogram: "The table reports the count in each interval, including empty bins.",
    box_plot: "The table summarizes the distribution for each group alongside its name.",
    bullet_chart: "Each row pairs the actual value with its target so readers can compare them directly.",
    calendar_heatmap: "Each plotted day has a row with its date and value, so readers don’t need to distinguish colors.",
    candlestick_chart: "The table reports open, high, low and close together for each period.",
    waterfall_chart: "The table pairs each step with its change or subtotal.",
    scatter_chart: "The table describes individual points so readers can compare coordinates without hovering.",
    radar_chart: "Each row identifies the series and spoke for its value.",
    radial_bar_chart: "The table pairs each ring’s name with its value.",
    funnel_chart: "The table follows the order of the stages in the funnel.",
    sankey: "The table includes flows between nodes and totals for the nodes.",
    treemap: "The table gives each plotted rectangle’s name and value independently of its area.",
    sunburst_chart: "The table lists the plotted segments and their values independently of the ring layout.",
  };

  function chartAccessibility(panel, id) {
    const note = chartTables[id] || "Each category gets a row and each series gets a column. Use category_header for the first heading and value_format for numeric cells.";
    const paragraph = document.createElement("p");
    paragraph.textContent = "Screen readers get a data table automatically. " + note;
    panel.append(paragraph);
  }

  function usage(row, ref, panel) {
    const heading = document.createElement("h2");
    heading.textContent = row.title + " in Rust";
    panel.append(heading);
    const note = exampleNotes[row.lib]?.[row.id] || ref.usageIntro;
    if (note) {
      const paragraph = document.createElement("p");
      paragraph.textContent = note;
      panel.append(paragraph);
    }
    if (row.block && row.lib !== "patterns") {
      const tip = document.createElement("p");
      tip.textContent = "Set title to customize the heading. Pass a child view for extra content below the block. The CLI installs its shared controls automatically.";
      panel.append(tip);
    }
    if (row.lib === "graph") chartAccessibility(panel, row.id);
    const guideInfo = row.lib === "foundations" && foundationGuides[row.id];
    const actionExamples = guideInfo || row.lib === "foundations" && ["calendar", "select", "combobox", "button", "button_group", "toggle", "toggle_group", "checkbox", "checkbox_group", "radio_group", "switch", "field"].includes(row.id);
    if (actionExamples) {
      const [guide, imports] = guideInfo ? [guideInfo.usage, guideInfo.imports] : {
        select: ['Use select for native options. Use custom_select with select_option for icons, groups and rich labels. Include <code>&lt;span data-value=""&gt;&lt;/span&gt;</code> inside a custom trigger for the selected label.', "foundation_select::{select, custom_select, select_trigger, select_option, select_group}"],
        combobox: ["Use select_option and select_group to build a searchable list. Set multiple to collect several values under one name. Only the Input Group example needs input_group.", "combobox::combobox, foundation_select::{select_group, select_option}, input_group::{input_group, input_group_addon, input_group_control, InputGroupAlign}"],
        button: [
          'Choose a variant and size, then pass text or an icon as children. Give icon-only buttons an <code>aria-label</code>. Use <code>button_type: ButtonType::Button</code> inside forms for actions, or <code>ButtonType::Submit</code> to submit. Use an anchor with <code>button_variants</code> for navigation.',
          "button::{button, button_variants, ButtonSize, ButtonType, ButtonVariant}, spinner::spinner",
        ],
        button_group: [
          'Give related actions a shared label. Set the size on each button. Place menu and popover triggers inside the group and their panels outside it. Nest groups to separate sets of actions. For persistent selections, use Toggle Group.',
          "button::{button, button_variants, ButtonSize, ButtonType, ButtonVariant}, button_group::{button_group, button_group_separator, button_group_text, ButtonGroupOrientation}, checkbox::checkbox, dropdown_menu::{dropdown_menu_content, dropdown_menu_item, dropdown_menu_trigger}, floating::FloatingAlign, foundation_popover::{popover_content, popover_trigger}, foundation_select::select, input::{input, InputType}, input_group::{input_group, input_group_addon, input_group_copy_button, InputGroupAlign}",
        ],
        checkbox: [
          'Set <code>checked: true</code> for an initial selection. Use <code>required: true</code> for consent. Give the input a label. Use <code>indeterminate: true</code> for a partial selection. Checkbox Group maintains the parent state automatically for lists and tables.',
          "checkbox::checkbox, checkbox_group::checkbox_group, field::{field, field_choice, field_content, field_description, field_error, field_label, FieldOrientation}",
        ],
        checkbox_group: [
          'Give each checkbox a distinct value. Pass a shared name to the group and read selections with <code>new FormData(form).getAll(name)</code>. Add an unnamed checkbox with <code>select_all: true</code> for a parent that reflects all enabled children.',
          "checkbox::checkbox, checkbox_group::checkbox_group, field::{field_choice, field_description}",
        ],
        radio_group: [
          'Use one name per group. Pass <code>value</code> and label content directly to each item. Set checked for the initial choice or disabled for unavailable items. For a choice card or an external label, pass the native value inside <code>attrs</code> instead. Group defaults and form reset use the shared script.',
          "radio_group::{radio_group, radio_group_item, RadioGroupOrientation}, field::{field_choice, field_description, field_error, field_legend, field_set}",
        ],
        switch: [
          'Use a switch for a setting that takes effect immediately. Pass <code>checked</code> for an initial on state and listen for <code>change</code> to read <code>event.target.checked</code>. Set value to control what a checked switch submits.',
          "switch::{switch, SwitchSize}, field::{field, field_choice, field_content, field_description, field_error, field_label, FieldOrientation}",
        ],
        field: [
          'Wrap one control and its text in <code>field_choice</code> for a clickable card. Use spans inside the label and link supporting text with <code>aria-describedby</code>.',
          "field::{field, field_choice, field_content, field_description, field_error, field_group, field_label, field_legend, field_separator, field_set, FieldOrientation}, input::{input, InputType}, checkbox::checkbox, radio_group::{radio_group, radio_group_item}, switch::switch, textarea::textarea, foundation_select::select, slider::slider, input_group::{input_group, input_group_addon, input_group_password_toggle, InputGroupAlign}",
        ],
        toggle: [
          'Use a toggle for an action that stays on until you switch it off. Add <code>checked</code> to start selected and listen for the native <code>change</code> event. Give an icon-only toggle an <code>aria-label</code>. The bookmark example uses <code>peer-checked:fill-current</code> to fill the icon when selected.',
          "toggle::{toggle, ToggleSize, ToggleVariant}",
        ],
        toggle_group: [
          'By default, only one toggle can be active. Set <code>required</code> to keep one selected or use <code>ToggleGroupMode::Multiple</code> for independent choices. Give the group a name and each toggle a distinct value. Mark initial selections with <code>checked</code>. Read <code>new FormData(form).getAll(name)</code> on submit or listen for <code>change</code> as in the font weight example.</p><p>Tab into the group, use the arrow keys to move focus, and press Space to change a selection. Home and End move to the first and last enabled items.',
          "toggle::{toggle, ToggleSize, ToggleVariant}, toggle_group::{toggle_group, ToggleGroupMode, ToggleGroupOrientation}",
        ],
      }[row.id];
      panel.insertAdjacentHTML("beforeend", "<p>" + guide + "</p><p>The examples share these imports. Place each example inside <code>view!</code>.</p>");
      panel.append(foundationImports(imports, ref.usage));
    }
    if (row.lib === "foundations" && row.id === "input")
      panel.append(foundationImports("input::{input, InputType}", ref.usage));
    if (row.lib === "foundations" && row.id === "field")
      panel.insertAdjacentHTML("beforeend",
        "<p>Choose one example below. Match each label’s <code>for_id</code> to the control’s <code>id</code> and link supporting text with <code>aria-describedby</code>. Responsive fields switch to a row when their <code>field_group</code> has enough space.</p>");
    if (row.lib === "foundations" && row.id === "input_group") {
      panel.insertAdjacentHTML("beforeend",
        "<p>Place the input or textarea first so keyboard users reach it before any actions. Use <code>InlineStart</code> and <code>InlineEnd</code> for the sides, or <code>BlockStart</code> and <code>BlockEnd</code> for rows above and below. Set <code>disabled</code> on the group to disable every control.</p><p>For password visibility, start with <code>type=&quot;password&quot;</code> and place <code>input_group_password_toggle()</code> in an end addon. Add <code>input_group_copy_button()</code> alongside it to copy the current value, even while masked. Clipboard access requires HTTPS or localhost.</p>");
      panel.append(foundationImports("input::{input, InputType}, input_group::{input_group, input_group_addon, input_group_button, input_group_control, input_group_copy_button, input_group_password_toggle, input_group_text, InputGroupAlign, InputGroupButtonSize}, kbd::kbd, spinner::spinner, textarea::textarea", ref.usage));
    }
    if (row.lib === "foundations" && row.id === "input_otp") {
      panel.insertAdjacentHTML("beforeend",
        "<p>Pass <code>required: false</code> for an optional code. The default is a required six-digit code. Set <code>pattern</code> to allow letters or a mix of letters and numbers. Use <code>group_size</code> to show separators. Pasting <code>123-456</code> into a six-digit field submits <code>123456</code>.</p>");
      panel.append(foundationImports("input_otp::{input_otp, OtpPattern}", ref.usage));
    }
    if (row.lib === "prompt" && row.id === "copy_button") {
      panel.insertAdjacentHTML("beforeend",
        "<p>Pass the value to <code>text</code> and name the action with <code>label</code>. After a successful copy, the icon shows a checkmark for two seconds. Clipboard access requires HTTPS or localhost.</p>");
      panel.append(copyable(`use crate::components::copy_button::copy_button;
use topcoat::view::view;

view! {
    copy_button(text: "https://example.com/invite", label: "Copy invite link")
}`, "rust"));
      panel.insertAdjacentHTML("beforeend",
        "<h2>Copy from an editable input</h2><p>Place <code>input_group_copy_button()</code> in an end addon to copy the current value, including edits. Load the Foundations stylesheet for the group.</p>");
      panel.append(copyable("topcoat-blocks add input input_group"));
      panel.append(copyable(`use crate::components::input::input;
use crate::components::input_group::{
    input_group, input_group_addon, input_group_copy_button, InputGroupAlign,
};
use topcoat::view::{attributes, view};

view! {
    input_group(
        label: "Share link",
        input(value: "https://example.com/share", attrs: attributes! { aria-label="Link" })
        input_group_addon(
            align: InputGroupAlign::InlineEnd,
            input_group_copy_button()
        )
    )
}`, "rust"));
      panel.insertAdjacentHTML("beforeend",
        "<h2>Copy a read-only link</h2><p>The preview uses a separate Copy Button and Input with the same link. When the app generates a new link, render both again with the updated value.</p>");
      panel.append(copyable("topcoat-blocks add input copy_button"));
      usageExamples(row, ref, panel);
      return;
    }
    if (row.lib === "foundations" && !ref.examples?.length) {
      const imports = {
        dropdown_menu: "dropdown_menu::{dropdown_menu, dropdown_menu_content, dropdown_menu_item, dropdown_menu_trigger}",
        floating: "floating::FloatingSide, foundation_popover::{popover, popover_content, popover_trigger}",
        hover_card: "hover_card::{hover_card, hover_card_content}",
        navigation_menu: "navigation_menu::{navigation_menu, navigation_menu_content, navigation_menu_item, navigation_menu_link, navigation_menu_list, navigation_menu_trigger, NavigationMenuLinkVariant}",
        tabs: "foundation_tabs::{tabs, tabs_content, tabs_list, tabs_trigger}",
        tooltip: "button::{button, ButtonSize, ButtonType, ButtonVariant}, floating::{FloatingAlign, FloatingSide}, tooltip::{tooltip, tooltip_content}",
      }[row.id];
      if (imports) panel.append(foundationImports(imports, ref.usage));
    }
    if (row.lib === "foundations" && ref.examples?.length) {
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
    } else if (ref.usage) usageExamples(row, ref, panel);
    if (row.lib === "grid") {
      panel.insertAdjacentHTML("beforeend", `<h2>Update the grid and totals together</h2>
        <p>Serve <code>crate::components::topcoat_grid::GRID_JS</code> as a deferred script. Wrap the grid and totals in a container with <code>data-grid-region</code> so filtering refreshes both. To resize a column, drag its header edge or focus the divider and press Left or Right.</p>
        <h2>Selection and CSV export</h2>
        <p>Use stable, public row IDs. The URL stores the selection across pages. Read <code>grid.selected</code> before rendering and check permissions again before acting on selected rows.</p>
        <p>Pass only authorized rows to the CSV handler. It exports visible columns for every matching row in sort order, regardless of pagination or selection.</p>`);
      panel.append(copyable("let csv = Grid::export_csv(TEAMS, &columns, &params);", "rust"));
    }
    if (row.lib === "graph" && ["chart_controls", "chart_export", "live_chart", "bar_chart", "area_chart", "composed_chart", "line_chart", "pie_chart"].includes(row.id))
      panel.insertAdjacentHTML("beforeend", "<h2>Chart interactions</h2><p>For examples using chart_controls, chart_export or live_chart, install the wrapper and the chart it contains. Serve <code>crate::components::chart::JS</code> as a deferred script once per page. After inserting new charts dynamically, call <code>TopcoatGraph.mount(document)</code>.</p>");
    if (row.lib === "calendar")
      panel.insertAdjacentHTML("beforeend", `<h2>Compare reporting periods</h2>
        <p>Supply today’s date in the user’s time zone. Both endpoints count toward the 366-day limit in this example. For February 24 through March 1, 2024, <code>dates.previous()</code> returns February 17 through 23, another seven days.</p>
        <p>Keep <code>start</code>, <code>end</code> and <code>compare</code> as hidden inputs in the report’s GET form so sorting and paging keep the date range.</p>`);
    if (row.lib === "foundations" && row.id === "input_group" && ref.assets?.javascript) {
      panel.insertAdjacentHTML("beforeend",
        "<h2>Example interactions</h2><p>These handlers format US phone numbers as you type and USD amounts on blur. The username check simulates a response. Try <code>admin</code> to see a taken name.</p>");
      panel.append(copyable(ref.assets.javascript, "js"));
    }
    if (row.lib === "foundations" && row.id === "field" && ref.assets?.javascript) {
      panel.insertAdjacentHTML("beforeend", "<h2>Website validation</h2>");
      panel.append(copyable(ref.assets.javascript, "js"));
    }
    if (guideInfo) {
      if (ref.assets?.demo) {
        panel.insertAdjacentHTML("beforeend", "<h2>Example interactions</h2><p>Run this script after the example markup loads.</p>");
        panel.append(copyable(ref.assets.demo, "js"));
      }
      if (["avatar", "sidebar"].includes(row.id)) panel.append(copyable(ref.assets.css, "css"));
      panel.insertAdjacentHTML("beforeend", "<h2>Installation</h2>");
      panel.append(copyable([row.command, guideInfo.extra].filter(Boolean).join("\n"), "sh"));
      if (guideInfo.install) panel.insertAdjacentHTML("beforeend", "<p>" + guideInfo.install + "</p>");
      if (["aspect_ratio", "collapsible", "direction", "scroll_area", "typography", "spinner"].includes(row.id))
        panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::CSS</code> once per page" +
          (row.id === "spinner" ? " for the Input Group example." : ".") + "</p>");
      if (["avatar", "calendar", "carousel", "context_menu", "empty", "item", "menubar", "slider", "toast", "breadcrumb", "kbd"].includes(row.id))
        panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::CSS</code> as a stylesheet and <code>crate::components::topcoat_foundations::JS</code> once as a deferred script.</p>");
      return;
    }
    if (row.lib === "foundations" && !row.builtin && !row.customized) {
      panel.insertAdjacentHTML("beforeend", "<h2>Installation</h2>");
      if (row.id === "toggle_group") {
        panel.append(copyable(row.command, "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>Toggle Group includes Toggle. Import the group from <code>toggle_group</code> to avoid the deprecated layout helper in <code>toggle</code>.</p>");
      } else if (row.id === "combobox") {
        panel.append(copyable(row.command, "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>Includes foundation_select. For the Input Group example also run <code>topcoat-blocks add input_group</code>.</p>");
      } else if (row.id === "checkbox_group") {
        panel.append(copyable(row.command, "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>Checkbox is included. For choice cards and descriptions also run <code>topcoat-blocks add field</code>.</p>");
      } else if (row.id === "button_group") {
        panel.append(copyable(row.command + " button", "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>For the mixed examples, add the controls you use.</p>");
        panel.append(copyable("topcoat-blocks add input input_group dropdown_menu foundation_select foundation_popover checkbox", "sh"));
      } else if (row.id === "input_group") {
        panel.insertAdjacentHTML("beforeend",
          "<p>The examples also use Input, Textarea, Kbd and Spinner. Install the controls you need.</p>");
        panel.append(copyable(row.command + " input textarea spinner\ntopcoat ui add kbd", "sh"));
      } else {
        panel.append(copyable(row.command, "sh"));
      }
      if (row.id === "input_group")
        panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::CSS</code> once per page. The copy and password buttons include their own click handlers.</p>");
      else
        panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::CSS</code> as a stylesheet and <code>crate::components::topcoat_foundations::JS</code> as a deferred script once per page.</p>");
      return;
    }
    if (row.builtin || row.customized) {
      panel.insertAdjacentHTML("beforeend", "<h2>Installation</h2>");
      if (row.lib === "foundations" && row.id === "select") {
        panel.append(copyable(row.command, "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>Load crate::components::topcoat_foundations::CSS and defer its JS for custom_select. The native select works without JavaScript.</p>");
        return;
      }
      if (["checkbox", "radio_group", "switch"].includes(row.id)) {
        panel.append(copyable(row.command, "sh"));
        panel.insertAdjacentHTML("beforeend", "<p>For descriptions, errors and cards, run <code>topcoat-blocks add field</code>.</p>");
        if (row.id === "checkbox")
          panel.insertAdjacentHTML("beforeend", "<p>For lists and tables, run <code>topcoat-blocks add checkbox_group</code>.</p>");
        if (row.id !== "switch")
          panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::JS</code> once as a deferred script for " + (row.id === "checkbox" ? "the indeterminate state." : "the group name, initial selection and required state.") + "</p>");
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
      if (["tabs", "dropdown_menu", "tooltip", "hover_card", "navigation_menu"].includes(row.id))
        panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_foundations::CSS</code> as a stylesheet and <code>crate::components::topcoat_foundations::JS</code> once as a deferred script.</p>");
      if (row.id === "floating") {
        panel.insertAdjacentHTML("beforeend", "<p>Installing Popover includes Floating. Import the positioning helper and the panel controls for this example.</p>");
        panel.append(copyable("topcoat-blocks add foundation_popover", "sh"));
      }
      if (row.id === "tooltip")
        panel.insertAdjacentHTML("beforeend", "<p>For the example buttons, run <code>topcoat-blocks add button</code>.</p>");
      if (row.id === "input")
        panel.insertAdjacentHTML("beforeend", "<p>For a reveal or copy button, see <a href='/components/foundations/input_group/usage'>Input Group usage</a>.</p>");
      panel.append(copyable(row.command));
      return;
    }
    panel.insertAdjacentHTML("beforeend", "<h2>Installation</h2>");
    panel.append(copyable(ref.install || [row.command, ...(ref.exampleBlocks || [])].join(" "), "sh"));
    if (row.lib === "select")
      panel.insertAdjacentHTML("beforeend", "<p>Load <code>crate::components::topcoat_select::CSS</code> once per page." +
        (row.id === "select" ? "" : " Load <code>crate::components::topcoat_select::JS</code> as a deferred script.") + "</p>");
    if (ref.setup) appendReferenceText(panel, ref.setup);
    if (row.lib === "pdf")
      panel.insertAdjacentHTML("beforeend", "<p>Serve <code>PDFJS</code>, <code>WORKER</code> and <code>WRITER</code> as JavaScript modules at <code>/pdf/reader.mjs</code>, <code>/pdf/worker.mjs</code> and <code>/pdf/writer.mjs</code>, respectively.</p>");
  }
  // Only inline code is supported in generated reference text.
  function appendReferenceText(panel, text) {
    const paragraph = document.createElement("p");
    for (const [index, part] of text.split("`").entries()) {
      if (index % 2) {
        const code = document.createElement("code");
        code.textContent = part;
        paragraph.append(code);
      } else paragraph.append(part);
    }
    panel.append(paragraph);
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
    "accordion foundation_tabs",
    "alert badge",
    "aspect_ratio image",
    "badge spinner",
    "breadcrumb dropdown_menu",
    "collapsible file_tree",
    "dialog foundation_popover",
    "direction navigation_menu",
    "kbd tooltip input_group",
    "label radio_group",
    "pagination button_group",
    "progress file_upload",
    "scroll_area code_block",
    "separator dropdown_menu",
    "sheet navigation_menu",
    "foundation_sidebar file_tree",
    "skeleton table",
    "table dropdown_menu",
    "textarea field",
    "typography markdown_reader",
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
    "foundation_select select search_select combobox",
    "combobox input_group",
    "foundation_select field",
    "calendar date_picker date_range_picker",
    "select dropdown",
    "dropdown dropdown_menu",
    "date_picker date_range_picker",
    "date_range_picker filter_builder",
    "form_wizard onboarding_checklist",
    "auth_panel settings_panel",
    "settings_panel onboarding_checklist",
    "slider progress",
    "slider field",
    "calendar field",
    "alert_dialog sheet",
    "avatar hover_card",
    "card aspect_ratio",
    "carousel card",
    "context_menu command_palette",
    "menubar kbd",
    "empty file_upload",
    "item button_group",
    "toast spinner",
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
    "login_form auth_panel registration_form input_otp",
    "registration_form auth_panel login_form input_otp",
    "analytics_dashboard metric_strip bar_chart print_report",
    "chat_workspace conversation message prompt_input suggestion",
    "ai_workflow_builder workflow_canvas workflow_node workflow_edge workflow_connection workflow_controls",
    "order_checkout checkout_review shopping_cart plan_picker",
    "account_settings settings_panel login_form registration_form",
    "app_navigation side_nav breadcrumb tab_group",
    "task_planner onboarding_checklist checkbox input",
    "auth_panel onboarding_checklist settings_panel",
    "auth_panel input_otp",
    "onboarding_checklist progress checkbox",
    "settings_panel field switch",
    "plan_picker radio_group shopping_cart",
    "checkout_review shopping_cart select",
    "message_inbox comment_thread notification_center",
    "activity_feed comment_thread reaction_bar",
    "decision_log reasoning agent_run",
    "artifact_viewer artifact code_diff",
    "metric_strip spark_line print_report",
    "print_report data_grid",
    "side_nav foundation_sidebar navigation_menu",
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

    "composed_chart chart_plot bar_chart line_chart area_chart chart_reference",
    "scatter_chart chart_axis line_chart chart_tooltip",
    "radar_chart radial_bar_chart pie_chart",
    "radial_bar_chart radial_gauge",
    "treemap sunburst_chart pie_chart",
    "sankey funnel_chart bar_chart",
    "sankey treemap sunburst_chart",
    "box_plot histogram scatter_chart",
    "bullet_chart radial_bar_chart bar_chart",
    "waterfall_chart bar_chart composed_chart",
    "candlestick_chart line_chart",
    "calendar_heatmap heat_map date_range_picker",
    "chart_controls chart_export live_chart chart_plot",
    "chart_controls line_chart bar_chart area_chart composed_chart histogram",
    "chart_export pie_chart area_chart",
    "live_chart line_chart spark_line",
    "chart chart_axis chart_legend chart_tooltip",
    "chart_plot chart_label chart_reference chart_axis chart_legend chart_tooltip chart",
    "bar_chart line_chart area_chart chart_plot chart_reference chart_label",
    "pie_chart chart chart_legend chart_tooltip",
    "chart_label chart_reference chart_axis",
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
    "checkpoint conversation branch_picker",
    "trace task subagent",
    "trace steps tool_call",
    "subagent agent_run tool_call",
    "plan queue task",
    "queue agent_run",
    "test_results stack_trace terminal_console",
    "stack_trace tool_call",
    "test_results task",
    "questionnaire prompt_input suggestion",
    "conversation message system_message",
    "message message_edit branch_picker",
    "conversation prompt_input",
    "prompt_input suggestion model_selector",
    "prompt_input attachment prompt_file_upload",
    "attachment prompt_file_upload image",
    "artifact artifact_viewer",
    "loader text_shimmer thinking_bar",
    "thinking_bar reasoning",
    "reasoning chain_of_thought steps",
    "steps agent_run decision_log",
    "tool_call tool_approval agent_run",
    "workflow_canvas workflow_node workflow_edge",
    "workflow_canvas workflow_connection workflow_controls",
    "workflow_canvas workflow_panel workflow_toolbar",
    "workflow_edge workflow_connection workflow_node",
    "workflow_controls workflow_toolbar",
    "workflow_panel workflow_node",
    "workflow_canvas flow_canvas",
    "audio_player transcription voice_selector",
    "speech_input mic_selector prompt_input",
    "speech_input transcription voice_selector",
    "open_in_chat conversation copy_button",
    "open_in_chat prompt_input message",
    "tool_call agent_terminal tool_approval",
    "conversation context_meter prompt_input",
    "agent_terminal terminal_console test_results",
    "file_tree file_changes diff",
    "file_changes agent_run",
    "web_preview sandbox artifact",
    "sandbox agent_terminal",
    "schema_display json_inspector tool_call",
    "package_info snippet copy_button",
    "environment_variables settings_panel package_info",
    "snippet code_block",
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
      if (root.dataset.initialPath !== path + "/" + tab || !reader.querySelector("[data-initial]"))
        reader.innerHTML = `<div class="byline"><a href="${galleryLink(row.group)}">${groupsByName.get(row.group)}</a> / ${row.builtin ? "Topcoat UI" : row.image ? "Starter app" : "Topcoat Blocks"}</div>
        <p class="description"></p>
        <div class="view-tabs">${tabs.map((t) => `<a href="${path}/${t}">${t === "api" ? "API" : human(t)}</a>`).join("")}
        </div>
        <div class="panels"></div>`;
      reader.querySelector(".byline").append(star(row));
      const siblings = related.get(row);
      if (siblings?.size) {
        const links = [...siblings].map(other =>
          `<a href="${route(other)}/preview">${relatedLabels[other.module] || other.title}</a>`);
        reader.querySelector(".panels").insertAdjacentHTML("afterend",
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
    const initial = reader.querySelector(`[data-view="${tab}"]`);
    if (initial && !initial.hasAttribute("data-initial")) return;
    const panel = initial || document.createElement("div");
    if (initial) {
      initial.removeAttribute("data-initial");
      if (tab === "preview") {
        const examples = JSON.parse(panel.querySelector("iframe").dataset.examples);
        panel.querySelector("[data-install]").remove();
        preview(row, { examples, componentsUsed: JSON.parse(panel.querySelector("iframe").dataset.components) }, panel);
        return;
      }
    } else {
      panel.className = "prose";
      panel.dataset.view = tab;
      panel.textContent = "Loading…";
      reader.querySelector(".panels").append(panel);
    }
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
        document.querySelector('meta[name="description"]').content = ref.description;
      }
      if (tab !== "source") panel.replaceChildren();
      if (tab === "preview") preview(row, ref, panel);
      if (tab === "usage") usage(row, ref, panel);
      if (tab === "api") {
        panel.innerHTML = "<h2>Public Rust functions</h2>";
        if (ref.apiNote) appendReferenceText(panel, ref.apiNote);
        if (row.block && row.lib !== "patterns") {
      const tip = document.createElement("p");
      tip.textContent = "Set title to customize the heading. Pass a child view for extra content below the block. The CLI installs its shared controls automatically.";
      panel.append(tip);
    }
    if (row.lib === "graph") chartAccessibility(panel, row.id);
        if (row.lib === "foundations") {
          if (foundationGuides[row.id])
            panel.insertAdjacentHTML("beforeend", "<p>" + foundationGuides[row.id].api + "</p>");
          const guide = {
            select: "custom_select supports selected, placeholder, clearable, required, disabled, invalid and align_item. Each select_option has a value and a label. Group options with select_group. Arrow keys move through enabled choices, Enter selects and Escape closes. Listen for change on the underlying select.",
            combobox: "auto_highlight and clearable default to true. Set multiple for tags or inline to keep results visible. Filtering matches labels and keywords. Use arrows and Enter to choose a result. Escape closes the popup. Read the underlying select on change or use new FormData(form).getAll(name) for multiple values.",
            checkbox: 'The checkbox accepts name, value, checked, required, disabled and invalid directly. Set select_all on the parent checkbox in a group. <code>indeterminate</code> defaults to false. The script sets the DOM property on load and reset. The mixed mark is visual and does not change the submitted checked value.',
            checkbox_group: '<code>label</code> names the fieldset. An optional <code>name</code> applies to its children. Set <code>min</code> for form validation and <code>max</code> to cap selections. Both default to zero (no limit). The <code>select_all: true</code> checkbox counts enabled items only, selects up to the cap and clears the selection on the next click. The parent is never submitted. Set <code>disabled: true</code> to disable the entire group.',
            radio_group: 'Use invalid on the group or an individual item. Set checked or disabled on radio_group_item for its initial state. <code>name</code> groups the native radios. Supply <code>label</code> or aria-labelledby. <code>default_value</code> matches an item value. <code>disabled</code> and <code>required</code> default to false. <code>RadioGroupOrientation</code> supports Vertical (default) and Horizontal. <code>spacing</code> defaults to 3 in quarter-rem units. Pass a nonempty <code>value</code> to create an inline label around the item and its children. Without it, the item renders the original standalone control.',
            switch: '<code>SwitchSize</code> supports Sm, Md (default) and Lg. Pass name, value, checked, disabled, required and invalid directly. The input has <code>role="switch"</code>. Use a class on the wrapper to customize <code>--primary</code> for the on color.',
            field: '<code>FieldOrientation</code> defaults to Vertical. Use for_id on field_label to target a control. Set invalid on field for error styling and on the control for accessibility. Horizontal places the label beside the control. Responsive switches to a row when the surrounding <code>field_group</code> has enough space. <code>field_choice</code> renders a label around one control and its text. It reflects checked, disabled, focus and invalid states. Pass extra label attributes through <code>attrs</code>. Avoid nesting other labels or buttons inside it.',
          }[row.id];
          if (guide && ["select", "combobox"].includes(row.id)) panel.insertAdjacentHTML("beforeend", "<p>" + guide + "</p>");
          else if (guide) panel.insertAdjacentHTML("beforeend", "<p>" + guide + "</p><p>Set <code>invalid: true</code> on an invalid control and connect its error message with <code>aria-describedby</code>.</p>");
        }
        if (row.lib === "foundations" && row.id === "button")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>ButtonVariant</code> defaults to <code>Primary</code>. Other styles are Secondary, Outline, Ghost, Destructive and Link.</p>' +
            '<p><code>ButtonSize</code> supports Xs, Sm, Md (default), Lg, IconXs, IconSm, Icon and IconLg. The square sizes match the four text heights.</p>' +
            '<p><code>child</code> holds the label and icons. Mark icons with <code>data-icon="inline-start"</code> or <code>data-icon="inline-end"</code> for direction-aware padding. Set <code>button_type</code> to ButtonType::Button, Submit or Reset. Omit it to keep native form behavior. Set disabled to block interaction. The loading flag disables the button and sets aria-busy. Supply the progress label or spinner as a child. Add <code>style="border-radius:9999px"</code> for a pill.</p>' +
            '<p><code>button_variants(variant, size)</code> returns the same classes for links and other controls. Link changes appearance only.</p>');
        if (row.lib === "foundations" && row.id === "button_group")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>label</code> names the group. <code>orientation</code> accepts <code>ButtonGroupOrientation::Horizontal</code> (default) or <code>Vertical</code>. Pass <code>dir="rtl"</code> through <code>attrs</code> or inherit direction.</p>' +
            '<p>Direct children share edges. Each control owns its size, disabled state and events. <code>button_group_text</code> wraps a label or value. <code>button_group_separator</code> draws a decorative divider across the group. Nested groups keep their own corners.</p>');
        if (row.lib === "foundations" && row.id === "toggle")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>ToggleVariant</code> supports <code>Default</code> and <code>Outline</code>. <code>ToggleSize</code> supports Sm, Md (default) and Lg. Pass text, icons or both as children.</p>' +
            '<p><code>ToggleKind::Independent</code> (default) uses a checkbox. <code>Exclusive</code> uses a radio input with a shared name. Use independent children inside Toggle Group.</p>' +
            '<p>Pass name, value, checked and disabled directly. Keep aria-label in <code>attrs</code>. The class attribute styles the label. Set <code>--primary</code> and <code>--primary-foreground</code> there to customize the selected colors. Direct children can use <code>peer-checked:</code> styles.</p>' +
            '<p><code>toggle::toggle_group</code> is deprecated. Use <a href="/components/foundations/toggle_group/api">Toggle Group</a> for managed selection.</p>');
        if (row.lib === "foundations" && row.id === "toggle_group")
          panel.insertAdjacentHTML("beforeend",
            '<p><code>label</code> names the fieldset. <code>ToggleGroupMode::Single</code> (default) permits one checked option. <code>Multiple</code> allows several. Set <code>required: true</code> to prevent clearing the last selection and reject empty submissions.</p>' +
            '<p><code>variant: ToggleVariant::Outline</code> outlines all items. Default preserves individual borders. Set <code>size</code> to ToggleSize::Sm, Md or Lg to override the child sizes. <code>spacing</code> defaults to 2 in quarter-rem units. Zero joins adjacent borders.</p>' +
            '<p><code>ToggleGroupOrientation</code> supports Horizontal (default) and Vertical. The older <code>vertical: true</code> still forces vertical layout. Arrow keys follow the axis and text direction, skip disabled items and wrap unless <code>loop_focus: false</code>.</p>' +
            '<p>The group name applies to every child toggle when the shared script initializes. Set <code>disabled: true</code> on the group to disable every input or pass disabled to a single toggle. Both disabled and required default to false. The shared script manages selection and keyboard focus.</p>');
        if (row.lib === "foundations" && row.id === "input_group")
          panel.insertAdjacentHTML("beforeend",
            "<p>The required <code>label</code> names the fieldset. Set <code>disabled: true</code> to disable the control and all addon buttons together.</p><p><code>InputGroupAlign</code> supports <code>InlineStart</code> (default), <code>InlineEnd</code>, <code>BlockStart</code> and <code>BlockEnd</code>.</p>" +
            "<p><code>InputGroupButtonSize</code> supports <code>Xs</code>, <code>Sm</code> (default), <code>IconXs</code> and <code>IconSm</code>. Buttons default to <code>type=button</code>. Give icon buttons an accessible name with <code>aria-label</code>.</p>" +
            "<p>Use <code>input_group_text</code> inside an addon for prefixes and suffixes. Wrap a custom editor in <code>input_group_control</code> to receive focus when a passive addon is clicked.</p>" +
            "<p><code>input_group_password_toggle()</code> switches a password input between masked and visible. <code>input_group_copy_button()</code> copies the current input or textarea value, including read-only text. Both take optional button attributes through <code>attrs</code> and act only on their own group. Clipboard access requires HTTPS or localhost.</p>");
        if (row.lib === "foundations" && row.id === "input_otp")
          panel.insertAdjacentHTML("beforeend",
            "<p>The required <code>name</code> identifies the submitted code and <code>label</code> names the input. Set placeholder and value directly. The code is required by default. Pass required: false for optional codes. Use disabled to prevent editing and invalid to mark a rejected code. Separators are excluded from the value.</p><p><code>digits</code> sets the length from 1 to 12 characters and defaults to 6. Set <code>group_size</code> to 0 for no grouping or 3 for groups of three. The default separator is an en dash (–).</p><p><code>OtpPattern::Digits</code> accepts 0–9 and uses a numeric keyboard. <code>OtpPattern::Letters</code> accepts A–Z and a–z. <code>OtpPattern::Alphanumeric</code> accepts both letters and digits. Letter case is preserved.</p>");
        if (row.lib === "foundations" && row.id === "slider")
          panel.insertAdjacentHTML("beforeend",
            "<p><code>show_labels</code> defaults to <code>false</code>. Set it to <code>true</code> to show a scale starting at <code>min</code>.</p>" +
            "<p><code>label_step</code> sets the distance between labels. If omitted or zero, it uses <code>step</code>. Only <code>step</code> controls how far the thumb moves. The scale skips intermediate labels when they would overlap.</p>");
        if (row.lib === "foundations" && row.id === "input")
          panel.insertAdjacentHTML("beforeend",
            "<p>Use <code>attrs</code> for additional attributes and event handlers. The default type is text. Set <code>input_type</code> to InputType::Email, Password, Number, Search, Date, File or another native input type. Use name and value for form data, placeholder and autocomplete for hints, and disabled, readonly, required and invalid for state. Add actions with <a href='/components/foundations/input_group/api'>Input Group</a>.</p>");
        if (supportsBackdrop(row))
          panel.insertAdjacentHTML(
            "beforeend",
            `<p><code>close_on_backdrop</code> defaults to <code>false</code>. Set it to <code>true</code> to dismiss the modal with an outside click or tap.</p>`,
          );
        const defaults = ref.api.some(fn => fn.includes("#[default"));
        const context = ref.api.some(fn => fn.includes("cx: &Cx"));
        if (context || defaults) {
          const help = document.createElement("p");
          help.className = "api-signature-help";
          if (context) help.innerHTML = "<code>view!</code> supplies <code>cx</code> for component calls.";
          if (defaults) help.insertAdjacentHTML("beforeend", " Arguments marked <code>#[default]</code> or <code>#[default(…)]</code> are optional.");
          panel.append(help);
        }
        for (const fn of ref.api) panel.append(copyable(fn, "rust"));
      }
      if (tab === "source") {
        if (row.image) embed(panel, row.code, "Template source", "guide");
        else {
          const assets = ref.sharedAssets
            ? await read('/modules/' + row.lib + '/_assets.json')
            : ref.assets;
          panel.replaceChildren();
          showSource(panel, { rust: ref.source, ...assets });
        }
      }
    } catch (error) {
      if (!initial) panel.textContent = "This reference couldn’t load. ";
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
    if (location.pathname === "/category/foundations" &&
        entries.some(row => row.lib === "foundations" && row.id === fragment))
      history.replaceState(history.state, "", "/components/foundations/" + fragment + "/preview");
    if (/^(home|components|blocks|category|templates|docs)(\/|$)/.test(fragment)) {
      const path = fragment === "home" ? "/" : fragment === "docs" ? "/docs/start" : "/" + fragment;
      history.replaceState(history.state, "", path);
    }
    if (/^\/(?:templates|category\/templates|docs\/templates)(?:\/|$)/.test(location.pathname))
      history.replaceState(history.state, "", "/components");
    const canonicalRoute = canonicalPath(location.pathname);
    if (canonicalRoute !== location.pathname)
      history.replaceState(history.state, "", canonicalRoute + location.search + location.hash);
    const [page, lib, id, tab] = location.pathname.slice(1).split("/");
    setup.forEach((panel) => (panel.open = false));
    const row =
      page === "templates"
        ? templates.find((x) => x.id === lib)
        : page === "components" || page === "blocks"
          ? entries.find((x) => x.lib === lib && x.id === id)
          : null;
    const guide = page === "docs";
    const target = document.getElementById(location.hash.slice(1));
    if (!target && !document.getElementById("prompt") && page === "" && ["examples", "grid", "prompt"].includes(fragment)) {
      location.reload();
      return;
    }
    const legacy = target?.closest("#examples,#grid,#prompt");
    root.parentElement.classList.toggle("legacy", !!legacy);
    if (legacy) requestAnimationFrame(() => target.scrollIntoView());
    const inReader = !!row || guide;

    reader.hidden = !inReader;
    results.hidden = inReader;
    root.classList.toggle("reading", inReader);
    sidebar.classList.toggle("guides", guide);
    const nav = page === "blocks" || (page === "category" && blockGroups.includes(lib)) ? "blocks" : guide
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
      row?.group || (page === "blocks" && "blocks") ||
      (page === "category" && groupsByName.has(lib)
        ? lib
        : page === "templates"
          ? "templates"
          : "all");
    root.classList.toggle("block-directory", inBlocks());
    const noun = inBlocks() ? "blocks" : "components";
    find.setAttribute("aria-label", "Search " + noun);
    sidebar.setAttribute("aria-label", "Filter " + noun);
    root.querySelector("#no-match button").textContent = "Show all " + noun;
    outline(category, row);
    if (inReader) {
      moreCards?.disconnect();
      revealCards?.disconnect();
      cards.replaceChildren();
    }
    if (!row) {
      if (!guide) reader.replaceChildren();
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
    const activeTab = row && reader.querySelector('.view-tabs [aria-current="page"]');
    const suffix = row ? " · " + groupsByName.get(row.group) + " · " + activeTab.textContent : guide ? " · Docs" : "";
    document.title = title.textContent + suffix + " · Topcoat Blocks";
    const canonical = activeTab?.pathname || location.pathname;
    document.querySelector('link[rel="canonical"]').href = "https://topcoat-blocks.dev" + canonical;
    if (!row) document.querySelector('meta[name="description"]').content = guide
      ? title.textContent + " for Topcoat Blocks and the Rust CLI."
      : "Browse " + title.textContent + " and explore Rust examples for Topcoat.";
    if (
      ["", "components", "blocks", "templates", "docs", "category", "home"].includes(page)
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
    if (!/^\/(?:$|(?:components|blocks|templates|category)(?:\/|$)|docs\/.)/.test(link.pathname)) return;
    event.preventDefault();
    navigate(link.pathname);
  });
  window.addEventListener("popstate", showPage);
  window.addEventListener("hashchange", showPage);
  showPage();
})();
