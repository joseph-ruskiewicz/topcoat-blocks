# Topcoat Blocks

Build [Topcoat](https://github.com/tokio-rs/topcoat) apps with **184 editable Rust components and 25 blocks across 67 libraries**. Explore [12 app templates](#template-demos), try the [library demos](#library-demos) or [browse the guides](https://topcoat-blocks.dev/docs).

## Quick start

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) once, then add a sortable table and a bar chart inside a Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add data_grid bar_chart
```

The CLI copies editable source into `src/components/`. Commit those files and `topcoat-blocks.json` with your app. Run `topcoat-blocks list` to find more components or [build an install command](https://topcoat-blocks.dev/topcoat-blocks).

## Components and blocks

Browse [Components](https://topcoat-blocks.dev/components) for individual controls and
[Blocks](https://topcoat-blocks.dev/blocks) for assembled interfaces. Each block
includes three previews, its Rust source and links to the controls it uses.
Install a block by its existing name, for example `topcoat-blocks add checkout_review`.
The CLI includes the required controls.

The agent run block now sends `agentrequest` for actions and expects `agentstate`
updates from the application. Only the catalog preview simulates progress.

## Template demos

Open a preview to try the live app, or follow **Source** to its code and setup guide. The [template gallery](https://topcoat-blocks.dev/templates) also offers ZIP downloads.

| Template | Live demo |
| --- | --- |
| [<img src="static/sales-dashboard.jpg" alt="Sales dashboard preview" width="240">](https://topcoat-blocks.dev/dashboard) | **[Sales dashboard](https://topcoat-blocks.dev/dashboard)**<br>Compare sales periods, drill into channel totals and model new targets.<br>[Source](templates/sales-dashboard) |
| [<img src="static/studio-ide.jpg" alt="Studio IDE preview" width="240">](https://topcoat-blocks.dev/ide) | **[Studio IDE](https://topcoat-blocks.dev/ide)**<br>Edit Rust files, review diffs and try a simulated terminal.<br>[Source](templates/studio-ide) |
| [<img src="static/team-workspace.jpg" alt="Team workspace preview" width="240">](https://topcoat-blocks.dev/workspace) | **[Team workspace](https://topcoat-blocks.dev/workspace)**<br>Share a temporary project board, move cards and discuss tasks with teammates.<br>[Source](templates/team-workspace) |
| [<img src="static/document-review.jpg" alt="Document review preview" width="240">](https://topcoat-blocks.dev/review) | **[Document review](https://topcoat-blocks.dev/review)**<br>Annotate a PDF, crop an image and place a signature.<br>[Source](templates/document-review) |
| [<img src="static/publishing-desk.jpg" alt="Publishing desk preview" width="240">](https://topcoat-blocks.dev/publishing-desk) | **[Publishing desk](https://topcoat-blocks.dev/publishing-desk)**<br>Read an article, present its slides and sketch a visual for a slide.<br>[Source](templates/publishing-desk) |
| [<img src="static/brand-studio.jpg" alt="Brand studio preview" width="240">](https://topcoat-blocks.dev/brand-studio) | **[Brand studio](https://topcoat-blocks.dev/brand-studio)**<br>Choose a typeface and palette, preview a theme and export CSS or JSON.<br>[Source](templates/brand-studio) |
| [<img src="static/data-lab.jpg" alt="Data lab preview" width="240">](https://topcoat-blocks.dev/data-lab) | **[Data lab](https://topcoat-blocks.dev/data-lab)**<br>Generate sample records, filter and sort them, then inspect the JSON.<br>[Source](templates/data-lab) |
| [<img src="static/traffic-monitor.jpg" alt="Traffic monitor preview" width="240">](https://topcoat-blocks.dev/traffic-monitor) | **[Traffic monitor](https://topcoat-blocks.dev/traffic-monitor)**<br>Select a reading on the heatmap to check capacity and weekly trends.<br>[Source](templates/traffic-monitor) |
| [<img src="static/account-center.jpg" alt="Account center preview" width="240">](https://topcoat-blocks.dev/account-center) | **[Account center](https://topcoat-blocks.dev/account-center)**<br>Try a simulated sign-in, edit preferences and follow the setup checklist.<br>[Source](templates/account-center) |
| [<img src="static/support-inbox.jpg" alt="Support inbox preview" width="240">](https://topcoat-blocks.dev/layout) | **[Support inbox](https://topcoat-blocks.dev/layout)**<br>Rearrange the inbox panels, draft replies and resolve tickets.<br>[Source](templates/support-inbox) |
| [<img src="static/file-workspace.jpg" alt="File workspace preview" width="240">](https://topcoat-blocks.dev/tree) | **[File workspace](https://topcoat-blocks.dev/tree)**<br>Search a Rust project, move files and preview Markdown as you type.<br>[Source](templates/file-workspace) |
| [<img src="static/traffic-dashboard.jpg" alt="Traffic dashboard preview" width="240">](https://topcoat-blocks.dev/calendar) | **[Traffic dashboard](https://topcoat-blocks.dev/calendar)**<br>Compare visits across date ranges and inspect daily totals.<br>[Source](templates/traffic-dashboard) |

To start a local project with the CLI, run `topcoat-blocks template data-lab my-lab` and follow the README in `my-lab/`.

## Foundations

[Browse Foundations](https://topcoat-blocks.dev/foundations) for 30 customized controls, [19 extensions](libraries/topcoat-foundations) and 4 unmodified Topcoat UI components. Use `topcoat-blocks add input input_group dialog` for the password toggle and backdrop dismissal. Use `topcoat ui add badge` for an unmodified control.

## Library demos

Select a screenshot to try the live demo on [topcoat-blocks.dev](https://topcoat-blocks.dev/). Each library name links to its source and setup guide.

[Charts and data](#charts-and-data) · [Planning](#planning) · [AI interfaces](#ai-interfaces) · [Collaboration](#collaboration) · [Content and media](#content-and-media) · [Developer tools](#developer-tools) · [App controls](#app-controls) · [Navigation](#navigation) · [Overlays](#overlays) · [Commerce](#commerce)

### Charts and data

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/databuilder.jpg" alt="Topcoat databuilder live demo" width="240">](https://topcoat-blocks.dev/databuilder) | **[topcoat-databuilder](libraries/topcoat-databuilder)**<br>[Generate sample data with typed columns and export JSON](https://topcoat-blocks.dev/databuilder) |
| [<img src="docs/screenshots/filters.jpg" alt="Topcoat filters live demo" width="240">](https://topcoat-blocks.dev/filters) | **[topcoat-filters](libraries/topcoat-filters)**<br>[Combine AND and OR rules to narrow a table](https://topcoat-blocks.dev/filters) |
| [<img src="docs/screenshots/gauge.jpg" alt="Topcoat gauge live demo" width="240">](https://topcoat-blocks.dev/gauge) | **[topcoat-gauge](libraries/topcoat-gauge)**<br>[Compare a reading with a target and a warning threshold](https://topcoat-blocks.dev/gauge) |
| [<img src="docs/screenshots/graph.jpg" alt="Topcoat graph live demo" width="240">](https://topcoat-blocks.dev/graph) | **[topcoat-graph](libraries/topcoat-graph)**<br>[Explore bar, line, area and pie charts with accessible data tables](https://topcoat-blocks.dev/graph) |
| [<img src="docs/screenshots/grid.jpg" alt="Topcoat grid live demo" width="240">](https://topcoat-blocks.dev/grid) | **[topcoat-grid](libraries/topcoat-grid)**<br>[Sort and filter rows, resize columns and download a CSV](https://topcoat-blocks.dev/grid) |
| [<img src="docs/screenshots/heatmap.jpg" alt="Topcoat heatmap live demo" width="240">](https://topcoat-blocks.dev/heatmap) | **[topcoat-heatmap](libraries/topcoat-heatmap)**<br>[Compare values across rows and columns using a shared color scale](https://topcoat-blocks.dev/heatmap) |
| [<img src="docs/screenshots/inspector.jpg" alt="Topcoat inspector live demo" width="240">](https://topcoat-blocks.dev/inspector) | **[topcoat-inspector](libraries/topcoat-inspector)**<br>[Search nested JSON and copy a value’s JSON Pointer](https://topcoat-blocks.dev/inspector) |
| [<img src="docs/screenshots/map.jpg" alt="Topcoat map live demo" width="240">](https://topcoat-blocks.dev/map) | **[topcoat-map](libraries/topcoat-map)**<br>[Zoom into clusters of map markers](https://topcoat-blocks.dev/map) |
| [<img src="docs/screenshots/metrics.jpg" alt="Topcoat metrics live demo" width="240">](https://topcoat-blocks.dev/metrics) | **[topcoat-metrics](libraries/topcoat-metrics)**<br>[Compare trends and targets across reporting periods](https://topcoat-blocks.dev/metrics) |
| [<img src="docs/screenshots/pivot.jpg" alt="Topcoat pivot live demo" width="240">](https://topcoat-blocks.dev/pivot) | **[topcoat-pivot](libraries/topcoat-pivot)**<br>[Group records, compare subtotals and drill into the underlying rows](https://topcoat-blocks.dev/pivot) |
| [<img src="docs/screenshots/query.jpg" alt="Topcoat query live demo" width="240">](https://topcoat-blocks.dev/query) | **[topcoat-query](libraries/topcoat-query)**<br>[Filter and sort a dataset with a visual query builder](https://topcoat-blocks.dev/query) |
| [<img src="docs/screenshots/report.jpg" alt="Topcoat report live demo" width="240">](https://topcoat-blocks.dev/report) | **[topcoat-report](libraries/topcoat-report)**<br>[Preview a report with page breaks for printing](https://topcoat-blocks.dev/report) |
| [<img src="docs/screenshots/sheet.jpg" alt="Topcoat sheet live demo" width="240">](https://topcoat-blocks.dev/sheet) | **[topcoat-sheet](libraries/topcoat-sheet)**<br>[Edit spreadsheet formulas and exchange data as CSV](https://topcoat-blocks.dev/sheet) |
| [<img src="docs/screenshots/sparkline.jpg" alt="Topcoat sparkline live demo" width="240">](https://topcoat-blocks.dev/sparkline) | **[topcoat-sparkline](libraries/topcoat-sparkline)**<br>[Inspect individual values in compact line and area charts](https://topcoat-blocks.dev/sparkline) |

### Planning

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/calendar.jpg" alt="Topcoat calendar live demo" width="240">](https://topcoat-blocks.dev/calendar) | **[topcoat-calendar](libraries/topcoat-calendar)**<br>[Compare traffic across two date ranges](https://topcoat-blocks.dev/calendar) |
| [<img src="docs/screenshots/flow.jpg" alt="Topcoat flow live demo" width="240">](https://topcoat-blocks.dev/flow) | **[topcoat-flow](libraries/topcoat-flow)**<br>[Connect nodes and edit a dependency graph](https://topcoat-blocks.dev/flow) |
| [<img src="docs/screenshots/gantt.jpg" alt="Topcoat gantt live demo" width="240">](https://topcoat-blocks.dev/gantt) | **[topcoat-gantt](libraries/topcoat-gantt)**<br>[Plan milestones and track progress across dependent tasks](https://topcoat-blocks.dev/gantt) |
| [<img src="docs/screenshots/kanban.jpg" alt="Topcoat kanban live demo" width="240">](https://topcoat-blocks.dev/kanban) | **[topcoat-kanban](libraries/topcoat-kanban)**<br>[Move cards between columns and test work limits](https://topcoat-blocks.dev/kanban) |
| [<img src="docs/screenshots/timeline.jpg" alt="Topcoat timeline live demo" width="240">](https://topcoat-blocks.dev/timeline) | **[topcoat-timeline](libraries/topcoat-timeline)**<br>[Reschedule linked tasks on a timeline](https://topcoat-blocks.dev/timeline) |

### AI interfaces

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/agent.jpg" alt="Topcoat agent live demo" width="240">](https://topcoat-blocks.dev/agent) | **[topcoat-agent](libraries/topcoat-agent)**<br>[Pause, resume or cancel a running task](https://topcoat-blocks.dev/agent) |
| [<img src="docs/screenshots/artifacts.jpg" alt="Topcoat artifacts live demo" width="240">](https://topcoat-blocks.dev/artifacts) | **[topcoat-artifacts](libraries/topcoat-artifacts)**<br>[Compare versions of a text artifact and download a revision](https://topcoat-blocks.dev/artifacts) |
| [<img src="docs/screenshots/reasoning.jpg" alt="Topcoat reasoning live demo" width="240">](https://topcoat-blocks.dev/reasoning) | **[topcoat-reasoning](libraries/topcoat-reasoning)**<br>[Review a decision alongside its evidence and assumptions](https://topcoat-blocks.dev/reasoning) |

### Collaboration

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/activity.jpg" alt="Topcoat activity live demo" width="240">](https://topcoat-blocks.dev/activity) | **[topcoat-activity](libraries/topcoat-activity)**<br>[Filter a project’s activity history and export the results](https://topcoat-blocks.dev/activity) |
| [<img src="docs/screenshots/comments.jpg" alt="Topcoat comments live demo" width="240">](https://topcoat-blocks.dev/comments) | **[topcoat-comments](libraries/topcoat-comments)**<br>[Reply to a task discussion, mention a teammate and resolve the thread](https://topcoat-blocks.dev/comments) |
| [<img src="docs/screenshots/inbox.jpg" alt="Topcoat inbox live demo" width="240">](https://topcoat-blocks.dev/inbox) | **[topcoat-inbox](libraries/topcoat-inbox)**<br>[Search messages, filter unread conversations and archive threads](https://topcoat-blocks.dev/inbox) |
| [<img src="docs/screenshots/mentions.jpg" alt="Topcoat mentions live demo" width="240">](https://topcoat-blocks.dev/mentions) | **[topcoat-mentions](libraries/topcoat-mentions)**<br>[Type a handle and choose a suggested teammate](https://topcoat-blocks.dev/mentions) |
| [<img src="docs/screenshots/notify.jpg" alt="Topcoat notify live demo" width="240">](https://topcoat-blocks.dev/notify) | **[topcoat-notify](libraries/topcoat-notify)**<br>[Follow progress updates and review notifications](https://topcoat-blocks.dev/notify) |
| [<img src="docs/screenshots/presence.jpg" alt="Topcoat presence live demo" width="240">](https://topcoat-blocks.dev/presence) | **[topcoat-presence](libraries/topcoat-presence)**<br>[See who’s online and follow teammates’ cursors](https://topcoat-blocks.dev/presence) |
| [<img src="docs/screenshots/prompt.jpg" alt="Topcoat prompt live demo" width="240">](https://topcoat-blocks.dev/prompt) | **[topcoat-prompt](libraries/topcoat-prompt)**<br>[Try a streaming chat with tool calls and alternate replies](https://topcoat-blocks.dev/prompt) |
| [<img src="docs/screenshots/reactions.jpg" alt="Topcoat reactions live demo" width="240">](https://topcoat-blocks.dev/reactions) | **[topcoat-reactions](libraries/topcoat-reactions)**<br>[Toggle reactions and watch the counts change](https://topcoat-blocks.dev/reactions) |
| [<img src="docs/screenshots/whiteboard.jpg" alt="Topcoat whiteboard live demo" width="240">](https://topcoat-blocks.dev/whiteboard) | **[topcoat-whiteboard](libraries/topcoat-whiteboard)**<br>[Sketch and arrange notes on a zoomable canvas](https://topcoat-blocks.dev/whiteboard) |

### Content and media

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/canvas.jpg" alt="Topcoat canvas live demo" width="240">](https://topcoat-blocks.dev/canvas) | **[topcoat-canvas](libraries/topcoat-canvas)**<br>[Draw paths and shapes, undo changes and export a PNG](https://topcoat-blocks.dev/canvas) |
| [<img src="docs/screenshots/editor.jpg" alt="Topcoat editor live demo" width="240">](https://topcoat-blocks.dev/editor) | **[topcoat-editor](libraries/topcoat-editor)**<br>[Edit Markdown and preview the rendered result](https://topcoat-blocks.dev/editor) |
| [<img src="docs/screenshots/files.jpg" alt="Topcoat files live demo" width="240">](https://topcoat-blocks.dev/files) | **[topcoat-files](libraries/topcoat-files)**<br>[Browse folders, move files and preview their contents](https://topcoat-blocks.dev/files) |
| [<img src="docs/screenshots/image.jpg" alt="Topcoat image live demo" width="240">](https://topcoat-blocks.dev/image) | **[topcoat-image](libraries/topcoat-image)**<br>[Crop, rotate, resize and filter an image in the browser](https://topcoat-blocks.dev/image) |
| [<img src="docs/screenshots/markdown.jpg" alt="Topcoat markdown live demo" width="240">](https://topcoat-blocks.dev/markdown) | **[topcoat-markdown](libraries/topcoat-markdown)**<br>[Read a document with a generated outline and download its Markdown](https://topcoat-blocks.dev/markdown) |
| [<img src="docs/screenshots/media.jpg" alt="Topcoat media live demo" width="240">](https://topcoat-blocks.dev/media) | **[topcoat-media](libraries/topcoat-media)**<br>[Browse images, audio and captioned video with the keyboard](https://topcoat-blocks.dev/media) |
| [<img src="docs/screenshots/pdf.jpg" alt="Topcoat pdf live demo" width="240">](https://topcoat-blocks.dev/pdf) | **[topcoat-pdf](libraries/topcoat-pdf)**<br>[Search and annotate a PDF in the browser](https://topcoat-blocks.dev/pdf) |
| [<img src="docs/screenshots/signature.jpg" alt="Topcoat signature live demo" width="240">](https://topcoat-blocks.dev/signature) | **[topcoat-signature](libraries/topcoat-signature)**<br>[Draw or type a signature and export it as SVG or PNG](https://topcoat-blocks.dev/signature) |
| [<img src="docs/screenshots/slides.jpg" alt="Topcoat slides live demo" width="240">](https://topcoat-blocks.dev/slides) | **[topcoat-slides](libraries/topcoat-slides)**<br>[Present slides with keyboard controls and speaker notes](https://topcoat-blocks.dev/slides) |
| [<img src="docs/screenshots/upload.jpg" alt="Topcoat upload live demo" width="240">](https://topcoat-blocks.dev/upload) | **[topcoat-upload](libraries/topcoat-upload)**<br>[Queue files, preview them and track upload progress](https://topcoat-blocks.dev/upload) |

### Developer tools

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/code.jpg" alt="Topcoat code live demo" width="240">](https://topcoat-blocks.dev/code) | **[topcoat-code](libraries/topcoat-code)**<br>[Edit highlighted source and find and replace text](https://topcoat-blocks.dev/code) |
| [<img src="docs/screenshots/diff.jpg" alt="Topcoat diff live demo" width="240">](https://topcoat-blocks.dev/diff) | **[topcoat-diff](libraries/topcoat-diff)**<br>[Compare code in unified and side-by-side views](https://topcoat-blocks.dev/diff) |
| [<img src="docs/screenshots/terminal.jpg" alt="Topcoat terminal live demo" width="240">](https://topcoat-blocks.dev/terminal) | **[topcoat-terminal](libraries/topcoat-terminal)**<br>[Browse command history and ANSI-colored output](https://topcoat-blocks.dev/terminal) |

### App controls

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/auth.jpg" alt="Topcoat auth live demo" width="240">](https://topcoat-blocks.dev/auth) | **[topcoat-auth](libraries/topcoat-auth)**<br>[Explore sign-in options and the account menu](https://topcoat-blocks.dev/auth) |
| [<img src="docs/screenshots/color.jpg" alt="Topcoat color live demo" width="240">](https://topcoat-blocks.dev/color) | **[topcoat-color](libraries/topcoat-color)**<br>[Convert colors, build gradients and check text contrast](https://topcoat-blocks.dev/color) |
| [<img src="docs/screenshots/command.jpg" alt="Topcoat command live demo" width="240">](https://topcoat-blocks.dev/command) | **[topcoat-command](libraries/topcoat-command)**<br>[Search for an action and run it from the keyboard](https://topcoat-blocks.dev/command) |
| [<img src="docs/screenshots/datepicker.jpg" alt="Topcoat datepicker live demo" width="240">](https://topcoat-blocks.dev/datepicker) | **[topcoat-datepicker](libraries/topcoat-datepicker)**<br>[Pick a date or range with local times and presets](https://topcoat-blocks.dev/datepicker) |
| [<img src="docs/screenshots/dock.jpg" alt="Topcoat dock live demo" width="240">](https://topcoat-blocks.dev/dock) | **[topcoat-dock](libraries/topcoat-dock)**<br>[Drag tabs between groups and resize the workspace](https://topcoat-blocks.dev/dock) |
| [<img src="docs/screenshots/forms.jpg" alt="Topcoat forms live demo" width="240">](https://topcoat-blocks.dev/forms) | **[topcoat-forms](libraries/topcoat-forms)**<br>[Step through a form and try its validation rules](https://topcoat-blocks.dev/forms) |
| [<img src="docs/screenshots/layout.jpg" alt="Topcoat layout live demo" width="240">](https://topcoat-blocks.dev/layout) | **[topcoat-layout](libraries/topcoat-layout)**<br>[Resize, collapse and reorder split panes](https://topcoat-blocks.dev/layout) |
| [<img src="docs/screenshots/onboarding.jpg" alt="Topcoat onboarding live demo" width="240">](https://topcoat-blocks.dev/onboarding) | **[topcoat-onboarding](libraries/topcoat-onboarding)**<br>[Track setup steps and see which prerequisites remain](https://topcoat-blocks.dev/onboarding) |
| [<img src="docs/screenshots/select.jpg" alt="Topcoat select live demo" width="240">](https://topcoat-blocks.dev/select) | **[topcoat-select](libraries/topcoat-select)**<br>[Select a value, open an action dropdown or search grouped options](https://topcoat-blocks.dev/select) |
| [<img src="docs/screenshots/settings.jpg" alt="Topcoat settings live demo" width="240">](https://topcoat-blocks.dev/settings) | **[topcoat-settings](libraries/topcoat-settings)**<br>[Edit preferences and review unsaved changes](https://topcoat-blocks.dev/settings) |
| [<img src="docs/screenshots/tour.jpg" alt="Topcoat tour live demo" width="240">](https://topcoat-blocks.dev/tour) | **[topcoat-tour](libraries/topcoat-tour)**<br>[Step through a guided product tour using the keyboard](https://topcoat-blocks.dev/tour) |
| [<img src="docs/screenshots/tree.jpg" alt="Topcoat tree live demo" width="240">](https://topcoat-blocks.dev/tree) | **[topcoat-tree](libraries/topcoat-tree)**<br>[Search, select and reorder files in a tree](https://topcoat-blocks.dev/tree) |

### Navigation

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/breadcrumbs.jpg" alt="Topcoat breadcrumbs live demo" width="240">](https://topcoat-blocks.dev/breadcrumbs) | **[topcoat-breadcrumbs](libraries/topcoat-breadcrumbs)**<br>[Expand a shortened path and jump to a parent folder](https://topcoat-blocks.dev/breadcrumbs) |
| [<img src="docs/screenshots/sidebar.jpg" alt="Topcoat sidebar live demo" width="240">](https://topcoat-blocks.dev/sidebar) | **[topcoat-sidebar](libraries/topcoat-sidebar)**<br>[Collapse the sidebar and navigate workspace sections](https://topcoat-blocks.dev/sidebar) |
| [<img src="docs/screenshots/tabs.jpg" alt="Topcoat tabs live demo" width="240">](https://topcoat-blocks.dev/tabs) | **[topcoat-tabs](libraries/topcoat-tabs)**<br>[Switch panels with the arrow, Home and End keys](https://topcoat-blocks.dev/tabs) |

### Overlays

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/drawer.jpg" alt="Topcoat drawer live demo" width="240">](https://topcoat-blocks.dev/drawer) | **[topcoat-drawer](libraries/topcoat-drawer)**<br>[Open a side panel to inspect details without leaving the page](https://topcoat-blocks.dev/drawer) |
| [<img src="docs/screenshots/modal.jpg" alt="Topcoat modal live demo" width="240">](https://topcoat-blocks.dev/modal) | **[topcoat-modal](libraries/topcoat-modal)**<br>[Confirm or cancel an action in a native dialog](https://topcoat-blocks.dev/modal) |
| [<img src="docs/screenshots/popover.jpg" alt="Topcoat popover live demo" width="240">](https://topcoat-blocks.dev/popover) | **[topcoat-popover](libraries/topcoat-popover)**<br>[Open contextual actions while keeping the page interactive](https://topcoat-blocks.dev/popover) |

### Commerce

| Preview | Library and live demo |
| --- | --- |
| [<img src="docs/screenshots/cart.jpg" alt="Topcoat cart live demo" width="240">](https://topcoat-blocks.dev/cart) | **[topcoat-cart](libraries/topcoat-cart)**<br>[Change item quantities and watch the subtotal update](https://topcoat-blocks.dev/cart) |
| [<img src="docs/screenshots/checkout.jpg" alt="Topcoat checkout live demo" width="240">](https://topcoat-blocks.dev/checkout) | **[topcoat-checkout](libraries/topcoat-checkout)**<br>[Compare delivery options and preview an order total](https://topcoat-blocks.dev/checkout) |
| [<img src="docs/screenshots/pricing.jpg" alt="Topcoat pricing live demo" width="240">](https://topcoat-blocks.dev/pricing) | **[topcoat-pricing](libraries/topcoat-pricing)**<br>[Switch between monthly and annual plan prices](https://topcoat-blocks.dev/pricing) |

## Command line

The [CLI guide](crates/topcoat-blocks) covers project setup, editable components, offline templates and the agent skill. To build from this checkout, run `cargo install --path crates/topcoat-blocks --locked`.

Before releasing a CLI update, run `python3 scripts/sync-registry.py`, `python3 package-templates.py`, `python3 package-skills.py` and `python3 scripts/bundle-cli.py` in order. Test with `cargo test --manifest-path crates/topcoat-blocks/Cargo.toml --locked`. Run `sh tests/standalone.sh` to compile a clean Topcoat project with customized controls, all 144 components, and finally only the original Topcoat UI files.

Starting with CLI 0.1.10, run `topcoat-blocks upgrade` to upgrade the CLI and refresh your shared skill together. After a direct Cargo upgrade the next CLI command checks the shared skill offline. Project skills and local edits are preserved. See [automatic skill updates](crates/topcoat-blocks/README.md#automatic-shared-skill-updates).

## Component sources

The [67 libraries](libraries/) share their `components/`, `helpers/` and `assets/` files with the demos and the CLI. Each library’s `registry.toml` lists its components and dependencies. Run `sh tests/registry.sh` to compare the bundled catalog with the sources.

## Website

Install one [Topcoat Blocks skill](skills/topcoat-blocks/SKILL.md) for Codex, Claude Code and Antigravity CLI (`agy`). Codex and Antigravity read `~/.agents/skills/topcoat-blocks/` directly. The installer links `~/.claude/skills/topcoat-blocks` to that directory. If Claude Code already has a separate copy, move it aside and save any edits first.

```sh
curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- --global
```

[Review the script](https://topcoat-blocks.dev/install.sh) before running it. The script uses `unzip` and checks the ZIP against its SHA-256 digest. For a project install, replace `--global` with `codex`, `agy` or `claude`. The installer stops if an existing file differs. Back up customizations before using `--force`. [ZIP fallback](https://topcoat-blocks.dev/skills/topcoat-blocks.zip).

CLI 0.3.9 adds nine [application blocks](https://topcoat-blocks.dev/blocks) with three examples each. Run `topcoat-blocks add task_planner` to install a task list and its controls. Load `crate::components::topcoat_patterns::CSS` alongside your theme.

CLI 0.3.8 adds seven [AI workflow components](https://topcoat-blocks.dev/category/ai_workflows) and organizes 16 [blocks](https://topcoat-blocks.dev/blocks) around shared controls. Install names stay the same. When updating `agent_run`, handle `agentrequest` and send `agentstate` updates from your app. Only the preview advances on a timer.

CLI 0.3.7 adds `audio_player`, `transcription`, `speech_input`, `mic_selector`, `voice_selector` and `open_in_chat`. Pair a player and transcript with the same `player_id` to seek by caption.

CLI 0.3.6 adds eight AI development components, including `agent_terminal`, `file_changes` and `web_preview`. If you update `tool_call`, review exhaustive matches on `ToolStatus` for the new streaming, approval and cancellation states.

CLI 0.3.5 groups chart components and layout helpers under `crate::components::chart`. Run `topcoat-blocks update topcoat-graph` to migrate existing charts while keeping previous imports working. Custom charts generate an accessible table automatically when you supply categories and series.

CLI 0.3.4 includes 19 chart types, range selection, linked tooltips, live updates and SVG, PNG and CSV export. It also adds AI workflow components and expands named parameters across the component library.

CLI 0.3.2 adds Checkbox Group, clickable Field choice cards, mixed checkboxes, Radio Group defaults and Switch sizes. Load `topcoat_foundations::JS` once as a deferred script for mixed states, selection limits and radio group defaults.

CLI 0.3.1 adds outlined toggles, group sizing and spacing, and arrow-key navigation. Use `spacing: 0` for connected items. The older `toggle::toggle_group` layout helper is deprecated.

CLI 0.3.0 adds Toggle Group and expands Button and Button Group. Use `button_group` to join independent actions and `toggle_group` for single or multiple selections. If you match on `ButtonSize` or `ButtonVariant` exhaustively, handle the new sizes and Link variant.

Version 0.1.6 added 15 [Foundations blocks](https://topcoat-blocks.dev/#category/foundations), improved toast dismissal and updated the styling of 41 blocks. Run `topcoat-blocks add topcoat-foundations` for the full set or choose individual blocks such as `toast` and `slider`.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks skills install --global
topcoat-blocks add select dropdown
```

Use `topcoat-blocks add topcoat-select` for all three controls, including `search_select`.

Older per-library skills stay in place. After verifying the new installation, move any obsolete skill folders outside the client’s skills directory to avoid duplicate matches. Keep any local edits.

Run `python3 package-skills.py` to regenerate `dist/skills/`. The Vercel build runs this step during assembly.

A Topcoat app combining topcoat-prompt conversation, message and prompt input components with topcoat-graph charts and a topcoat-grid table. The rows in src/data.rs are simulated. Local keyword matching in static/demo.js switches between the chart views rendered in Rust. No model or user data storage is involved.

Use Rust 1.99 or later and install the CLI with `cargo install topcoat-cli --version 0.12.1 --locked`.

All component libraries and sites live under `libraries/`.

The Daily metrics example renders both months of chart data with Grid. The static site handles search, month filtering, sorting, column visibility, paging and CSV export in `static/demo.js`. Exports include all matching days and only visible columns.

## Run the whole site locally

Run this command from the repository root. With rustup, the project selects Rust 1.99.1 so Topcoat 0.12.1 can share the Tailwind download across demos. Cargo 1.100 changed the build directory layout and causes this version of Topcoat to download a copy per package.

```sh
cargo run
```

Open [Components](http://127.0.0.1:4000/components) or [Templates](http://127.0.0.1:4000/templates). The same process serves the website, all 12 templates, the live component demos and Team Workspace sync. Stop it with Ctrl+C. Set `PORT` to choose a different port.

The first run needs Python 3 and the Topcoat CLI. It bundles assets and generates missing static previews in `dist/`. Later runs reuse the export. After editing a static demo, run `sh export-demos.sh layout` with its library name and `python3 scripts/build-docs.py` to refresh it. Run `sh scripts/prepare-local.sh` to rebuild every static preview.

Try “Show signups as bars”, “API errors as a line” or “Downloads as an area chart”.

The inline gallery in src/examples.rs includes a weather chat, answer picker, season dashboard and ranked bars. The Topcoat Blocks answer picker switches between pre-rendered responses in static/demo.js. The other examples come from the local Prompt and Graph sites.

## Docs, playground and themes

The [component sources](libraries) include all 67 libraries and their sites. Run a single site from `libraries/topcoat-grid/site` with `topcoat asset bundle && cargo run --locked`. The 54 static examples and 11 server-backed apps keep their existing public routes.

Visit [Docs](http://127.0.0.1:4000/docs), [Playground](http://127.0.0.1:4000/playground) or [Themes](http://127.0.0.1:4000/themes). Select a library with a URL such as `/playground?library=tabs`. The playground renders the exported HTML, CSS and JavaScript in a sandbox. Open the Rust source link to see how Topcoat generated the example. Compile Rust in a local project. The PDF worker and server-backed examples run in their own demos.

The theme builder shares the current palette across examples in the same tab. Export CSS or JSON. Load CSS after the library stylesheet and add the `topcoat-theme` class to a container around the main element. Use the exported variables for custom drawing and charts.

After export, run `sh tests/docs.sh` with Chromium and playwright-core available. Set PLAYWRIGHT_PATH and CHROMIUM if needed. The test starts a temporary web server on port 39765. Set PORT to use a different one.

## Deploy Topcoat Blocks and the 67 documentation sites

The build uses this checkout alone. Install Zig 0.14.1,
the Topcoat CLI, and the Rust Linux target with `rustup target add x86_64-unknown-linux-musl`.
Link the Vercel CLI to the topcoat-blocks project. Build locally from this directory.

```sh
./build-vercel.sh
vercel deploy --prebuilt
```

On the preview, check the homepage, /templates, /sheet, /map, /notify, /dock, /filters, /tour, /terminal, /code, /files, /pivot, /metrics, /report, /gantt, /whiteboard, /media, /pdf, /image, /signature, /comments, /presence, /activity, /markdown, /slides, /canvas, /databuilder, /query, /inspector, /heatmap, /gauge, /sparkline, /select, /datepicker, /color, /auth, /settings, /onboarding, /dashboard, /workspace, /review, /ide, /layout, /upload, /diff, /tree, /timeline, /command, /forms, /kanban, /editor, /flow, /flow?embed=1, /calendar, /calendar?preset=7d, /grid, /grid?filter_plan=Pro, /grid/teams.csv, /prompt, /prompt/docs/message, /prompt/blocks, /prompt/showcase, /graph, /graph/blocks and the horizontal
toggle at /graph/docs/bar_chart. After those pass, run
`vercel deploy --prebuilt --prod` with the same output.

The gallery embeds /sheet, /map, /notify, /dock, /filters, /tour, /terminal, /code, /files, /pivot, /metrics, /report, /gantt, /whiteboard, /media, /pdf, /image, /signature, /comments, /presence, /activity, /markdown, /slides, /canvas, /databuilder, /query, /inspector, /heatmap, /gauge, /sparkline, /select, /datepicker, /color, /auth, /settings, /onboarding, /layout, /upload, /diff, /tree, /timeline, /command, /forms, /kanban and /editor with ?embed=1. Check form validation at /forms/validate and live Markdown rendering at /editor/preview with the browser tests in each package.

Flow serves the workflow editor and docs under /flow. The gallery loads /flow?embed=1 from the same deployment.

Calendar serves the date range picker and traffic report under /calendar. The homepage gallery submits the selected dates to this route.
Grid serves its documentation, scripts, CSS and CSV downloads under /grid.
The Build Output API routes in `vercel/config.json` send /prompt and /prompt/actions to the Prompt function. The chat demos at `/prompt/full/chat-app` and `/prompt/full/live` use the Prompt function for WebSocket rendering and actions. Reloads and disconnects reset each session. Graph pages and Topcoat runtime requests go to the Graph function. The site export saves each registered font stylesheet at its hashed URL so Prompt and Graph can serve different versions. The homepage and
hashed assets are static. `sh export-demos.sh` renders Sheet, Map, Notify, Dock, Filters, Tour, Terminal, Code, Files, Pivot, Metrics, Report, Gantt, Whiteboard, Media, PDF, Image, Signature, Comments, Presence, Activity, Markdown, Slides, Canvas, Databuilder, Query, Inspector, Heatmap, Gauge, Sparkline, Select, Datepicker, Color, Auth, Settings, Onboarding, Layout, Diff and Timeline with and without the docs so they use no serverless functions. Upload validates files on the server and discards the contents. Use `--assemble-only` to repackage existing builds
when only the routes have changed.


## Starter applications

### Template checks

Run these Playwright checks against the live demos from the repository root.

```sh
node tests/studio.cjs https://topcoat-blocks.dev/brand-studio
node tests/account.cjs https://topcoat-blocks.dev/account-center
node tests/monitor.cjs https://topcoat-blocks.dev/traffic-monitor
node tests/lab.cjs https://topcoat-blocks.dev/data-lab
node tests/publisher.cjs https://topcoat-blocks.dev/publishing-desk
node tests/workspace.cjs https://topcoat-blocks.dev/workspace
node tests/review.cjs https://topcoat-blocks.dev/review
```

The Team workspace test uses two browser contexts. The hosted app shares the dashboard function for `POST /relay/sync`. Rebuild it with `sh scripts/build-dashboard.sh` after editing the relay. The Document review test checks placement, export, notes and mobile layouts.

### Building templates

The sales dashboard at /dashboard combines eight libraries in `templates/sales-dashboard`. Run `sh scripts/build-dashboard.sh` to rebuild its Linux function. Run `node tests/dashboard.cjs https://topcoat-blocks.dev/dashboard` to verify the live app.

Studio IDE at /ide runs in memory and simulates terminal commands. Its source lives in `templates/studio-ide`.

Run `python3 package-templates.py` to build the 12 downloadable workspaces from `templates/`. The packager includes the local helper modules, assets and licenses listed in each project's `site/topcoat-blocks.json`. Test extracted projects with `cd site && topcoat asset bundle && cargo build --locked`. Use the static export or Vercel for template downloads.

## Example source and library navigation

The component explorer’s Source tab shows the Rust component and any separate CSS and JavaScript. Components in the same library can share styles and scripts. The explorer loads shared files on demand and keeps the preview in place. Graph and Prompt use Topcoat tabs in their documentation. The full-page Prompt demos and the other library sites load `static/example-tabs.js` when hosted on Topcoat Blocks. The script also links related libraries. Embedded demos leave navigation to their parent.

Run `sh export.sh` from this checkout. The export builds source pages in `dist/code` from the demo files listed in `export-examples.py`. Only include files intended for public display. After deployment run `node tests/examples.cjs https://topcoat-blocks.dev` with playwright-core and Chromium installed. Set PLAYWRIGHT_PATH and CHROMIUM for custom paths.

## License

Topcoat Blocks is available under the [MIT License](LICENSE). Bundled third-party software retains its own licenses. See the [PDF library notices](libraries/topcoat-pdf/assets/NOTICE) and [document review template licenses](templates/document-review/THIRD-PARTY.txt).
