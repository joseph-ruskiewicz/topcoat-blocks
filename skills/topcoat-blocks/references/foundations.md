---
description: "Browse Topcoat UI controls and add grouped inputs, menus, a slider, a carousel and feedback components."
---

# Foundations

The local CLI includes 30 customized controls and 19 extensions. Check `topcoat-blocks list` for the installed catalog. Choose individual modules or use `topcoat-blocks add topcoat-foundations` for all 49.

```sh
topcoat-blocks add input button field checkbox checkbox_group radio_group switch toggle textarea
topcoat-blocks add dialog alert_dialog sheet foundation_select
topcoat-blocks add dropdown_menu foundation_popover
```

Use named arguments for common options, such as `input_type: InputType::Email`, `required: true`, `invalid: true` and `placeholder: "Email"`. Keep event handlers, CSS classes and ARIA relationships in `attrs`. Install `topcoat-blocks add input input_group` for actions. Place `input_group_password_toggle()` or `input_group_copy_button()` inside an `InputGroupAlign::InlineEnd` addon. Set `type="password"` on the input for the visibility toggle. Copy reads the current field value and requires HTTPS or localhost. Dialog, Alert Dialog and Sheet support `close_on_backdrop: true`. Alert Dialog and Sheet install Dialog automatically. Import the native Select from `crate::components::foundation_select::select`. The separate Select library uses `select`. Use `topcoat ui add label` for unmodified UI controls.

Use `topcoat-blocks update input` to refresh a managed component. Preserve local edits. The CLI restores any pristine upstream file it replaced when you remove a component.

For extensions, run `topcoat-blocks add slider toast`. Serve `crate::components::topcoat_foundations::CSS` as a stylesheet and `crate::components::topcoat_foundations::JS` as a deferred script once per page.

```rust
use crate::components::{slider::slider, toast::toast};
view! {
    <div class="grid w-full gap-5">
        slider(label: "Default slider", name: "default_slider", value: 65)
        slider(
            label: "Step slider", name: "stepped", value: 40,
            step: 20, show_labels: true,
        )
        slider(
            label: "Labeled slider", name: "labeled", value: 72,
            step: 1, show_labels: true, label_step: 25,
        )
    </div>
    toast(trigger: "Show toast", message: "Draft saved")
}
```

Use input_group and button_group with labeled children. Use input_otp for codes of 1–12 characters. OtpPattern defaults to Digits and also accepts Letters or Alphanumeric. Set group_size and separator for visual grouping. Validate the unformatted code on the server. Context_menu and menubar dispatch a bubbling `menuaction` event with `detail.menu` and `detail.action`. Use one child element per carousel slide. See the [gallery](https://topcoat-blocks.dev/foundations) for install commands and live examples.

Use `button_group` for related actions like Previous and Next. Use `toggle_group` for persistent choices like text alignment. Installing `toggle_group` includes `toggle`. Import `toggle_group::toggle_group` explicitly because `toggle::toggle_group` is deprecated. Set `variant: ToggleVariant::Outline` on a toggle or the whole group. Use `spacing: 0` for joined controls and `orientation: ToggleGroupOrientation::Vertical` for a column. Arrow keys move focus and Space changes selection.

Install `topcoat-blocks add field checkbox_group radio_group switch` for choice cards and grouped controls. Checkbox Group includes Checkbox. Load `topcoat_foundations::JS` once as a deferred script for indeterminate checkboxes, selection limits and radio group defaults. Use a shared name and distinct values. Wrap one control and its text in `field_choice`. For radio cards pass the native value through `attrs` to avoid nesting labels.


Run `topcoat-blocks add calendar combobox` for date selection and searchable choices. Calendar supports single, multiple and range selection with ISO dates. Combobox installs `foundation_select` for shared groups and options. Use `custom_select` for rich rows or `select` for a native dropdown. Load the shared Foundations CSS and deferred JS once.

Use `topcoat-blocks add card avatar` for compact cards, header actions, avatar groups and status indicators. Use `range_slider` from Slider for paired bounds. Menubar installs Context Menu and its shared `menu_action`, `menu_group` and `menu_submenu` helpers. For async notifications, send `toastshow` with a message and kind to the toast region. Listen for `toastaction` to handle Undo.
