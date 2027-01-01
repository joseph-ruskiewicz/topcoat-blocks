---
name: topcoat-blocks
description: Build, integrate, or debug Topcoat Blocks components in Rust and Topcoat UI apps. Use for component selection, CLI setup, view! examples, assets, events, and interactions between libraries such as Prompt, Grid, Graph, and Select.
---

# Topcoat Blocks

Choose the smallest set of components for the task. Open only the linked Markdown files for the libraries you need, relative to this skill directory. Each contains the component command, setup, example and checks. All references are local and available offline.

For chat input and streaming, start with Prompt. For a searchable dropdown use Select. For a sortable report with charts read Grid and Graph. Grid includes a combined report example, PDF covers document review, and Presence covers shared boards.

## Setup

Check the app's installed components and preserve local edits. If needed, install the [CLI](https://crates.io/crates/topcoat-blocks-cli) with `cargo install topcoat-blocks-cli --locked`. Run `topcoat-blocks list` to see component names. In a Topcoat UI app with Tailwind, run the relevant `topcoat-blocks add` command to copy editable Rust into `src/components/`. Use `prompt_file_upload` for chat attachments and `file_upload` for standalone uploads.

With CLI 0.1.10 or later, `topcoat-blocks upgrade` upgrades the CLI and refreshes an existing shared skill. After a direct Cargo upgrade, the next CLI command checks the shared skill offline. Preserve edited files and project-local skills.

The examples assume a Topcoat handler with `cx` and the `view!` macro in scope. Validate user input before rendering. Load shared assets once per page.

## Library references

- **Foundations** [Controls, layout and feedback](references/foundations.md)

- **Chat and AI** [Prompt · chat, streaming, tool calls and branches](references/prompt.md), [Agent · agent run](references/agent.md), [Artifacts · artifact viewer](references/artifacts.md), [Reasoning · decision log](references/reasoning.md)
- **Tables, charts and reports** [Grid · data grid](references/grid.md), [Graph · nineteen chart types and reusable plot components](references/graph.md), [Gauge · radial gauge](references/gauge.md), [Heatmap · heat map](references/heatmap.md), [Sparkline · spark line](references/sparkline.md), [Metrics · metric strip](references/metrics.md), [Pivot · pivot table](references/pivot.md), [Report · print report](references/report.md), [Sheet · spreadsheet](references/sheet.md)
- **Inputs and forms** [Forms · form wizard](references/forms.md), [Select · native select, dropdown actions and search select](references/select.md), [Calendar · date range picker](references/calendar.md), [Datepicker · single date](references/datepicker.md), [Color · color picker](references/color.md), [Upload · file upload](references/upload.md), [Filters · filter builder](references/filters.md)
- **Planning and collaboration** [Kanban · kanban board](references/kanban.md), [Gantt · gantt chart](references/gantt.md), [Timeline · project timeline](references/timeline.md), [Flow · flow canvas](references/flow.md), [Comments · comment thread](references/comments.md), [Presence · presence bar](references/presence.md), [Activity · activity feed](references/activity.md), [Mentions · mention input](references/mentions.md), [Reactions · reaction bar](references/reactions.md), [Inbox · message inbox](references/inbox.md), [Notify · notification center](references/notify.md)
- **Editors and files** [Code · code editor](references/code.md), [Diff · code diff](references/diff.md), [Editor · markdown editor](references/editor.md), [Markdown · markdown reader](references/markdown.md), [Files · file browser](references/files.md), [Tree · file tree](references/tree.md), [Terminal · terminal console](references/terminal.md), [Dock · dock workspace](references/dock.md), [Command · command palette](references/command.md)
- **Documents and media** [PDF · document viewer](references/pdf.md), [Signature · signature pad](references/signature.md), [Image · image editor](references/image.md), [Media · media gallery](references/media.md), [Canvas · drawing canvas](references/canvas.md), [Whiteboard · drawing board](references/whiteboard.md), [Slides · slide deck](references/slides.md), [Map · marker map](references/map.md)
- **Data tools** [Databuilder · sample data](references/databuilder.md), [Query · query builder](references/query.md), [Inspector · JSON inspector](references/inspector.md)
- **Navigation and layout** [Layout · split layout](references/layout.md), [Sidebar · side nav](references/sidebar.md), [Tabs · tab group](references/tabs.md), [Breadcrumbs · breadcrumb trail](references/breadcrumbs.md), [Modal · confirm modal](references/modal.md), [Drawer · side drawer](references/drawer.md), [Popover · action popover](references/popover.md), [Tour · guided tour](references/tour.md)
- [Application blocks](references/patterns.md) for forms, dashboards, chat, workflow editing, checkout, account settings, navigation and tasks.
- **Accounts and commerce** [Auth · auth panel](references/auth.md), [Settings · settings panel](references/settings.md), [Onboarding · onboarding checklist](references/onboarding.md), [Pricing · plan picker](references/pricing.md), [Cart · shopping cart](references/cart.md), [Checkout · checkout review](references/checkout.md)

## Choose the owner of each state change

- For reports, apply calendar dates and filters to authorized rows before deriving graph series and grid rows. Preserve date parameters across grid submissions. Use metrics for period comparisons, pivot for subtotals, sheet for editable formulas and report for print layouts.
- For chat, let prompt manage the input UI. Keep model requests and message IDs in the app. Associate a graph or grid with the answer it describes so switching branches restores the right data.
- For an IDE, connect files to code by stable file ID. Save codechange text before opening another file. Use diff for comparisons, editor for Markdown, tree for hierarchical selection, dock for tabs and layout for split panels. Route terminal commands and command palette selections through explicit app actions.
- For project planning, keep one task ID across kanban, gantt, timeline and flow. Map stable IDs to the dependency indices in Schedule when constructing the Gantt view. Validate dependency changes before updating the board. Use forms and upload for intake, notify for progress, map for locations and tour for onboarding.
- For creative work, keep whiteboard items separate from the viewport transform. Save boardchange snapshots and show exported SVGs alongside captioned video and audio in media.

## Verify the page

Load each library’s CSS and deferred script once where required. Enable the Topcoat runtime for chart tooltips and stage Lucide icons for Prompt. Run `topcoat asset bundle` and `cargo check` in the app. Exercise a state change, refresh and verify the intended state survives. Check that keyboard actions affect only the focused component.

When editing the Topcoat Blocks showcase, keep the static export in mind. Its demo switches pre-rendered views in `static/demo.js`. Server routes for persistence, uploads and previews need a running backend.
