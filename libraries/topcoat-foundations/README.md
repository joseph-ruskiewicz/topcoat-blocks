# Topcoat Foundations

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks) · [Gallery](https://topcoat-blocks.dev/foundations) · [Usage guide](../../skills/topcoat-blocks/references/foundations.md)

## Customized Foundations

Install the [published CLI](https://crates.io/crates/topcoat-blocks-cli) with `cargo install topcoat-blocks-cli --locked`.

The local CLI installs the same Rust modules shown in the explorer. Run `topcoat-blocks list` to check whether your installed version lists `input` under Foundations. From a checkout, install this build with `cargo install --locked --path crates/topcoat-blocks`.

```sh
topcoat-blocks add input field checkbox checkbox_group button radio_group switch toggle textarea
topcoat-blocks add dialog alert_dialog sheet foundation_select
topcoat-blocks add dropdown_menu foundation_popover
```

Choose individual names or run `topcoat-blocks add topcoat-foundations` for all 47 modules. Alert Dialog and Sheet include Dialog automatically. Import the customized native Select as `crate::components::foundation_select::select`. The separate `select` block keeps its existing name. Use `topcoat-sheet` for the spreadsheet library.

Run `topcoat-blocks update input` to refresh Input after upgrading the CLI. The installer recognizes pristine Topcoat UI 0.12.1 files and exact copies of the bundled source. It saves the original in `topcoat-blocks.json` and restores it on removal. It stops on conflicting edits. Keep that file in version control.

### Keyboard interactions

Install the controls you need with `topcoat-blocks add dropdown_menu foundation_tabs hover_card navigation_menu tooltip`. Load `crate::components::topcoat_foundations::CSS` once and defer `crate::components::topcoat_foundations::JS`. Escape dismisses hints and navigation panels without moving focus away from the trigger. In a dropdown, Up and Down open the menu and move between actions. Home and End jump to the first and last enabled items.

For local tabs, use `role="tablist"` with `role="tab"` triggers whose `aria-controls` values point to panel IDs inside the same component. Give each panel `role="tabpanel"` and `aria-labelledby` pointing back to its tab. The selected tab emits `tabchange`. Set `aria-orientation="vertical"` on the list for vertical navigation. Ordinary links keep their default behavior.

## Extensions

```sh
topcoat-blocks add toast slider input_otp input_group button_group toggle_group
topcoat-blocks add empty item collapsible scroll_area aspect_ratio direction typography
topcoat-blocks add carousel context_menu menubar
```

Import each function from its matching module in `crate::components`. Load the shared `topcoat_foundations::CSS` stylesheet and deferred `topcoat_foundations::JS` script once. The [demo routes and examples](site/src/foundations.rs) show the setup.

Pass child content to the groups, layout wrappers and typography. Each direct element in a carousel is one slide. Set `--scroll-height` to change the scroll area height. Give a toast a duration_ms of 0 to keep it open until dismissed. Use the native input and change events for slider and OTP values. Listen for the bubbling `menuaction` event on menus and map its `detail.menu` and `detail.action` labels to app actions.

Install the remaining 6 unmodified controls with the Topcoat CLI, for example `topcoat ui add label`. Run `topcoat asset bundle` and `cargo run --locked` in `site/` and open `/foundations` to preview locally.

Use `button_group` for related actions like Previous and Next. Use `toggle_group` for persistent choices like text alignment. Installing `toggle_group` includes `toggle`. Import `toggle_group::toggle_group` explicitly. The older `toggle::toggle_group` layout helper is deprecated.

Set `variant: ToggleVariant::Outline` on a toggle or a whole group. Set `size` on the group for consistent sizes. Use `spacing: 0` for connected edges or omit it for a half-rem gap. Use `orientation: ToggleGroupOrientation::Vertical` to stack items. The `vertical: true` shorthand still works.

Tab enters the group once. Arrow keys move focus along the group, Home and End jump to the edges, and Space changes selection. Set `loop_focus: false` to stop at the edges. Use `disabled: true` on the group to disable all options and exclude their values from form submission.

Install `topcoat-blocks add field checkbox_group radio_group switch` for choice cards and grouped controls. Checkbox Group includes Checkbox. Load `topcoat_foundations::JS` once as a deferred script for indeterminate checkboxes, selection limits and radio group defaults. Use a shared name and distinct values. Wrap one control and its text in `field_choice`. For radio cards pass the native value through `attrs` to avoid nesting labels.


Run `topcoat-blocks add calendar combobox` for date selection and searchable choices. Calendar supports single, multiple and range selection with ISO dates. Combobox installs `foundation_select` for shared groups and options. Use `custom_select` for rich rows or `select` for a native dropdown. Load the shared Foundations CSS and deferred JS once.
