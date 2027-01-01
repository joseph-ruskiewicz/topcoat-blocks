# Topcoat Blocks

Install editable Rust components into a Topcoat UI project. The CLI includes the component sources, Rust helpers, assets, licenses, templates and the agent skill. You don't need to add a Topcoat Blocks crate to your application.

## Start a project

Install the [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) package for the `topcoat-blocks` command. Use Topcoat to create and run your app.

```sh
cargo install topcoat-cli --locked
cargo install topcoat-blocks-cli --locked
topcoat new my-app --minimal --ui --interaction topcoat --tailwind --icons iconify
cd my-app
topcoat-blocks list
topcoat-blocks add data-grid bar-chart
topcoat dev
```

The installer expects `components.toml`, `src/components.rs` and `src/components/`. It copies each selected component, resolves shared modules, and calls `topcoat ui add` for missing built-in components. It uses Cargo to enable required features and add third-party dependencies such as `time` when needed. Cargo and Topcoat may need network access. Review the changes to your project if either command fails.

For example, import `crate::components::data_grid::data_grid` and `crate::components::topcoat_grid::{Column, Grid}`. The helper module contains the grid logic and `GRID_JS`. Follow the [Grid guide](https://topcoat-blocks.dev/grid) to wire up the asset route. Each [component guide](https://topcoat-blocks.dev/docs) covers its own CSS, scripts and handlers.

## Customized Foundations

The local CLI installs the same Rust modules shown in the explorer. Run `topcoat-blocks list` to check whether your installed version lists `input` under Foundations. From a checkout, install this build with `cargo install --locked --path crates/topcoat-blocks`.

```sh
topcoat-blocks add input field checkbox checkbox_group button radio_group switch toggle textarea
topcoat-blocks add dialog alert_dialog sheet foundation_select
topcoat-blocks add dropdown_menu foundation_popover
```

Choose individual names or run `topcoat-blocks add topcoat-foundations` for all 49 modules. Alert Dialog and Sheet include Dialog automatically. Import the customized native Select as `crate::components::foundation_select::select`. The separate `select` block keeps its existing name. Use `topcoat-sheet` for the spreadsheet library.

Run `topcoat-blocks update input` to refresh Input after upgrading the CLI. The installer recognizes pristine Topcoat UI 0.12.1 files and exact copies of the bundled source. It saves the original in `topcoat-blocks.json` and restores it on removal. It stops on conflicting edits. Keep that file in version control.

### Migrating Input to 0.2.0

Input now accepts native attributes through `attrs`. If you used `password_toggle` or `copy_button`, install `topcoat-blocks add input_group` and remove those arguments when you update Input. Use `type="password"` for a masked input. Place `input_group_password_toggle()` or `input_group_copy_button()` inside an `input_group_addon` aligned to `InputGroupAlign::InlineEnd`. Load the Foundations stylesheet and see the [Input Group examples](https://topcoat-blocks.dev/components/foundations/input_group/usage) for the full markup.

## Choose and maintain components

Use hyphens or underscores in component names. A component name wins over a matching library name. For instance, `markdown` installs the Prompt message renderer and `markdown_reader` installs the standalone reader. Use `topcoat-graph` for the entire chart library or `all` for the complete catalog.

```sh
topcoat-blocks add line_chart
topcoat-blocks update bar_chart
topcoat-blocks remove line_chart
```

Commit `topcoat-blocks.json` alongside your code. It tracks requests and file hashes. Install a newer CLI to get newer component sources, then run `topcoat-blocks update all` to refresh installed components. Update and remove stop before replacing edited files. Save your edits separately and restore the original files before updating, then merge your changes back.

Removal keeps shared helpers needed by remaining components. It leaves Cargo dependencies, Topcoat built-ins and your own imports or routes in place. Review those after removal.

## Automatic shared skill updates

Starting with CLI 0.1.10, install the shared skill once with `topcoat-blocks skills install --global`. Codex, Claude Code and Antigravity CLI (agy) use the same copy.

```sh
topcoat-blocks upgrade
```

This command uses Cargo to install the latest stable CLI from crates.io in the same installation directory, then runs the new binary to refresh the shared skill. If you upgrade with `cargo install topcoat-blocks-cli --locked`, the next CLI command, including `topcoat-blocks --version`, refreshes the skill offline. No background service is required.

The CLI recognizes unmodified shared releases from 0.1.5 onward, including matching website installs. It leaves project skills alone and never creates a global skill during an upgrade. If it warns about local edits or an unknown version, back up the shared folder at `~/.agents/skills/topcoat-blocks`, move it aside, then run `topcoat-blocks skills install --global`. Review and merge your edits separately. To update the Rust files in a project, use `topcoat-blocks update` with component names.

## Templates and the agent skill

`topcoat-blocks template dashboard` creates a dashboard directory. Use `topcoat-blocks template data-lab my-lab` to choose another destination. Follow the generated README to run the app. Some templates customize installed components, such as the dashboard grid. The update command protects those edits too. The destination must be new.

Install one Topcoat Blocks skill for Codex, Claude Code and Antigravity CLI (`agy`). Codex and Antigravity read `~/.agents/skills/topcoat-blocks/` directly. The installer links `~/.claude/skills/topcoat-blocks` to that directory. If Claude Code already has a separate copy, move it aside and save any edits first.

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

For Antigravity CLI (`agy`), run `topcoat-blocks skills install agy` from your project directory. Both `agy` and `codex` install to `.agents/skills/topcoat-blocks/`. Use `claude` for Claude Code’s `.claude/skills/topcoat-blocks/`.

The single `topcoat-blocks` skill includes all 66 library references offline. The agent opens only relevant guides. Older library arguments still install the complete skill. Existing customized files are preserved.
