use crate::components::topcoat_foundations::*;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    icon::{icon, iconify::iconify_icon},
    tailwind,
    view::{Child, View, attributes, component, view},
};

#[route(GET "./foundations.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(JS))?)
}
#[route(GET "./foundations.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(CSS))?)
}

use crate::components::accordion::*;
use crate::components::alert::*;
use crate::components::alert_dialog::*;
use crate::components::aspect_ratio::*;
use crate::components::avatar::*;
use crate::components::badge::*;
use crate::components::breadcrumb::*;
use crate::components::button::*;
use crate::components::button_group::*;
use crate::components::card::*;
use crate::components::calendar::*;
use crate::components::combobox::*;
use crate::components::carousel::*;
use crate::components::checkbox::*;
use crate::components::checkbox_group::*;
use crate::components::collapsible::*;
use crate::components::context_menu::*;
use crate::components::dialog::*;
use crate::components::direction::*;
use crate::components::dropdown_menu::*;
use crate::components::empty::*;
use crate::components::field::*;
use crate::components::floating::{FloatingAlign, FloatingSide};
use crate::components::hover_card::*;
use crate::components::input::*;
use crate::components::input_group::*;
use crate::components::input_otp::*;
use crate::components::item::*;
use crate::components::kbd::*;
use crate::components::label::*;
use crate::components::menubar::*;
use crate::components::navigation_menu::*;
use crate::components::pagination::*;
use crate::components::popover::*;
use crate::components::progress::*;
use crate::components::radio_group::*;
use crate::components::scroll_area::*;
use crate::components::select::*;
use crate::components::separator::*;
use crate::components::sheet::*;
use crate::components::sidebar::*;
use crate::components::skeleton::*;
use crate::components::slider::*;
use crate::components::spinner::*;
use crate::components::switch::*;
use crate::components::table::*;
use crate::components::tabs::*;
use crate::components::textarea::*;
use crate::components::toast::*;
use crate::components::toggle::{toggle, ToggleSize, ToggleVariant};
use crate::components::toggle_group::*;
use crate::components::tooltip::*;
use crate::components::typography::*;

#[route(GET "./demo.css")]
async fn gallery_style(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("demo.css")))?)
}

#[route(GET "./demo.js")]
async fn demo(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(include_str!("demo.js")))?)
}

#[component]
async fn sample(cx: &Cx, name: &str, #[default] core: bool, child: Child<'_>) -> Result<impl View> {
    let registry = include_str!("../../registry.toml");
    let alias = format!("foundation_{name}");
    let module = if registry.contains(&format!("[components.{alias}]")) {
        alias
    } else {
        name.to_owned()
    };
    let customized = registry.contains(&format!("[components.{module}]"));
    let prefix = if core && !customized {
        "topcoat ui add"
    } else {
        "topcoat-blocks add"
    };
    let title = name.replace('_', " ");
    Ok(view! {
        <section class="fb-sample" id=(name)>
            <h3><a href=(format!("#{name}"))>(title)</a></h3>
            <div class="fb-preview">(child)</div>
            <button
                type="button"
                class="fb-copy"
                aria-label=(format!("Copy install command for {name}"))
            >
                <code>(format!("{prefix} {module}"))</code>
                <span>"Copy"</span>
            </button>
        </section>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let embedded = parse_query_params::<std::collections::HashMap<String, String>>(cx)
        .unwrap_or_default()
        .get("embed")
        .is_some_and(|v| v == "1");
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Foundations · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/foundations/foundations.css">
                <link rel="stylesheet" href="/foundations/demo.css">
                <script defer=(true) src="/foundations/foundations.js"></script>
                <script defer=(true) src="/foundations/demo.js"></script>
            </head>
            <body>
                <main class="fb-gallery">
                    if !embedded {
                        <nav>
                            <a href="/">"Topcoat Blocks"</a>
                            <a href="/docs?library=foundations">"Docs"</a>
                            <a href="/code/topcoat-foundations.html">"Source"</a>
                        </nav>
                        <h1>"Foundations"</h1>
                        <p>
                            "Try each control and copy its install command. Use the Topcoat CLI for unmodified controls and "
                            <a href="https://crates.io/crates/topcoat-blocks-cli">
                                "topcoat-blocks-cli"
                            </a>
                            " for customized controls and extensions. " <a href="/topcoat-blocks#cli">"CLI setup"</a>
                        </p>
                        <details>
                            <summary>"Install the agent skill"</summary>
                            <p><a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Download skill ZIP"</a></p>
                        </details>
                        <div class="fb-tools">
                            <input
                                type="search"
                                placeholder="Find a component"
                                aria-label="Find a component"
                            >
                            <a href="#built-ins">"Topcoat UI · 34"</a>
                            <a href="#extensions">"Blocks · 19"</a>
                        </div>
                        <p hidden=(true) data-no-results="">
                            "No matching components."
                        </p>
                    }
                    <div id="extensions">
                        <h2>"Topcoat Blocks"</h2>
                        <div class="fb-grid">
                            sample(
                                name: "toast",
                                <div id="toast-default" data-example="Default" class="w-full min-w-0">
                                    toast(trigger: "Show toast", message: "Draft saved")
                                </div>
                                <div id="toast-success" data-example="Success" class="w-full min-w-0" hidden=(true)>
                                    toast(trigger: "Show success", message: "Changes saved", kind: ToastKind::Success)
                                </div>
                                <div id="toast-error" data-example="Error" class="w-full min-w-0" hidden=(true)>
                                    toast(trigger: "Show error", message: "Save failed", kind: ToastKind::Error)
                                </div>
                                <div id="toast-undo" data-example="Undo action" class="w-full min-w-0" hidden=(true)>
                                    toast(trigger: "Archive draft", message: "Draft archived", action: "Undo", duration_ms: 8000)
                                    <output class="block mt-2"></output>
                                </div>
                                <div id="toast-external" data-example="Separate trigger" class="w-full min-w-0" hidden=(true)>
                                    toast_trigger(target: "export-status", label: "Show notification")
                                    toast(message: "Report ready", attrs: attributes! { id="export-status" })
                                </div>
                                <div id="toast-async" data-example="Async success or failure" class="w-full min-w-0" hidden=(true)>
                                    <div class="flex gap-3">
                                        <button type="button" data-save-demo="success">"Save draft"</button>
                                        <button type="button" data-save-demo="error">"Simulate error"</button>
                                    </div>
                                    toast(attrs: attributes! { id="save-result" })
                                </div>
                            )
                            sample(
                                name: "slider",
                                <div id="slider-default" data-example="Steps and labels" class="w-full min-w-0">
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
                                </div>
                                <div id="slider-range" data-example="Range" class="w-full min-w-0" hidden=(true)>
                                    range_slider(label: "Price", names: ("low","high"), values: (20,80), step: 5)
                                </div>
                                <div id="slider-vertical" data-example="Vertical" class="w-full min-w-0" hidden=(true)>
                                    slider(label: "Volume", name: "volume", value: 60, vertical: true)
                                </div>
                                <div id="slider-dual" data-example="Vertical range" class="w-full min-w-0" hidden=(true)>
                                    range_slider(label: "Temperature", names: ("min_temp","max_temp"), values: (10,25), min: -10, max: 40, vertical: true)
                                </div>
                                <div id="slider-disabled" data-example="Disabled" class="w-full min-w-0" hidden=(true)>
                                    slider(label: "Volume", name: "locked", value: 40, disabled: true)
                                </div>
                                <div id="slider-form" data-example="Range in a form" class="w-full min-w-0" hidden=(true)>
                                    <form data-range-form="">
                                        range_slider(label: "Budget", names: ("low","high"), values: (25,75))
                                        <button type="submit" class="border rounded px-2">"Apply"</button>
                                        <button type="reset">"Reset"</button>
                                        <output aria-live="polite"></output>
                                    </form>
                                </div>
                            )
                            sample(
                                name: "input_group",
                                <div id="group-address" data-example="Workspace address" class="w-full min-w-0">
                                    input_group(
                                        label: "Workspace address",
                                        input(placeholder: "studio", attrs: attributes! { aria-label="Workspace" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineStart,
                                            input_group_text("https://")
                                        )
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_text(".dev")
                                        )
                                    )
                                </div>
                                <div id="group-search" data-example="Search and shortcut" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Search and shortcut",
                                        input(input_type: InputType::Search, placeholder: "Search", attrs: attributes! { aria-label="Search"  accesskey="s" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineStart,
                                            icon(data: iconify_icon!("lucide:search"))
                                        )
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            kbd("S")
                                        )
                                    )
                                </div>
                                <div id="group-price" data-example="Currency dropdown" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Currency dropdown",
                                        input(placeholder: "0.00", attrs: attributes! { inputmode="decimal" aria-label="Amount" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            <select aria-label="Currency"><option>"USD"</option><option>"EUR"</option><option>"CAD"</option></select>
                                        )
                                    )
                                </div>
                                <div id="group-notes" data-example="Textarea and action" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Textarea and action",
                                        textarea(placeholder: "Write a note…", attrs: attributes! { aria-label="Notes" })
                                        input_group_addon(
                                            align: InputGroupAlign::BlockStart,
                                            "Notes"
                                        )
                                        input_group_addon(
                                            align: InputGroupAlign::BlockEnd,
                                            input_group_button(
                                                size: InputGroupButtonSize::Xs,
                                                attrs: attributes! { class="ms-auto" data-clear-notes="" },
                                                "Clear"
                                            )
                                        )
                                    )
                                </div>
                                <div id="group-password" data-example="Password with visibility toggle" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Password with visibility toggle",
                                        input(input_type: InputType::Password, autocomplete: "current-password", placeholder: "Password", attrs: attributes! { aria-label="Password" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_password_toggle()
                                        )
                                    )
                                </div>
                                <div id="group-copy" data-example="Copy button" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Copy button",
                                        input(value: "https://example.com/share/7Q2-KD9", attrs: attributes! { aria-label="Share link" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_copy_button()
                                        )
                                    )
                                </div>
                                <div id="group-combined" data-example="Password with copy and reveal" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Password with copy and reveal",
                                        input(input_type: InputType::Password, autocomplete: "new-password", value: "demo-only", attrs: attributes! { aria-label="Temporary password" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_password_toggle()
                                            input_group_copy_button()
                                        )
                                    )
                                </div>
                                <div id="group-loading" data-example="Loading and spinner" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Check username",
                                        input(value: "studio", autocomplete: "off", attrs: attributes! { aria-label="Username" })
                                        input_group_addon(
                                            input_group_text("@")
                                        )
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            <span role="status" class="text-xs" data-result=""></span>
                                            <span data-spinner="" hidden=(true)>
                                                spinner(label: "Checking username")
                                            </span>
                                            input_group_button(attrs: attributes! { data-check-user="" }, "Check")
                                        )
                                    )
                                </div>
                                <div id="group-phone" data-example="Masked phone number" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "US phone number",
                                        input_group_control(
                                            <input type="tel" data-phone="" aria-label="Phone number" autocomplete="tel-national" placeholder="(415) 555-0123">
                                        )
                                        input_group_addon(input_group_text("+1"))
                                    )
                                </div>
                                <div id="group-money" data-example="Formatted currency" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Amount in dollars",
                                        input_group_control(
                                            <input inputmode="decimal" data-money="" aria-label="Amount in USD" placeholder="0.00" value="1,250.00">
                                        )
                                        input_group_addon(input_group_text("$"))
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_text("USD")
                                        )
                                    )
                                </div>
                                <div id="group-actions" data-example="Multiple actions" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Quantity",
                                        input(input_type: InputType::Number, value: "3", attrs: attributes! { aria-label="Seats" min="1" max="99" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_text("Seats")
                                            for (step, label, glyph) in [
                                                (-1, "Remove seat", iconify_icon!("lucide:minus")),
                                                (1, "Add seat", iconify_icon!("lucide:plus")),
                                            ] {
                                                input_group_button(
                                                    size: InputGroupButtonSize::IconSm,
                                                    attrs: attributes! { aria-label=(label) data-step=(step) },
                                                    icon(data: glyph)
                                                )
                                            }
                                        )
                                    )
                                </div>
                                <div id="group-clear" data-example="Compact icon button" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Project filter",
                                        input(placeholder: "Filter projects", value: "Dashboard", attrs: attributes! { aria-label="Filter projects" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_button(
                                                size: InputGroupButtonSize::IconXs,
                                                attrs: attributes! { aria-label="Clear filter" data-clear-filter="" },
                                                icon(data: iconify_icon!("lucide:x"))
                                            )
                                        )
                                    )
                                </div>
                                <div id="group-invalid" data-example="Invalid" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Invalid",
                                        input(invalid: true, value: "12x", attrs: attributes! { aria-label="Amount" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineStart,
                                            "$"
                                        )
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            "USD"
                                        )
                                    )
                                </div>
                                <div id="group-disabled" data-example="Disabled" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Disabled",
                                        disabled: true,
                                        input(value: "25", attrs: attributes! { aria-label="Amount" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            <select aria-label="Currency"><option>"USD"</option><option>"EUR"</option></select>
                                        )
                                    )
                                </div>
                                <div id="group-rtl" data-example="Right to left" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Right to left",
                                        attrs: attributes! { dir="rtl" },
                                        input(value: "١٢٣٤٥", attrs: attributes! { aria-label="رمز" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_copy_button()
                                        )
                                        input_group_addon(
                                            align: InputGroupAlign::InlineStart,
                                            "رمز"
                                        )
                                    )
                                </div>
                            )
                            sample(
                                name: "button_group",
                                <div id="button_group-basic" data-example="Previous and next" class="min-w-0 max-w-full">
                                    button_group(
                                        label: "Pages",
                                        button(variant: ButtonVariant::Outline, attrs: attributes! { data-page-step="-1" }, "Previous")
                                        button_group_text(<output>"2 / 5"</output>)
                                        button(variant: ButtonVariant::Outline, attrs: attributes! { data-page-step="1" }, "Next")
                                    )
                                </div>
                                <div id="button_group-vertical" data-example="Vertical zoom controls" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Zoom",
                                        orientation: ButtonGroupOrientation::Vertical,
                                        button(
                                            variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                            attrs: attributes! { aria-label="Zoom in" data-zoom="10" },
                                            icon(data: iconify_icon!("lucide:plus"))
                                        )
                                        button(variant: ButtonVariant::Outline, attrs: attributes! { aria-label="Reset zoom" data-zoom="0" class="min-w-20" }, "100%")
                                        button(
                                            variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                            attrs: attributes! { aria-label="Zoom out" data-zoom="-10" },
                                            icon(data: iconify_icon!("lucide:minus"))
                                        )
                                    )
                                </div>
                                <div id="button_group-icons" data-example="Cut, copy and paste" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Edit selection",
                                        button(
                                            variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                            attrs: attributes! { aria-label="Cut" data-edit="cut" },
                                            icon(data: iconify_icon!("lucide:scissors"))
                                        )
                                        button(
                                            variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                            attrs: attributes! { aria-label="Copy" data-edit="copy" },
                                            icon(data: iconify_icon!("lucide:copy"))
                                        )
                                        button(
                                            variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                            attrs: attributes! { aria-label="Paste" data-edit="paste" },
                                            icon(data: iconify_icon!("lucide:clipboard"))
                                        )
                                    )
                                    <p class="mt-3 text-sm"><output data-clip="">"Sample text"</output></p>
                                </div>
                                <div id="button_group-sizes" data-example="Sizes" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid justify-items-center gap-3">
                                        for (size, label) in [
                                            (ButtonSize::Xs, "Extra small"), (ButtonSize::Sm, "Small"),
                                            (ButtonSize::Md, "Default"), (ButtonSize::Lg, "Large"),
                                        ] {
                                            button_group(
                                                label: label,
                                                button(size: size, variant: ButtonVariant::Outline, "Back")
                                                button(size: size, variant: ButtonVariant::Outline, (label))
                                            )
                                        }
                                    </div>
                                </div>
                                <div id="button_group-nested" data-example="Nested toolbar" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Document actions",
                                        button_group(
                                            label: "History",
                                            button(
                                                variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                                attrs: attributes! { aria-label="Undo" },
                                                icon(data: iconify_icon!("lucide:undo-2"))
                                            )
                                            button(
                                                variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                                attrs: attributes! { aria-label="Redo" },
                                                icon(data: iconify_icon!("lucide:redo-2"))
                                            )
                                        )
                                        button_group(
                                            label: "Document",
                                            button(
                                                variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                                attrs: attributes! { aria-label="Print" },
                                                icon(data: iconify_icon!("lucide:printer"))
                                            )
                                            button(
                                                variant: ButtonVariant::Outline, size: ButtonSize::Icon,
                                                attrs: attributes! { aria-label="Download" },
                                                icon(data: iconify_icon!("lucide:download"))
                                            )
                                        )
                                    )
                                </div>
                                <div id="button_group-separator" data-example="Separator" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Draft actions",
                                        button(variant: ButtonVariant::Secondary, "Edit")
                                        button_group_separator()
                                        button(variant: ButtonVariant::Secondary, "Duplicate")
                                    )
                                </div>
                                <div id="button_group-split" data-example="Split button" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Save options",
                                        button("Save")
                                        button_group_separator()
                                        dropdown_menu_trigger(
                                            target: "save-options",
                                            attrs: attributes! {
                                                aria-label="More save options"
                                                class=(button_variants(ButtonVariant::Primary, ButtonSize::Icon))
                                            },
                                            icon(data: iconify_icon!("lucide:chevron-down"))
                                        )
                                    )
                                    dropdown_menu_content(
                                        id: "save-options", align: FloatingAlign::End,
                                        dropdown_menu_item(close: Some("save-options"), "Save as draft")
                                        dropdown_menu_item(close: Some("save-options"), "Save a copy")
                                    )
                                </div>
                                <div id="button_group-input" data-example="Search with an input" class="min-w-0 max-w-full" hidden=(true)>
                                    <form data-project-search="">
                                        button_group(
                                            label: "Project search",
                                            input(input_type: InputType::Search, placeholder: "Search projects", attrs: attributes! { aria-label="Project name" })
                                            button(button_type: ButtonType::Submit, "Search")
                                        )
                                        <output class="mt-2 block text-sm">"Atlas, Studio, North"</output>
                                    </form>
                                </div>
                                <div id="button_group-input-group" data-example="URL with copy and open" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Documentation link",
                                        input_group(
                                            label: "Address",
                                            input(value: "https://topcoat-blocks.dev/docs/start", readonly: true, attrs: attributes! { aria-label="Documentation URL" })
                                            input_group_addon(align: InputGroupAlign::InlineEnd, input_group_copy_button())
                                        )
                                        <a href="https://topcoat-blocks.dev/docs/start" target="_blank" rel="noopener"
                                            class=(button_variants(ButtonVariant::Outline, ButtonSize::Md))>"Open"</a>
                                    )
                                </div>
                                <div id="button_group-dropdown" data-example="Dropdown menu" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Message actions",
                                        button(variant: ButtonVariant::Outline, "Reply")
                                        dropdown_menu_trigger(
                                            target: "message-actions",
                                            attrs: attributes! { class=(button_variants(ButtonVariant::Outline, ButtonSize::Md)) },
                                            "More"
                                            icon(data: iconify_icon!("lucide:chevron-down"))
                                        )
                                    )
                                    dropdown_menu_content(
                                        id: "message-actions", align: FloatingAlign::End,
                                        dropdown_menu_item(close: Some("message-actions"), "Forward")
                                        dropdown_menu_item(close: Some("message-actions"), "Archive")
                                    )
                                </div>
                                <div id="button_group-select" data-example="Export format" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Export data",
                                        select(
                                            attrs: attributes! { aria-label="Export format" },
                                            <option>"CSV"</option>
                                            <option>"JSON"</option>
                                        )
                                        button(attrs: attributes! { data-export="" }, "Export")
                                    )
                                </div>
                                <div id="button_group-popover" data-example="Filter popover" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Project filters",
                                        popover_trigger(
                                            target: "project-filters",
                                            attrs: attributes! { class=(button_variants(ButtonVariant::Outline, ButtonSize::Md)) },
                                            "Filters"
                                        )
                                        button(variant: ButtonVariant::Outline, attrs: attributes! { data-reset-filter="" }, "Reset")
                                    )
                                    popover_content(
                                        id: "project-filters",
                                        <label class="flex items-center gap-2">
                                            checkbox()
                                            "Active projects only"
                                        </label>
                                    )
                                </div>
                                <div id="button_group-disabled" data-example="Disabled action" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Pages",
                                        button(variant: ButtonVariant::Outline, disabled: true, "Previous")
                                        button(variant: ButtonVariant::Outline, "Next")
                                    )
                                </div>
                                <div id="button_group-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "التنقل",
                                        attrs: attributes! { dir="rtl" lang="ar" },
                                        button(variant: ButtonVariant::Outline, "السابق")
                                        button(variant: ButtonVariant::Outline, "التالي")
                                    )
                                </div>
                            )
                            sample(
                                name: "calendar",
                                <div id="calendar-single" data-example="Single date" class="min-w-0 w-full">
                                    calendar(name: "date", label: "Choose a date", show_today: true)
                                </div>
                                <div id="calendar-multiple" data-example="Multiple dates" class="min-w-0 w-full" hidden=(true)>
                                    calendar(mode: CalendarMode::Multiple, name: "dates", selected: "2027-03-04,2027-03-12,2027-03-18")
                                </div>
                                <div id="calendar-range" data-example="Date range" class="min-w-0 w-full" hidden=(true)>
                                    calendar(mode: CalendarMode::Range, name: "stay", selected: "2027-03-09,2027-03-14")
                                </div>
                                <div id="calendar-months" data-example="Two months" class="min-w-0 w-full" hidden=(true)>
                                    calendar(mode: CalendarMode::Range, months: 2, selected: "2027-03-27,2027-04-03")
                                </div>
                                <div id="calendar-dropdown" data-example="Month and year" class="min-w-0 w-full" hidden=(true)>
                                    calendar(dropdown: true, show_today: true, week_start: 1)
                                </div>
                                <div id="calendar-bounds" data-example="Min and max dates" class="min-w-0 w-full" hidden=(true)>
                                    calendar(min: "2027-03-08", max: "2027-03-24", selected: "2027-03-12")
                                </div>
                                <div id="calendar-weekdays" data-example="Weekdays only" class="min-w-0 w-full" hidden=(true)>
                                    calendar(disable_weekends: true, week_start: 1, label: "Work days")
                                </div>
                                <div id="calendar-booked" data-example="Booked dates" class="min-w-0 w-full" hidden=(true)>
                                    calendar(
                                        mode: CalendarMode::Range, month: "2027-03",
                                        disabled_dates: "2027-03-05,2027-03-06,2027-03-18,2027-03-19",
                                        label: "Available nights"
                                    )
                                </div>
                                <div id="calendar-custom" data-example="Custom day content" class="min-w-0 w-full" hidden=(true)>
                                    calendar(
                                        month: "2027-03", label: "Nightly rates",
                                        calendar_day(date: "2027-03-08", label: "85 dollars", "$85")
                                        calendar_day(date: "2027-03-09", label: "95 dollars", "$95")
                                        calendar_day(date: "2027-03-10", label: "89 dollars", "$89")
                                    )
                                </div>
                                <div id="calendar-time" data-example="Date and time" class="min-w-0 w-full" hidden=(true)>
                                    <div class="grid justify-items-center gap-3">
                                        calendar(name: "appointment", label: "Appointment date")
                                        <label class="flex items-center gap-3">"Time" <input type="time" name="time" value="09:30"></label>
                                    </div>
                                </div>
                                <div id="calendar-locale" data-example="Localized weekdays" class="min-w-0 w-full" hidden=(true)>
                                    calendar(locale: "fr-FR", week_start: 1, label: "Date de départ", month: "2027-03")
                                </div>
                                <div id="calendar-disabled" data-example="Disabled" class="min-w-0 w-full" hidden=(true)>
                                    calendar(disabled: true, selected: "2027-03-13")
                                </div>
                                <div id="calendar-rtl" data-example="Right to left" class="min-w-0 w-full" hidden=(true)>
                                    calendar(locale: "ar", week_start: 6, attrs: attributes! { dir="rtl" lang="ar" }, label: "التاريخ")
                                </div>
                                <div id="calendar-presets" data-example="Quick dates" class="w-full min-w-0" hidden=(true)>
                                    calendar(
                                        label: "Due date", name: "due", show_today: true,
                                        calendar_preset(label: "Tomorrow", start: 1)
                                        calendar_preset(label: "In a week", start: 7)
                                    )
                                </div>
                                <div id="calendar-periods" data-example="Range presets" class="w-full min-w-0" hidden=(true)>
                                    calendar(
                                        label: "Reporting period", mode: CalendarMode::Range, name: "period",
                                        calendar_preset(label: "Last 7 days", start: -6, end: Some(0))
                                        calendar_preset(label: "Next 14 days", start: 1, end: Some(14))
                                    )
                                </div>
                                <div id="calendar-zone" data-example="Time zone" class="w-full min-w-0" hidden=(true)>
                                    <p class="text-sm mb-2">"Tokyo · Japan Standard Time"</p>
                                    calendar(time_zone: "Asia/Tokyo", name: "arrival", show_today: true)
                                </div>
                            )
                            sample(
                                name: "combobox",
                                <div id="combobox-default" data-example="Searchable popup" class="min-w-0 w-full max-w-72">
                                    combobox(
                                        label: "Fruit", name: "fruit", placeholder: "Find a fruit…",
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                </div>
                                <div id="combobox-inline" data-example="Inline list" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", inline: true,
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                </div>
                                <div id="combobox-multi" data-example="Multiple selection" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", multiple: true, name: "fruit",
                                        select_option(value: "apple", label: "Apple", selected: true)
                                        select_option(value: "mango", label: "Mango", selected: true)
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                    )
                                </div>
                                <div id="combobox-clear" data-example="Clear button" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", selected: "banana", clearable: true,
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                </div>
                                <div id="combobox-groups" data-example="Grouped results" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Produce",
                                        select_group(
                                            label: "Fruit",
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                        select_group(
                                            label: "Vegetables",
                                            select_option(value: "carrot", label: "Carrot")
                                            select_option(value: "kale", label: "Kale")
                                            select_option(value: "onion", label: "Onion")
                                        )
                                    )
                                </div>
                                <div id="combobox-rich" data-example="Custom rows and keywords" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Assignee", placeholder: "Search name or team…",
                                        select_option(value: "avery", label: "Avery", keywords: "Design",
                                            <span class="grid"><strong>"Avery"</strong><span class="text-xs text-muted-foreground">"Design"</span></span>
                                        )
                                        select_option(value: "sam", label: "Sam", keywords: "Engineering",
                                            <span class="grid"><strong>"Sam"</strong><span class="text-xs text-muted-foreground">"Engineering"</span></span>
                                        )
                                        select_option(value: "cleo", label: "Cleo", keywords: "Research",
                                            <span class="grid"><strong>"Cleo"</strong><span class="text-xs text-muted-foreground">"Research"</span></span>
                                        )
                                    )
                                </div>
                                <div id="combobox-icons" data-example="Options with icons" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Folder",
                                        select_option(value: "inbox", label: "Inbox", icon(data: iconify_icon!("lucide:inbox")) "Inbox")
                                        select_option(value: "archive", label: "Archive", icon(data: iconify_icon!("lucide:archive")) "Archive")
                                        select_option(value: "trash", label: "Trash", icon(data: iconify_icon!("lucide:trash-2")) "Trash")
                                    )
                                </div>
                                <div id="combobox-auto" data-example="Auto highlight" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", auto_highlight: true, inline: true,
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                </div>
                                <div id="combobox-manual" data-example="Manual highlight" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", auto_highlight: false,
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                </div>
                                <div id="combobox-empty" data-example="Empty results" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", empty: "No matching fruit", placeholder: "Try pear…", inline: true,
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                </div>
                                <div id="combobox-input" data-example="Input Group" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    input_group(
                                        label: "Project lookup",
                                        input_group_control(
                                            combobox(
                                                label: "Project", placeholder: "Find a project…",
                                                select_option(value: "atlas", label: "Atlas")
                                                select_option(value: "north", label: "North")
                                                select_option(value: "studio", label: "Studio")
                                            )
                                        )
                                        input_group_addon(
                                            align: InputGroupAlign::InlineStart,
                                            icon(data: iconify_icon!("lucide:search"))
                                        )
                                    )
                                </div>
                                <div id="combobox-option" data-example="Disabled option" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Plan",
                                        select_option(value: "starter", label: "Starter")
                                        select_option(value: "team", label: "Team", disabled: true)
                                        select_option(value: "pro", label: "Pro")
                                    )
                                </div>
                                <div id="combobox-disabled" data-example="Disabled" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", disabled: true, selected: "cherry",
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                </div>
                                <div id="combobox-invalid" data-example="Invalid" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "Fruit", invalid: true,
                                        select_option(value: "apple", label: "Apple")
                                        select_option(value: "banana", label: "Banana")
                                        select_option(value: "cherry", label: "Cherry")
                                        select_option(value: "mango", label: "Mango")
                                    )
                                    <p class="mt-2 text-sm text-destructive">"Select a result from the list."</p>
                                </div>
                                <div id="combobox-form" data-example="Required form" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').value = new FormData(this).get('fruit')">
                                        combobox(
                                            label: "Fruit", name: "fruit", required: true,
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "cherry", label: "Cherry")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                        <div class="flex gap-3">
                                            <button type="submit" class="rounded-md border border-border px-3 py-1">"Confirm"</button>
                                            <button type="reset">"Reset"</button>
                                        </div>
                                        <output></output>
                                    </form>
                                </div>
                                <div id="combobox-rtl" data-example="Right to left" class="min-w-0 w-full max-w-72" hidden=(true)>
                                    combobox(
                                        label: "فاكهة", attrs: attributes! { dir="rtl" lang="ar" }, placeholder: "بحث…",
                                        select_option(value: "تفاح", label: "تفاح")
                                        select_option(value: "موز", label: "موز")
                                        select_option(value: "كرز", label: "كرز")
                                    )
                                </div>
                            )
                            sample(
                                name: "checkbox_group",
                                <div id="checkbox_group-default" data-example="Default" class="min-w-0 max-w-full">
                                    checkbox_group(
                                        label: "Topics", name: "interests",
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "design", checked: true)
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "engineering")
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "research")
                                            <span>"Research"</span>
                                        </label>
                                    )
                                </div>
                                <div id="checkbox_group-all" data-example="Select all" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Topics", name: "sections",
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(select_all: true)
                                            <span>"Select all"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "design", checked: true)
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "engineering")
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "research")
                                            <span>"Research"</span>
                                        </label>
                                    )
                                </div>
                                <div id="checkbox_group-min" data-example="Minimum selection" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid gap-3">
                                        field_description("Select at least two topics.")
                                        checkbox_group(
                                            label: "Topics", name: "min-topics", min: 2,
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "design", checked: true)
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "engineering")
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "research")
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                </div>
                                <div id="checkbox_group-max" data-example="Maximum selection" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid gap-3">
                                        field_description("Choose up to two topics.")
                                        checkbox_group(
                                            label: "Topics", name: "max-topics", max: 2,
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "design", checked: true)
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "engineering")
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "research")
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                </div>
                                <div id="checkbox_group-range" data-example="Selection range" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid gap-3">
                                        field_description("Choose one or two topics.")
                                        checkbox_group(
                                            label: "Topics", name: "range", min: 1, max: 2,
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "design", checked: true)
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "engineering")
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "research")
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                </div>
                                <div id="checkbox_group-disabled" data-example="Disabled option" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Topics", name: "limited",
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(select_all: true)
                                            <span>"Select all"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "design", checked: true)
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "engineering")
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "research", disabled: true)
                                            <span>"Research"</span>
                                        </label>
                                    )
                                </div>
                                <div id="checkbox_group-disabled-group" data-example="Disabled group" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Topics", name: "locked", disabled: true,
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "design", checked: true)
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "engineering")
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(value: "research")
                                            <span>"Research"</span>
                                        </label>
                                    )
                                </div>
                                <div id="checkbox_group-cards" data-example="Choice cards" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Storage", name: "services",
                                        field_choice(
                                            checkbox(value: "backup", attrs: attributes! { aria-describedby="backup-help" })
                                            <span class="grid min-w-0 gap-1">
                                                <strong>"Cloud backup"</strong>
                                                <span id="backup-help" class="text-xs text-muted-foreground">"Save files nightly"</span>
                                            </span>
                                        )
                                        field_choice(
                                            checkbox(value: "local", attrs: attributes! { aria-describedby="local-help" })
                                            <span class="grid min-w-0 gap-1">
                                                <strong>"Offline access"</strong>
                                                <span id="local-help" class="text-xs text-muted-foreground">"Keep files on this device"</span>
                                            </span>
                                        )
                                    )
                                </div>
                                <div id="checkbox_group-table" data-example="Table row selection" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Files", name: "project-files",
                                        <table class="w-full text-sm">
                                            <thead><tr class="border-b border-border">
                                                <th class="p-2">checkbox(select_all: true, attrs: attributes! { aria-label="Select all files" })</th>
                                                <th class="p-2 text-start">"File"</th>
                                            </tr></thead>
                                            <tbody>
                                                for file in ["Notes.md", "Design.svg", "Budget.csv"] {
                                                    <tr class="border-b border-border has-[:checked]:bg-primary/5">
                                                        <td class="p-2">checkbox(value: file, attrs: attributes! { aria-label=(file) })</td>
                                                        <td class="p-2">(file)</td>
                                                    </tr>
                                                }
                                            </tbody>
                                        </table>
                                    )
                                </div>
                                <div id="checkbox_group-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                    <div dir="rtl" lang="ar">
                                        checkbox_group(
                                            label: "المواضيع", name: "ar-topics",
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(select_all: true)
                                                <span>"تحديد الكل"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "design")
                                                <span>"التصميم"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "research")
                                                <span>"البحث"</span>
                                            </label>
                                        )
                                    </div>
                                </div>
                            )
                            sample(
                                name: "toggle_group",
                                <div id="toggle_group-alignment" data-example="Text alignment" class="min-w-0 max-w-full">
                                    toggle_group(
                                        name: "alignment", label: "Text alignment",
                                        required: true, size: ToggleSize::Sm, variant: ToggleVariant::Outline, spacing: 0,
                                        toggle(value: "left", checked: true, "Left")
                                        toggle(value: "center", "Center")
                                        toggle(value: "right", "Right")
                                    )
                                </div>
                                <div id="toggle_group-optional" data-example="Single · optional" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "optional", label: "Time range",
                                        toggle(value: "day", "Day")
                                        toggle(value: "week", "Week")
                                        toggle(value: "month", "Month")
                                    )
                                </div>
                                <div id="toggle_group-multiple" data-example="Multiple" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "multiple", label: "Formatting",
                                        mode: ToggleGroupMode::Multiple,
                                        toggle(value: "bold", checked: true, attrs: attributes! { aria-label="Bold" }, icon(data: iconify_icon!("lucide:bold")))
                                        toggle(value: "italic", attrs: attributes! { aria-label="Italic" }, icon(data: iconify_icon!("lucide:italic")))
                                        toggle(value: "underline", attrs: attributes! { aria-label="Underline" }, icon(data: iconify_icon!("lucide:underline")))
                                    )
                                </div>
                                <div id="toggle_group-required-many" data-example="Multiple · required" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "required-many", label: "Channels",
                                        mode: ToggleGroupMode::Multiple, required: true, size: ToggleSize::Sm,
                                        toggle(value: "email", checked: true, "Email")
                                        toggle(value: "sms", "SMS")
                                        toggle(value: "push", "Push")
                                    )
                                </div>
                                <div id="toggle_group-outline" data-example="Outline" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "outline", label: "Calls",
                                        variant: ToggleVariant::Outline,
                                        toggle(value: "all", checked: true, "All")
                                        toggle(value: "missed", "Missed")
                                    )
                                </div>
                                <div id="toggle_group-sizes" data-example="Sizes" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid justify-items-center gap-3">
                                        toggle_group(
                                            name: "sizes-Sm", label: "Small",
                                            variant: ToggleVariant::Outline, size: ToggleSize::Sm,
                                            toggle(value: "day", checked: true, "Day")
                                            toggle(value: "week", "Week")
                                        )
                                        toggle_group(
                                            name: "sizes-Md", label: "Medium",
                                            variant: ToggleVariant::Outline, size: ToggleSize::Md,
                                            toggle(value: "day", checked: true, "Day")
                                            toggle(value: "week", "Week")
                                        )
                                        toggle_group(
                                            name: "sizes-Lg", label: "Large",
                                            variant: ToggleVariant::Outline, size: ToggleSize::Lg,
                                            toggle(value: "day", checked: true, "Day")
                                            toggle(value: "week", "Week")
                                        )
                                    </div>
                                </div>
                                <div id="toggle_group-connected" data-example="Connected" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "connected", label: "Layout",
                                        variant: ToggleVariant::Outline, spacing: 0,
                                        toggle(value: "list", checked: true, "List")
                                        toggle(value: "grid", "Grid")
                                        toggle(value: "map", "Map")
                                    )
                                </div>
                                <div id="toggle_group-spacing" data-example="Spacing" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "spacing", label: "Shirt size",
                                        variant: ToggleVariant::Outline, spacing: 3, size: ToggleSize::Sm,
                                        toggle(value: "xs", "XS")
                                        toggle(value: "s", checked: true, "S")
                                        toggle(value: "m", "M")
                                        toggle(value: "l", "L")
                                    )
                                </div>
                                <div id="toggle_group-vertical" data-example="Vertical" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "vertical", label: "View",
                                        variant: ToggleVariant::Outline, orientation: ToggleGroupOrientation::Vertical, spacing: 0,
                                        toggle(value: "list", checked: true, "List")
                                        toggle(value: "grid", "Grid")
                                        toggle(value: "board", "Board")
                                    )
                                </div>
                                <div id="toggle_group-icons" data-example="Icon with text" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "icons", label: "Display",
                                        variant: ToggleVariant::Outline,
                                        toggle(value: "list", checked: true, icon(data: iconify_icon!("lucide:list")) "List")
                                        toggle(value: "grid", icon(data: iconify_icon!("lucide:grid-2x2")) "Grid")
                                    )
                                </div>
                                <div id="toggle_group-disabled" data-example="Disabled option" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "disabled", label: "Theme",
                                        required: true, size: ToggleSize::Sm,
                                        toggle(value: "light", checked: true, "Light")
                                        toggle(value: "dark", disabled: true, "Dark")
                                        toggle(value: "auto", "Auto")
                                    )
                                </div>
                                <div id="toggle_group-disabled-group" data-example="Disabled group" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "disabled-group", label: "Billing period",
                                        variant: ToggleVariant::Outline, disabled: true,
                                        toggle(value: "day", checked: true, "Day")
                                        toggle(value: "week", "Week")
                                    )
                                </div>
                                <div id="toggle_group-weight" data-example="Live font weight" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid justify-items-center gap-4">
                                        toggle_group(
                                            name: "weight", label: "Font weight", required: true,
                                            variant: ToggleVariant::Outline, size: ToggleSize::Sm, spacing: 0,
                                            attrs: attributes! { onchange="this.nextElementSibling.style.fontWeight = this.querySelector(':checked').value" },
                                            toggle(value: "300", "Light")
                                            toggle(value: "400", checked: true, "Normal")
                                            toggle(value: "500", "Medium")
                                            toggle(value: "700", "Bold")
                                        )
                                        <p class="text-xl font-normal">"The quick brown fox"</p>
                                    </div>
                                </div>
                                <div id="toggle_group-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        name: "rtl", label: "الفترة",
                                        variant: ToggleVariant::Outline, spacing: 0,
                                        attrs: attributes! { dir="rtl" lang="ar" },
                                        toggle(value: "يوم", checked: true, "يوم")
                                        toggle(value: "أسبوع", "أسبوع")
                                        toggle(value: "شهر", "شهر")
                                    )
                                </div>
                            )
                            sample(
                                name: "input_otp",
                                <div id="otp-digits" data-example="Digits only">
                                    input_otp(
                                        label: "Verification code",
                                        name: "code",
                                        placeholder: "000000"
                                    )
                                </div>
                                <div id="otp-grouped" data-example="With separator" hidden=(true)>
                                    input_otp(
                                        label: "Grouped code",
                                        name: "grouped",
                                        group_size: 3,
                                        placeholder: "000000"
                                    )
                                </div>
                                <div id="otp-pin" data-example="Four-digit PIN" hidden=(true)>
                                    input_otp(
                                        label: "PIN",
                                        name: "pin",
                                        digits: 4,
                                        placeholder: "0000"
                                    )
                                </div>
                                <div id="otp-alphanumeric" data-example="Alphanumeric" hidden=(true)>
                                    input_otp(
                                        label: "Access code",
                                        name: "access",
                                        group_size: 2,
                                        pattern: OtpPattern::Alphanumeric,
                                        placeholder: "A7B2C9"
                                    )
                                </div>
                                <div id="otp-letters" data-example="Letters only" hidden=(true)>
                                    input_otp(
                                        label: "Letter code",
                                        name: "letters",
                                        pattern: OtpPattern::Letters,
                                        placeholder: "ABCDEF"
                                    )
                                </div>
                                <div id="otp-custom" data-example="Custom separator" hidden=(true)>
                                    input_otp(
                                        label: "Custom code",
                                        name: "custom",
                                        group_size: 2,
                                        separator: "·",
                                        placeholder: "000000"
                                    )
                                </div>
                                <div id="otp-optional" data-example="Optional referral code" hidden=(true)>
                                    input_otp(label: "Referral code", name: "referral", required: false, pattern: OtpPattern::Alphanumeric, placeholder: "JOIN24")
                                </div>
                                <div id="otp-disabled" data-example="Disabled" hidden=(true)>
                                    input_otp(
                                        label: "Disabled code",
                                        name: "disabled_code",
                                        disabled: true,
                                        value: "123456"
                                    )
                                </div>
                                <div id="otp-invalid" data-example="Invalid" hidden=(true)>
                                    input_otp(
                                        label: "Invalid code",
                                        name: "invalid_code",
                                        invalid: true,
                                        value: "123456",
                                        attrs: attributes! { aria-describedby="otp-error" }
                                    )
                                    <p id="otp-error" class="mt-2 text-sm text-destructive">"This code has expired. Request a new one."</p>
                                </div>
                            )
                            sample(
                                name: "collapsible",
                                <div id="collapsible-default" data-example="Shipping options" class="w-full min-w-0">
                                    collapsible(
                                        title: "Shipping options",
                                        open: true,
                                        <dl class="grid gap-3 py-3 text-sm">
                                            for (method, time, price) in [
                                                ("Standard", "3–5 business days", "Free"),
                                                ("Express", "1–2 business days", "$12"),
                                                ("Overnight", "Next business day", "$24"),
                                            ] {
                                                <div class="flex items-center justify-between gap-4">
                                                    <dt>
                                                        <strong>(method)</strong>
                                                        <span class="block text-muted-foreground">(time)</span>
                                                    </dt>
                                                    <dd>(price)</dd>
                                                </div>
                                            }
                                        </dl>
                                    )
                                </div>
                                <div id="collapsible-controlled" data-example="Controlled settings" class="w-full min-w-0" hidden=(true)>
                                    <div data-settings="">
                                        <button type="button" aria-controls="preferences" aria-expanded="false" class="rounded border px-3 py-1">"Show settings"</button>
                                        collapsible(
                                            title: "Notifications", attrs: attributes! { id="preferences" },
                                            <label><input type="checkbox" checked=(true)>" Email updates"</label>
                                        )
                                    </div>
                                </div>
                                <div id="collapsible-tree" data-example="Nested file tree" class="w-full min-w-0" hidden=(true)>
                                    collapsible(
                                        title: "Project", open: true,
                                        <div class="ps-4">
                                            collapsible(title: "src", <p class="ps-4">"main.rs"</p> <p class="ps-4">"lib.rs"</p>)
                                            <p>"Cargo.toml"</p>
                                        </div>
                                    )
                                </div>
                            )
                            sample(
                                name: "context_menu",
                                <div id="context_menu-default" data-example="Default" class="w-full min-w-0">
                                    context_menu(
                                        label: "Right-click or tap",
                                        actions: &["Open", "Duplicate", "Archive"]
                                    )
                                </div>
                                <div id="context_menu-shortcuts" data-example="Icons and shortcuts" class="w-full min-w-0" hidden=(true)>
                                    context_menu(
                                        label: "Right-click or tap",
                                        menu_action(value: "new", label: "New", shortcut: "Alt+N", icon(data: iconify_icon!("lucide:plus")))
                                        menu_action(value: "save", label: "Save", shortcut: "Alt+S", icon(data: iconify_icon!("lucide:save")))
                                    )
                                </div>
                                <div id="context_menu-groups" data-example="Groups and disabled actions" class="w-full min-w-0" hidden=(true)>
                                    context_menu(
                                        label: "Right-click or tap",
                                        menu_group(label: "Document",
                                            menu_action(value: "open", label: "Open")
                                            menu_action(value: "lock", label: "Locked", disabled: true)
                                        )
                                        menu_group(label: "Manage",
                                            menu_action(value: "delete", label: "Delete", destructive: true)
                                        )
                                    )
                                </div>
                                <div id="context_menu-submenu" data-example="Submenu" class="w-full min-w-0" hidden=(true)>
                                    context_menu(
                                        label: "Right-click or tap",
                                        menu_submenu(label: "Export",
                                            menu_action(value: "pdf", label: "PDF")
                                            menu_action(value: "png", label: "PNG")
                                        )
                                        menu_action(value: "print", label: "Print")
                                    )
                                </div>
                                <div id="context_menu-checks" data-example="Checkboxes" class="w-full min-w-0" hidden=(true)>
                                    context_menu(
                                        label: "Right-click or tap",
                                        menu_action(value: "grid", label: "Grid", checked: Some(true))
                                        menu_action(value: "guides", label: "Guides", checked: Some(false))
                                    )
                                </div>
                                <div id="context_menu-radio" data-example="Radio group" class="w-full min-w-0" hidden=(true)>
                                    context_menu(
                                        label: "Right-click or tap",
                                        menu_action(value: "list", label: "List", radio_group: "layout", checked: Some(true))
                                        menu_action(value: "tiles", label: "Tiles", radio_group: "layout")
                                    )
                                </div>
                            )
                            sample(
                                name: "menubar",
                                <div id="menubar-default" data-example="Default" class="w-full min-w-0">
                                    menubar(
                                        label: "Document",
                                        menus: &[
                                            ("File", &["New", "Open", "Save"]),
                                            ("Edit", &["Cut", "Copy", "Paste"]),
                                            ("View", &["Zoom in", "Zoom out", "Actual size"]),
                                            ("Help", &["Keyboard shortcuts", "About"]),
                                        ]
                                    )
                                </div>
                                <div id="menubar-shortcuts" data-example="Icons and shortcuts" class="w-full min-w-0" hidden=(true)>
                                    menubar(
                                        label: "Workspace",
                                        menubar_menu(label: "View",
                                            menu_action(value: "new", label: "New", shortcut: "Alt+N", icon(data: iconify_icon!("lucide:plus")))
                                            menu_action(value: "save", label: "Save", shortcut: "Alt+S", icon(data: iconify_icon!("lucide:save")))
                                        )
                                        menubar_menu(label: "Help", menu_action(value: "help", label: "Documentation"))
                                    )
                                </div>
                                <div id="menubar-groups" data-example="Groups and disabled actions" class="w-full min-w-0" hidden=(true)>
                                    menubar(
                                        label: "Workspace",
                                        menubar_menu(label: "View",
                                            menu_group(label: "Document",
                                                menu_action(value: "open", label: "Open")
                                                menu_action(value: "lock", label: "Locked", disabled: true)
                                            )
                                            menu_group(label: "Manage",
                                                menu_action(value: "delete", label: "Delete", destructive: true)
                                            )
                                        )
                                        menubar_menu(label: "Help", menu_action(value: "help", label: "Documentation"))
                                    )
                                </div>
                                <div id="menubar-submenu" data-example="Submenu" class="w-full min-w-0" hidden=(true)>
                                    menubar(
                                        label: "Workspace",
                                        menubar_menu(label: "View",
                                            menu_submenu(label: "Export",
                                                menu_action(value: "pdf", label: "PDF")
                                                menu_action(value: "png", label: "PNG")
                                            )
                                            menu_action(value: "print", label: "Print")
                                        )
                                        menubar_menu(label: "Help", menu_action(value: "help", label: "Documentation"))
                                    )
                                </div>
                                <div id="menubar-checks" data-example="Checkboxes" class="w-full min-w-0" hidden=(true)>
                                    menubar(
                                        label: "Workspace",
                                        menubar_menu(label: "View",
                                            menu_action(value: "grid", label: "Grid", checked: Some(true))
                                            menu_action(value: "guides", label: "Guides", checked: Some(false))
                                        )
                                        menubar_menu(label: "Help", menu_action(value: "help", label: "Documentation"))
                                    )
                                </div>
                                <div id="menubar-radio" data-example="Radio group" class="w-full min-w-0" hidden=(true)>
                                    menubar(
                                        label: "Workspace",
                                        menubar_menu(label: "View",
                                            menu_action(value: "list", label: "List", radio_group: "layout", checked: Some(true))
                                            menu_action(value: "tiles", label: "Tiles", radio_group: "layout")
                                        )
                                        menubar_menu(label: "Help", menu_action(value: "help", label: "Documentation"))
                                    )
                                </div>
                            )
                            sample(
                                name: "empty",
                                <div id="empty-default" data-example="Default" class="w-full min-w-0">
                                    empty(
                                        title: "No drafts",
                                        description: "New drafts will appear here."
                                    )
                                </div>
                                <div id="empty-search" data-example="Reset search" class="w-full min-w-0" hidden=(true)>
                                    <div data-project-results="">
                                        <input type="search" aria-label="Search projects" class="border p-2 w-full mb-2 rounded" value="Atlas">
                                        empty(
                                            empty_media(icon(data: iconify_icon!("lucide:search")))
                                            empty_header(<strong>"No matching projects"</strong><p>"Try a different name."</p>)
                                            empty_actions(<button type="button" data-reset-search="">"Clear search"</button>)
                                        )
                                        <output hidden=(true)>"All projects · Meadow, Horizon"</output>
                                    </div>
                                </div>
                                <div id="empty-upload" data-example="File upload" class="w-full min-w-0" hidden=(true)>
                                    empty(
                                        empty_media(icon(data: iconify_icon!("lucide:upload")))
                                        empty_header(<strong>"No files yet"</strong><p>"Select a local file to preview its name."</p>)
                                        empty_actions(<input class="max-w-full text-sm" type="file" aria-label="Choose a file">)
                                    )
                                </div>
                                <div id="empty-team" data-example="Team with avatar" class="w-full min-w-0" hidden=(true)>
                                    empty(
                                        empty_media(avatar(avatar_fallback("AK")))
                                        empty_header(<strong>"Only you are here"</strong><p>"Share the project with your team."</p>)
                                        empty_actions(<button type="button" data-invite="">"Invite teammate"</button>)
                                        <output class="block"></output>
                                    )
                                </div>
                            )
                            sample(
                                name: "item",
                                <div id="item-default" data-example="Default" class="w-full min-w-0">
                                    item(
                                        title: "Design brief",
                                        description: "Updated yesterday",
                                        <span>"PDF"</span>
                                    )
                                </div>
                                <div id="item-sizes" data-example="Sizes and variants" class="w-full min-w-0" hidden=(true)>
                                    <div class="grid gap-2">
                                        item(title: "Small", size: ItemSize::Sm, variant: ItemVariant::Plain)
                                        item(title: "Medium", variant: ItemVariant::Outline)
                                        item(title: "Large", size: ItemSize::Lg, variant: ItemVariant::Muted)
                                    </div>
                                </div>
                                <div id="item-media" data-example="Media and actions" class="w-full min-w-0" hidden=(true)>
                                    item(
                                        item_media(avatar(avatar_fallback("AK")))
                                        item_content(<strong>"Ali Kay"</strong><p>"Project owner"</p>)
                                        item_actions(<button type="button" data-follow="" aria-pressed="false">"Follow"</button>)
                                    )
                                </div>
                                <div id="item-group" data-example="Grouped items" class="w-full min-w-0" hidden=(true)>
                                    item_group(
                                        item(title: "Design brief", description: "PDF · 2 MB")
                                        item(title: "Roadmap", description: "Document · Yesterday")
                                    )
                                </div>
                                <div id="item-link" data-example="Link with separate action" class="w-full min-w-0" hidden=(true)>
                                    item(
                                        item_content(<a href="/docs/start" target="_top" class="underline">"Getting started"</a>)
                                        item_actions(<button type="button" data-pin="" aria-pressed="false">"Pin"</button>)
                                    )
                                </div>
                            )
                            sample(
                                name: "scroll_area",
                                <div id="scroll_area-default" data-example="Vertical" class="w-full min-w-0">
                                    scroll_area(
                                        label: "Recent versions",
                                        for i in (1..=12).rev() {
                                            <p>
                                                "Version "
                                                (i)
                                            </p>
                                        }
                                    )
                                </div>
                                <div id="scroll_area-horizontal" data-example="Horizontal" class="w-full min-w-0" hidden=(true)>
                                    scroll_area(
                                        label: "Recent projects",
                                        <div class="flex w-max gap-3">
                                            for name in ["Alpine", "Bay", "Cedar", "Dune", "Evergreen"] {
                                                <div class="w-28 rounded-lg bg-muted p-3">(name)</div>
                                            }
                                        </div>
                                    )
                                </div>
                                <div id="scroll_area-both" data-example="Both axes" class="w-full min-w-0" hidden=(true)>
                                    scroll_area(
                                        label: "Delivery schedule",
                                        <div class="w-[36rem]">
                                            for n in 1..=12 {
                                                <div class="flex justify-between border-b py-2">
                                                    <strong>(format!("Shipment {n}"))</strong><span>"In transit"</span><span>"Portland, OR"</span>
                                                </div>
                                            }
                                        </div>
                                    )
                                </div>
                            )
                            sample(
                                name: "carousel",
                                <div id="carousel-default" data-example="Trail guide · save a hike" class="w-full min-w-0">
                                    carousel(
                                        label: "Weekend hikes",
                                        for (title, image, difficulty, distance, time) in [
                                            ("Coastal bluffs", "/trail-coast.svg", "Easy", "2.4 mi", "55 min"),
                                            ("Valley overlook", "/trail-valley.svg", "Moderate", "4.6 mi", "2 hr"),
                                            ("Forest ridge", "/trail-forest.svg", "Hard", "7.2 mi", "4 hr"),
                                        ] {
                                            <article class="overflow-hidden rounded-xl border bg-card text-card-foreground">
                                                <img class="w-full aspect-[5/2] object-cover" src=(image) alt="">
                                                <div class="flex items-center justify-between gap-2 p-4">
                                                    <div class="grid gap-1.5">
                                                        <h3 class="text-lg font-semibold tracking-tight">(title)</h3>
                                                        <div class="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
                                                            badge(variant: BadgeVariant::Secondary, (difficulty))
                                                            <span>(distance)" · "(time)</span>
                                                        </div>
                                                    </div>
                                                    toggle(
                                                        variant: ToggleVariant::Outline,
                                                        name: "saved-trails",
                                                        value: title,
                                                        attrs: attributes! { aria-label=(format!("Save {title}")) },
                                                        icon(data: iconify_icon!("lucide:bookmark"), attrs: attributes! { class="peer-checked:fill-current" })
                                                    )
                                                </div>
                                            </article>
                                        }
                                    )
                                </div>
                                <div id="carousel-vertical" data-example="Vertical" class="w-full min-w-0" hidden=(true)>
                                    carousel(
                                        label: "Hikes", vertical: true,
                                        for (title, image, distance) in [
                                            ("Coast", "/trail-coast.svg", "2.4 mi"),
                                            ("Valley", "/trail-valley.svg", "4.6 mi"),
                                            ("Forest", "/trail-forest.svg", "7.2 mi"),
                                        ] {
                                            <article class="min-w-0 overflow-hidden rounded-lg border bg-card text-card-foreground">
                                                <img class="w-full h-28 object-cover" src=(image) alt="">
                                                <div class="grid gap-1 p-3">
                                                    <strong>(title)</strong>
                                                    <span class="text-muted-foreground" dir="ltr">(distance)</span>
                                                </div>
                                            </article>
                                        }
                                    )
                                </div>
                                <div id="carousel-multi" data-example="Two visible slides" class="w-full min-w-0" hidden=(true)>
                                    carousel(
                                        label: "Hikes", per_view: 2,
                                        for (title, image, distance) in [
                                            ("Coast", "/trail-coast.svg", "2.4 mi"),
                                            ("Valley", "/trail-valley.svg", "4.6 mi"),
                                            ("Forest", "/trail-forest.svg", "7.2 mi"),
                                        ] {
                                            <article class="min-w-0 overflow-hidden rounded-lg border bg-card text-card-foreground">
                                                <img class="w-full h-28 object-cover" src=(image) alt="">
                                                <div class="grid gap-1 p-3">
                                                    <strong>(title)</strong>
                                                    <span class="text-muted-foreground" dir="ltr">(distance)</span>
                                                </div>
                                            </article>
                                        }
                                    )
                                </div>
                                <div id="carousel-bounded" data-example="Stop at the ends" class="w-full min-w-0" hidden=(true)>
                                    carousel(
                                        label: "Hikes", wrap: false,
                                        for (title, image, distance) in [
                                            ("Coast", "/trail-coast.svg", "2.4 mi"),
                                            ("Valley", "/trail-valley.svg", "4.6 mi"),
                                            ("Forest", "/trail-forest.svg", "7.2 mi"),
                                        ] {
                                            <article class="min-w-0 overflow-hidden rounded-lg border bg-card text-card-foreground">
                                                <img class="w-full h-28 object-cover" src=(image) alt="">
                                                <div class="grid gap-1 p-3">
                                                    <strong>(title)</strong>
                                                    <span class="text-muted-foreground" dir="ltr">(distance)</span>
                                                </div>
                                            </article>
                                        }
                                    )
                                </div>
                                <div id="carousel-swipe" data-example="Swipe · right to left" class="w-full min-w-0" hidden=(true)>
                                    carousel(
                                        label: "Hikes", attrs: attributes! { dir="rtl" },
                                        for (title, image, distance) in [
                                            ("Coast", "/trail-coast.svg", "2.4 mi"),
                                            ("Valley", "/trail-valley.svg", "4.6 mi"),
                                            ("Forest", "/trail-forest.svg", "7.2 mi"),
                                        ] {
                                            <article class="min-w-0 overflow-hidden rounded-lg border bg-card text-card-foreground">
                                                <img class="w-full h-28 object-cover" src=(image) alt="">
                                                <div class="grid gap-1 p-3">
                                                    <strong>(title)</strong>
                                                    <span class="text-muted-foreground" dir="ltr">(distance)</span>
                                                </div>
                                            </article>
                                        }
                                    )
                                </div>
                                <div id="carousel-mixed" data-example="Mixed views" class="w-full min-w-0" hidden=(true)>
                                    carousel(
                                        label: "Field journal",
                                        // You can replace the article below with a view! like this.
                                        // Keep one root element per slide.
                                        // (view! {
                                        //     <div class="grid gap-2">
                                        //         <div>badge("Spring")</div>
                                        //         <strong>"Wildflower walk"</strong>
                                        //         <p>"Meet at the trailhead at 9 am."</p>
                                        //     </div>
                                        // })
                                        <article class="grid gap-2">
                                            <div>badge("Spring")</div>
                                            <strong>"Wildflower walk"</strong>
                                            <p>"Meet at the trailhead at 9 am."</p>
                                        </article>
                                        <section class="grid gap-2">
                                            <strong>"Summer hiking goal"</strong>
                                            <p>"12 of 20 miles"</p>
                                            progress(
                                                value: 12.0,
                                                max: 20.0,
                                                label: "Miles hiked"
                                            )
                                        </section>
                                        <blockquote>
                                            "In autumn, follow the yellow maples down to the lake."
                                        </blockquote>
                                    )
                                </div>
                            )
                            sample(
                                name: "aspect_ratio",
                                <div id="aspect_ratio-wide" data-example="Widescreen · 16:9" class="min-w-0 w-full">
                                    <div class="mx-auto w-full max-w-64">
                                        aspect_ratio(
                                            width: 16, height: 9,
                                            attrs: attributes! { class="rounded-lg" },
                                            <img src="/media/dunes.png" alt="Sun over dunes">
                                        )
                                    </div>
                                </div>
                                <div id="aspect_ratio-standard" data-example="Standard · 4:3" class="min-w-0 w-full" hidden=(true)>
                                    <div class="mx-auto w-full max-w-64">
                                        aspect_ratio(
                                            width: 4, height: 3,
                                            attrs: attributes! { class="rounded-lg" },
                                            <img src="/media/dunes.png" alt="Sun over dunes">
                                        )
                                    </div>
                                </div>
                                <div id="aspect_ratio-square" data-example="Square · 1:1" class="min-w-0 w-full" hidden=(true)>
                                    <div class="mx-auto w-full max-w-64">
                                        aspect_ratio(
                                            width: 1, height: 1,
                                            attrs: attributes! { class="rounded-lg" },
                                            <img src="/media/dunes.png" alt="Sun over dunes">
                                        )
                                    </div>
                                </div>
                                <div id="aspect_ratio-portrait" data-example="Portrait · 3:4" class="w-full min-w-0" hidden=(true)>
                                    <div class="mx-auto max-w-44">
                                        aspect_ratio(
                                            width: 3, height: 4, attrs: attributes! { class="rounded-lg overflow-hidden" },
                                            <img class="size-full object-cover" src="/media/dunes.png" alt="Sun rising over layers of sand dunes">
                                        )
                                    </div>
                                </div>
                                <div id="aspect_ratio-decorative" data-example="Decorative cover" class="w-full min-w-0" hidden=(true)>
                                    <article class="grid gap-2">
                                        aspect_ratio(
                                            width: 3, height: 1, attrs: attributes! { class="rounded-lg overflow-hidden" },
                                            <img class="size-full object-cover" src="/media/dunes.png" alt="">
                                        )
                                        <h3 class="font-semibold">"Desert hiking guide"</h3>
                                    </article>
                                </div>
                            )
                            sample(
                                name: "direction",
                                <div id="direction-default" data-example="Arabic text" class="w-full min-w-0">
                                    direction(
                                        rtl: true,
                                        <p lang="ar">"مرحباً بكم في توب كوت"</p>
                                    )
                                </div>
                                <div id="direction-ltr" data-example="Left to right" class="w-full min-w-0" hidden=(true)>
                                    direction(
                                        rtl: false,
                                        <div class="grid gap-2 rounded-lg border p-3">
                                            <label class="grid gap-1">"Search"<input class="min-w-0 rounded border p-2" type="search" value="Topcoat"></label>
                                            <div class="flex justify-between">
                                                <span><span aria-hidden="true">"←"</span>" Previous"</span>
                                                <span>"Next "<span aria-hidden="true">"→"</span></span>
                                            </div>
                                        </div>
                                    )
                                </div>
                                <div id="direction-rtl" data-example="Right to left" class="w-full min-w-0" hidden=(true)>
                                    direction(
                                        rtl: true,
                                        <div class="grid gap-2 rounded-lg border p-3">
                                            <label class="grid gap-1">"Search"<input class="min-w-0 rounded border p-2" type="search" value="Topcoat"></label>
                                            <div class="flex justify-between">
                                                <span><span aria-hidden="true">"→"</span>" Previous"</span>
                                                <span>"Next "<span aria-hidden="true">"←"</span></span>
                                            </div>
                                        </div>
                                    )
                                </div>
                                <div id="direction-override" data-example="Nested override" class="w-full min-w-0" hidden=(true)>
                                    direction(
                                        rtl: true,
                                        <p lang="ar">"رقم الطلب"</p>
                                        direction(rtl: false, <code>"INV-2048 / US"</code>)
                                    )
                                </div>
                            )
                            sample(
                                name: "typography",
                                <div id="typography-default" data-example="Inline code" class="w-full min-w-0">
                                    typography(
                                        <h3>"Release notes"</h3>
                                        <p>
                                            "Use "
                                            <code>"add"</code>
                                            " to install a component."
                                        </p>
                                    )
                                </div>
                                <div id="typography-article" data-example="Article and lists" class="w-full min-w-0" hidden=(true)>
                                    typography(
                                        <h2>"Trail notes"</h2>
                                        <p>"Pack for cool mornings and warmer afternoons."</p>
                                        <h3>"What to bring"</h3>
                                        <ul class="list-disc ps-5"><li>"Water"</li><li>"Rain jacket"</li></ul>
                                        <h3>"Before departure"</h3>
                                        <ol class="list-decimal ps-5"><li>"Check the forecast."</li><li>"Share your route."</li></ol>
                                    )
                                </div>
                                <div id="typography-quote" data-example="Block quote" class="w-full min-w-0" hidden=(true)>
                                    typography(
                                        <h2>"Field notes"</h2>
                                        <blockquote>"The path follows the river to the old bridge."</blockquote>
                                        <p>"From the October trail report"</p>
                                    )
                                </div>
                                <div id="typography-code" data-example="Code block and long text" class="w-full min-w-0" hidden=(true)>
                                    typography(
                                        <h2>"Build the guide"</h2>
                                        <pre tabindex="0" class="overflow-auto rounded-md bg-muted p-3"><code>"cargo run --example trail_guide --offline"</code></pre>
                                        <p>"Reference: guide_2026_northern_mountain_trail_observation_report_archive"</p>
                                    )
                                </div>
                                <div id="typography-table" data-example="Responsive table" class="w-full min-w-0" hidden=(true)>
                                    typography(
                                        <h2>"Stage distances"</h2>
                                        <div class="overflow-x-auto" tabindex="0" role="region" aria-label="Trail stages">
                                            <table class="min-w-[28rem] text-start">
                                                <thead><tr><th scope="col">"Route"</th><th scope="col">"Distance"</th><th scope="col">"Duration"</th></tr></thead>
                                                <tbody><tr><th scope="row">"Forest loop"</th><td>"8 km"</td><td>"2 hours"</td></tr></tbody>
                                            </table>
                                        </div>
                                    )
                                </div>
                            )
                        </div>
                    </div>
                    if !embedded {
                        <div id="built-ins">
                            <h2>"Topcoat UI"</h2>
                            <div class="fb-grid">
                                sample(
                                    core: true,
                                    name: "accordion",
                                    <div id="accordion-default" data-example="Multiple open" class="w-full min-w-0">
                                        accordion(
                                            for (question, answer) in [
                                                ("When will my order ship?", "We ship orders within two business days. Orders placed on Friday ship by Tuesday."),
                                                ("Can I change my address?", "Open your order and choose Edit address before the shipping label is printed."),
                                                ("How do I track a package?", "Follow the tracking link in your shipping email. The first scan can take up to 24 hours."),
                                                ("Can I return an item?", "Start a return from your order history within 30 days of delivery. We’ll email you a prepaid label."),
                                            ] {
                                                accordion_item(
                                                    accordion_trigger((question))
                                                    accordion_content((answer))
                                                )
                                            }
                                        )
                                    </div>
                                    <div id="accordion-single" data-example="Single open" class="w-full min-w-0" hidden=(true)>
                                        accordion(
                                            for (title, text) in [("Personal", "For one creator."), ("Team", "Invite up to eight editors."), ("Studio", "Unlimited collaborators.")] {
                                                accordion_item(
                                                    name: "plan-options",
                                                    accordion_trigger((title))
                                                    accordion_content((text))
                                                )
                                            }
                                        )
                                    </div>
                                    <div id="accordion-open" data-example="Initially open" class="w-full min-w-0" hidden=(true)>
                                        accordion(
                                            accordion_item(
                                                open: true,
                                                accordion_trigger("Delivery")
                                                accordion_content("Free shipping on orders over $50.")
                                            )
                                            accordion_item(
                                                accordion_trigger("Returns")
                                                accordion_content("Send items back within 30 days.")
                                            )
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "alert",
                                    <div id="alert-default" data-example="Show and hide" class="w-full min-w-0">
                                        <div class="flex w-full flex-col items-center gap-3">
                                            button(
                                                variant: ButtonVariant::Outline,
                                                button_type: ButtonType::Button,
                                                attrs: attributes! { aria-expanded="true" aria-controls="save-alert" },
                                                "Hide alert"
                                            )
                                            alert(
                                                attrs: attributes! {
                                                    id="save-alert" role="status"
                                                    class="motion-safe:[transition:opacity_200ms_ease,visibility_200ms]"
                                                },
                                                alert_title("All changes saved")
                                                alert_description("Your workspace is up to date.")
                                            )
                                        </div>
                                    </div>
                                    <div id="alert-error" data-example="Destructive" class="w-full min-w-0" hidden=(true)>
                                        alert(
                                            variant: AlertVariant::Destructive,
                                            icon(data: iconify_icon!("lucide:circle-alert"))
                                            alert_title("Upload failed")
                                            alert_description("Choose a file smaller than 5 MB.")
                                        )
                                    </div>
                                    <div id="alert-dismiss" data-example="Dismiss action" class="w-full min-w-0" hidden=(true)>
                                        <div data-notice="">
                                            <button type="button" class="rounded border px-3 py-1.5" aria-expanded="false" aria-controls="draft-notice">"Save draft"</button>
                                            <div role="status" class="mt-2" aria-atomic="true">
                                                alert(
                                                    attrs: attributes! { id="draft-notice" hidden=(true) },
                                                    alert_title("Draft saved")
                                                    alert_description("Your changes are ready for review.")
                                                    <button type="button" class="col-start-2 justify-self-start underline">"Dismiss"</button>
                                                )
                                            </div>
                                        </div>
                                    </div>
                                    <div id="alert-color" data-example="Custom color" class="w-full min-w-0" hidden=(true)>
                                        alert(
                                            attrs: attributes! { class="border-emerald-600! bg-emerald-500/10! text-emerald-800! dark:text-emerald-300!" },
                                            icon(data: iconify_icon!("lucide:circle-check"))
                                            alert_title("Import complete")
                                            alert_description("All 24 files are ready.")
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "alert_dialog",
                                    <div id="alert_dialog-default" data-example="Backdrop dismissal" class="w-full min-w-0">
                                        <button type="button" data-open="">
                                            "Open alert dialog"
                                        </button>
                                        alert_dialog(
                                            open: false,
                                            close_on_backdrop: true,
                                            label: "Preview",
                                            dialog_content(
                                                <p>"Preview"</p>
                                                <form method="dialog"><button>"Close"</button></form>
                                            )
                                        )
                                    </div>
                                    <div id="alert_dialog-small" data-example="Compact" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="" class="rounded-md border px-3 py-2">"Publish"</button>
                                        alert_dialog(
                                            open: false, compact: true,
                                            label: "Publish draft?",
                                            dialog_content(

                                                dialog_header(dialog_title("Publish draft?") dialog_description("Your team will see this version."))
                                                alert_dialog_actions(confirm: "Publish", destructive: false)
                                            )
                                        )
                                        <output class="block mt-2 text-sm" aria-live="polite"></output>
                                    </div>
                                    <div id="alert_dialog-media" data-example="With media" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="" class="rounded-md border px-3 py-2">"Archive"</button>
                                        alert_dialog(
                                            open: false, compact: false,
                                            label: "Archive this project?",
                                            dialog_content(
                                                alert_dialog_media(icon(data: iconify_icon!("lucide:archive")))
                                                dialog_header(dialog_title("Archive this project?") dialog_description("You can restore it from the archive."))
                                                alert_dialog_actions(confirm: "Archive", destructive: false)
                                            )
                                        )
                                        <output class="block mt-2 text-sm" aria-live="polite"></output>
                                    </div>
                                    <div id="alert_dialog-destructive" data-example="Destructive action" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="" class="rounded-md border px-3 py-2">"Delete draft"</button>
                                        alert_dialog(
                                            open: false, compact: true,
                                            label: "Delete draft?",
                                            dialog_content(
                                                alert_dialog_media(icon(data: iconify_icon!("lucide:trash-2")))
                                                dialog_header(dialog_title("Delete draft?") dialog_description("This action cannot be undone."))
                                                alert_dialog_actions(confirm: "Delete draft", destructive: true)
                                            )
                                        )
                                        <output class="block mt-2 text-sm" aria-live="polite"></output>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "avatar",
                                    <div id="avatar-default" data-example="Sizes and initials" class="w-full min-w-0">
                                        <div class="grid grid-flow-col auto-cols-max gap-3">
                                            for (size, label, extra_class) in [
                                                (AvatarSize::Sm, "Small", ""),
                                                (AvatarSize::Md, "Medium", ""),
                                                (AvatarSize::Lg, "Large", ""),
                                                (AvatarSize::Md, "Custom", "profile-avatar"),
                                            ] {
                                                <div class="grid grid-rows-[4rem_4rem_auto] place-items-center gap-2">
                                                    avatar(
                                                        size: size,
                                                        label: "Joseph Ruskiewicz",
                                                        attrs: attributes! { class=(extra_class) },
                                                        avatar_image(
                                                            src: "https://avatars.githubusercontent.com/u/5123574?s=160",
                                                            attrs: attributes! { data-avatar-image="" }
                                                        )
                                                        avatar_fallback("JR")
                                                    )
                                                    avatar(
                                                        size: size,
                                                        label: "Joseph Ruskiewicz",
                                                        attrs: attributes! { class=(extra_class) },
                                                        avatar_fallback("JR")
                                                    )
                                                    <span class="text-xs text-muted-foreground">(label)</span>
                                                </div>
                                            }
                                        </div>
                                    </div>
                                    <div id="avatar-status" data-example="Status badges" class="w-full min-w-0" hidden=(true)>
                                        <div class="flex gap-3">
                                            avatar(avatar_fallback("AK") avatar_status(label: "Online"))
                                            avatar(avatar_fallback("ML") avatar_status(label: "Away", away: true))
                                        </div>
                                    </div>
                                    <div id="avatar-group" data-example="Group" class="w-full min-w-0" hidden=(true)>
                                        avatar_group(label: "Editors",
                                            avatar(label: "Ali Kay", avatar_fallback("AK"))
                                            avatar(label: "Morgan Lee", avatar_fallback("ML"))
                                        )
                                    </div>
                                    <div id="avatar-count" data-example="Group with overflow" class="w-full min-w-0" hidden=(true)>
                                        avatar_group(label: "Project members",
                                            avatar(label: "Ali Kay", avatar_fallback("AK"))
                                            avatar(label: "Morgan Lee", avatar_fallback("ML"))
                                            avatar_count(count: 4)
                                        )
                                    </div>
                                    <div id="avatar-fallback" data-example="Unavailable image" class="w-full min-w-0" hidden=(true)>
                                        avatar(
                                            label: "Ali Kay",
                                            avatar_image(src: "data:,")
                                            avatar_fallback("AK")
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "badge",
                                    <div id="badge-default" data-example="Default" class="w-full min-w-0">
                                        badge("Published")
                                    </div>
                                    <div id="badge-variants" data-example="Variants" class="w-full min-w-0" hidden=(true)>
                                        <div class="flex flex-wrap gap-2">
                                            badge("Primary")
                                            badge(variant: BadgeVariant::Secondary, "Secondary")
                                            badge(variant: BadgeVariant::Outline, "Outline")
                                            badge(variant: BadgeVariant::Destructive, "Failed")
                                        </div>
                                    </div>
                                    <div id="badge-icon" data-example="With icon" class="w-full min-w-0" hidden=(true)>
                                        badge(
                                            icon(data: iconify_icon!("lucide:check"), attrs: attributes! { aria-hidden="true" })
                                            "Verified"
                                        )
                                    </div>
                                    <div id="badge-loading" data-example="Loading" class="w-full min-w-0" hidden=(true)>
                                        <span role="status">
                                            badge(variant: BadgeVariant::Secondary, spinner(decorative: true) "Syncing")
                                        </span>
                                    </div>
                                    <div id="badge-link" data-example="Link" class="w-full min-w-0" hidden=(true)>
                                        <a class=(badge_variants(BadgeVariant::Outline)) href="/docs/start" target="_top">
                                            "Read the guide"
                                            icon(data: iconify_icon!("lucide:arrow-up-right"), attrs: attributes! { aria-hidden="true" })
                                        </a>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "breadcrumb",
                                    <div id="breadcrumb-default" data-example="Page transitions" class="w-full min-w-0">
                                        <div data-demo-breadcrumb="" class="grid w-full text-sm">
                                            <div id="breadcrumb-foundations"
                                                class="col-start-1 row-start-1 [&[inert]]:invisible [&[inert]]:opacity-0 motion-safe:transition-opacity motion-safe:duration-200 motion-safe:[&[inert]]:[transition:opacity_200ms_ease,visibility_0s_200ms]">
                                                breadcrumb(
                                                    breadcrumb_list(
                                                        breadcrumb_item(
                                                            breadcrumb_link(href: "#breadcrumb-home", "Home")
                                                        )
                                                        breadcrumb_separator()
                                                        breadcrumb_item(breadcrumb_page("Foundations"))
                                                    )
                                                )
                                                <h2 tabindex="-1" class="mt-4 text-xl font-semibold">"Foundations"</h2>
                                                <h3 class="mt-2 font-medium">"Spacing and layout"</h3>
                                                <p class="mt-1 text-muted-foreground">
                                                    "Keep labels close to their inputs. Leave more space between groups of fields so they’re easy to scan."
                                                </p>
                                            </div>
                                            <div id="breadcrumb-home" inert=(true)
                                                class="col-start-1 row-start-1 [&[inert]]:invisible [&[inert]]:opacity-0 motion-safe:transition-opacity motion-safe:duration-200 motion-safe:[&[inert]]:[transition:opacity_200ms_ease,visibility_0s_200ms]">
                                                breadcrumb(
                                                    breadcrumb_list(
                                                        breadcrumb_item(breadcrumb_page("Home"))
                                                    )
                                                )
                                                <h2 tabindex="-1" class="mt-4 text-xl font-semibold">"Home"</h2>
                                                <h3 class="mt-2 font-medium">"Design guide"</h3>
                                                <p class="mt-1 text-muted-foreground">
                                                    "Start with the basics of color, typography, and spacing."
                                                </p>
                                                <a href="#breadcrumb-foundations" class="inline-block mt-2 underline underline-offset-4">
                                                    "Explore Foundations"
                                                </a>
                                            </div>
                                        </div>
                                    </div>
                                    <div id="breadcrumb-collapsed" data-example="Collapsed path" class="w-full min-w-0" hidden=(true)>
                                        breadcrumb(
                                            breadcrumb_list(
                                                breadcrumb_item(breadcrumb_link(href: "/components", target: "_top", "Components"))
                                                breadcrumb_separator()
                                                breadcrumb_item(
                                                    dropdown_menu(
                                                        dropdown_menu_trigger(target: "crumb-path", attrs: attributes! { aria-label="Show earlier pages" }, breadcrumb_ellipsis())
                                                        dropdown_menu_content(
                                                            id: "crumb-path",
                                                            dropdown_menu_item(close: Some("crumb-path"), attrs: attributes! { data-crumb="Foundations" }, "Foundations")
                                                            dropdown_menu_item(close: Some("crumb-path"), attrs: attributes! { data-crumb="Navigation" }, "Navigation")
                                                        )
                                                    )
                                                )
                                                breadcrumb_separator()
                                                breadcrumb_item(breadcrumb_page("Links"))
                                            )
                                        )
                                        <output class="block mt-3 text-sm">"Viewing Links"</output>
                                    </div>
                                    <div id="breadcrumb-separator" data-example="Custom separator" class="w-full min-w-0" hidden=(true)>
                                        breadcrumb(
                                            breadcrumb_list(
                                                breadcrumb_item(breadcrumb_link(href: "/docs/start", target: "_top", "Docs"))
                                                <li aria-hidden="true">"/"</li>
                                                breadcrumb_item(breadcrumb_page("Install"))
                                            )
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "button",
                                    <div id="button-primary" data-example="Primary" class="min-w-0 max-w-full">
                                        button("Save changes")
                                    </div>
                                    <div id="button-secondary" data-example="Secondary" class="min-w-0 max-w-full" hidden=(true)>
                                        button(variant: ButtonVariant::Secondary, "Duplicate")
                                    </div>
                                    <div id="button-outline" data-example="Outline" class="min-w-0 max-w-full" hidden=(true)>
                                        button(variant: ButtonVariant::Outline, "Preview")
                                    </div>
                                    <div id="button-ghost" data-example="Ghost" class="min-w-0 max-w-full" hidden=(true)>
                                        button(variant: ButtonVariant::Ghost, "More options")
                                    </div>
                                    <div id="button-destructive" data-example="Destructive" class="min-w-0 max-w-full" hidden=(true)>
                                        button(variant: ButtonVariant::Destructive, "Delete draft")
                                    </div>
                                    <div id="button-link" data-example="Link" class="min-w-0 max-w-full" hidden=(true)>
                                        button(variant: ButtonVariant::Link, "View details")
                                    </div>
                                    <div id="button-sizes" data-example="Sizes" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="flex flex-wrap items-center justify-center gap-2">
                                            button(size: ButtonSize::Xs, "XS")
                                            button(size: ButtonSize::Sm, "Small")
                                            button("Default")
                                            button(size: ButtonSize::Lg, "Large")
                                        </div>
                                    </div>
                                    <div id="button-icons" data-example="Icon sizes" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="flex items-center gap-2">
                                            for (size, label) in [
                                                (ButtonSize::IconXs, "Extra small"), (ButtonSize::IconSm, "Small"),
                                                (ButtonSize::Icon, "Default"), (ButtonSize::IconLg, "Large"),
                                            ] {
                                                button(
                                                    variant: ButtonVariant::Outline, size: size,
                                                    attrs: attributes! { aria-label=(format!("Add · {label}")) },
                                                    icon(data: iconify_icon!("lucide:plus"))
                                                )
                                            }
                                        </div>
                                    </div>
                                    <div id="button-leading" data-example="Leading icon" class="min-w-0 max-w-full" hidden=(true)>
                                        button(
                                            icon(data: iconify_icon!("lucide:plus"), attrs: attributes! { data-icon="inline-start" })
                                            "New project"
                                        )
                                    </div>
                                    <div id="button-trailing" data-example="Trailing icon" class="min-w-0 max-w-full" hidden=(true)>
                                        button(
                                            "Continue"
                                            icon(data: iconify_icon!("lucide:arrow-right"), attrs: attributes! { data-icon="inline-end" })
                                        )
                                    </div>
                                    <div id="button-pill" data-example="Rounded" class="min-w-0 max-w-full" hidden=(true)>
                                        button(attrs: attributes! { style="border-radius:9999px" }, "Follow")
                                    </div>
                                    <div id="button-busy" data-example="Saving" class="min-w-0" hidden=(true)>
                                        button(button_type: ButtonType::Submit, loading: true, spinner(decorative: true) "Saving…")
                                    </div>
                                    <div id="button-loading" data-example="Loading" class="min-w-0 max-w-full" hidden=(true)>
                                        button(
                                            attrs: attributes! { data-save="" class="min-w-28" },
                                            <span hidden=(true) data-icon="inline-start">spinner(label: "Saving")</span>
                                            <span>"Save draft"</span>
                                        )
                                    </div>
                                    <div id="button-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        button(disabled: true, "Unavailable")
                                    </div>
                                    <div id="button-anchor" data-example="Link styled as a button" class="min-w-0 max-w-full" hidden=(true)>
                                        <a href="/docs/start" target="_blank" rel="noopener"
                                            class=(button_variants(ButtonVariant::Outline, ButtonSize::Md))>
                                            "Open docs"
                                        </a>
                                    </div>
                                    <div id="button-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                        button(
                                            attrs: attributes! { dir="rtl" lang="ar" },
                                            "التالي"
                                            icon(data: iconify_icon!("lucide:arrow-left"), attrs: attributes! { data-icon="inline-end" })
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "card",
                                    <div id="card-default" data-example="Default" class="w-full min-w-0">
                                        card(
                                            card_header(
                                                card_title("Team plan")
                                                card_description("5 seats available")
                                            )
                                        )
                                    </div>
                                    <div id="card-compact" data-example="Compact" class="w-full min-w-0" hidden=(true)>
                                        card(compact: true,
                                            card_header(card_title("Storage") card_description("8 GB of 10 GB used"))
                                            card_content(<progress class="w-full" aria-label="Storage" value="8" max="10"></progress>)
                                        )
                                    </div>
                                    <div id="card-actions" data-example="Header and footer actions" class="w-full min-w-0" hidden=(true)>
                                        card(
                                            attrs: attributes! { data-plan-card="" },
                                            card_header(
                                                card_title("Team plan")
                                                card_description("5 of 8 seats in use")
                                                card_action(<button type="button" data-plan="details" aria-label="Plan details">"Details"</button>)
                                            )
                                            card_content(<output>"$24 per month"</output>)
                                            card_footer(
                                                <button type="button" data-plan="monthly" class="rounded border px-2 py-1">"Monthly"</button>
                                                <button type="button" data-plan="year" class="rounded border px-2 py-1">"Annual"</button>
                                            )
                                        )
                                    </div>
                                    <div id="card-image" data-example="Image cover" class="w-full min-w-0" hidden=(true)>
                                        card(
                                            attrs: attributes! { class="overflow-hidden pt-0!" },
                                            <img class="w-full h-32 object-cover" src="/media/dunes.png" alt="Layered sand dunes">
                                            card_header(card_title("Dune walk") card_description("Saturday · 8:30 am"))
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "checkbox",
                                    <div id="checkbox-default" data-example="Default" class="min-w-0 max-w-full">
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox()
                                            <span>"Email updates"</span>
                                        </label>
                                    </div>
                                    <div id="checkbox-checked" data-example="Initially checked" class="min-w-0 max-w-full" hidden=(true)>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(checked: true)
                                            <span>"Save my preferences"</span>
                                        </label>
                                    </div>
                                    <div id="checkbox-description" data-example="With description" class="min-w-0 max-w-full" hidden=(true)>
                                        field(
                                            orientation: FieldOrientation::Horizontal,
                                            checkbox(attrs: attributes! { id="checkbox-notice" aria-describedby="checkbox-help" })
                                            field_content(
                                                field_label(for_id: "checkbox-notice", "Weekly digest")
                                                field_description(attrs: attributes! { id="checkbox-help" }, "Get a summary every Friday.")
                                            )
                                        )
                                    </div>
                                    <div id="checkbox-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(disabled: true)
                                                <span>"Email"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(checked: true, disabled: true)
                                                <span>"Security alerts"</span>
                                            </label>
                                        </div>
                                    </div>
                                    <div id="checkbox-required" data-example="Required" class="min-w-0 max-w-full" hidden=(true)>
                                        <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').value = 'Confirmed'">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(required: true, name: "consent")
                                                <span>"I accept the terms"</span>
                                            </label>
                                            <button type="submit" class="rounded-md border border-border px-3 py-1 text-sm">"Confirm"</button>
                                            <output class="text-sm"></output>
                                        </form>
                                    </div>
                                    <div id="checkbox-invalid" data-example="Invalid" class="min-w-0 max-w-full" hidden=(true)>
                                        field(
                                            invalid: true,
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(invalid: true, required: true, attrs: attributes! { aria-describedby="checkbox-error" })
                                                <span>"Accept terms"</span>
                                            </label>
                                            field_error(attrs: attributes! { id="checkbox-error" }, "Accept the terms to continue.")
                                        )
                                    </div>
                                    <div id="checkbox-mixed" data-example="Indeterminate" class="min-w-0 max-w-full" hidden=(true)>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(indeterminate: true)
                                            <span>"Some items selected"</span>
                                        </label>
                                    </div>
                                    <div id="checkbox-group" data-example="Checkbox group" class="min-w-0 max-w-full" hidden=(true)>
                                        checkbox_group(
                                            label: "Topics", name: "topics",
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "design", checked: true)
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "engineering")
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "research")
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                    <div id="checkbox-all" data-example="Select all" class="min-w-0 max-w-full" hidden=(true)>
                                        checkbox_group(
                                            label: "Topics", name: "bulk",
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(select_all: true)
                                                <span>"Select all"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "design", checked: true)
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "engineering")
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(value: "research")
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                    <div id="checkbox-table" data-example="Table row selection" class="min-w-0 max-w-full" hidden=(true)>
                                        checkbox_group(
                                            label: "Files", name: "files",
                                            <table class="w-full text-sm">
                                                <thead><tr class="border-b border-border">
                                                    <th class="p-2">checkbox(select_all: true, attrs: attributes! { aria-label="Select all files" })</th>
                                                    <th class="p-2 text-start">"File"</th>
                                                </tr></thead>
                                                <tbody>
                                                    for file in ["Notes.md", "Design.svg", "Budget.csv"] {
                                                        <tr class="border-b border-border has-[:checked]:bg-primary/5">
                                                            <td class="p-2">checkbox(value: file, attrs: attributes! { aria-label=(file) })</td>
                                                            <td class="p-2">(file)</td>
                                                        </tr>
                                                    }
                                                </tbody>
                                            </table>
                                        )
                                    </div>
                                    <div id="checkbox-cards" data-example="Choice cards" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            field_choice(
                                                checkbox(attrs: attributes! { aria-describedby="product-help" })
                                                <span class="grid min-w-0 gap-1">
                                                    <strong>"Updates"</strong>
                                                    <span id="product-help" class="text-xs text-muted-foreground">"Product announcements"</span>
                                                </span>
                                            )
                                            field_choice(
                                                checkbox(checked: true, attrs: attributes! { aria-describedby="events-help" })
                                                <span class="grid min-w-0 gap-1">
                                                    <strong>"Events"</strong>
                                                    <span id="events-help" class="text-xs text-muted-foreground">"Upcoming workshops"</span>
                                                </span>
                                            )
                                        </div>
                                    </div>
                                    <div id="checkbox-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                        <div dir="rtl" lang="ar">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox()
                                                <span>"تحديثات البريد الإلكتروني"</span>
                                            </label>
                                        </div>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "dialog",
                                    <div id="dialog-default" data-example="Backdrop dismissal" class="w-full min-w-0">
                                        <button type="button" data-open="">"Open dialog"</button>
                                        dialog(
                                            open: false,
                                            close_on_backdrop: true,
                                            label: "Preview",
                                            dialog_content(
                                                <p>"Preview"</p>
                                                <form method="dialog"><button>"Close"</button></form>
                                            )
                                        )
                                    </div>
                                    <div id="dialog-form" data-example="Scrollable form · sticky footer" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="">"Edit profile"</button>
                                        dialog(
                                            open: false, attrs: attributes! { aria-labelledby="profile-heading" },
                                            dialog_content(
                                                attrs: attributes! { class="max-h-[75dvh] overflow-hidden p-0!" },
                                                <form method="dialog" class="flex min-h-0 flex-col">
                                                    <h2 id="profile-heading" class="p-4 font-semibold">"Edit profile"</h2>
                                                    <div class="grid min-h-0 gap-4 overflow-y-auto px-4 pb-4">
                                                        <label class="grid gap-1">"Name"<input class="rounded border p-2" autofocus=(true) name="name" value="Ali Kay"></label>
                                                        for field in ["Company", "Role", "City", "Country", "Website", "Time zone"] {
                                                            <label class="grid gap-1">(field)<input class="rounded border p-2" name=(field)></label>
                                                        }
                                                    </div>
                                                    <footer class="sticky bottom-0 flex justify-end gap-4 border-t bg-card p-3">
                                                        <button value="cancel">"Cancel"</button>
                                                        <button value="save">"Save changes"</button>
                                                    </footer>
                                                </form>
                                            )
                                        )
                                        <output class="block text-sm"></output>
                                    </div>
                                    <div id="dialog-close" data-example="Custom close" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="">"View shortcut"</button>
                                        dialog(
                                            open: false, label: "Keyboard shortcut",
                                            dialog_content(
                                                <p>"Press / to jump to search."</p>
                                                <form method="dialog"><button aria-label="Close shortcut" autofocus=(true)>"Got it"</button></form>
                                            )
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "dropdown_menu",
                                    dropdown_menu(
                                        dropdown_menu_trigger(target: "actions", "Actions")
                                        dropdown_menu_content(
                                            id: "actions",
                                            dropdown_menu_item(close: Some("actions"), "Edit")
                                            dropdown_menu_item(close: Some("actions"), "Archive")
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "field",
                                    field_group(
                                        attrs: attributes! { class="w-full" },
                                        <div id="example-field-input" data-example="Input · vertical">
                                            field(
                                                field_label(for_id: "email", "Email")
                                                input(
                                                    input_type: InputType::Email,
                                                    placeholder: "you@example.com",
                                                    attrs: attributes! { id="email" }
                                                )
                                            )
                                        </div>
                                        <div id="example-field-horizontal" data-example="Horizontal">
                                            field_group(
                                                field(
                                                    orientation: FieldOrientation::Horizontal,
                                                    attrs: attributes! { class="@md/field-group:gap-4" },
                                                    field_label(
                                                        for_id: "field-name",
                                                        attrs: attributes! { class="@md/field-group:min-w-1/3" },
                                                        "Name"
                                                    )
                                                    input(
                                                        placeholder: "Alex Morgan",
                                                        attrs: attributes! { id="field-name" }
                                                    )
                                                )
                                            )
                                        </div>
                                        <div id="example-field-responsive" data-example="Responsive">
                                            field_group(
                                                field(
                                                    orientation: FieldOrientation::Responsive,
                                                    field_label(
                                                        for_id: "field-company",
                                                        attrs: attributes! { class="@md/field-group:self-center" },
                                                        "Company"
                                                    )
                                                    input(
                                                        autocomplete: "organization",
                                                        placeholder: "Acme Studio",
                                                        attrs: attributes! { id="field-company" }
                                                    )
                                                )
                                            )
                                        </div>
                                        <div id="example-field-phone" data-example="Input with description">
                                            field(
                                                field_label(for_id: "field-phone", "Phone")
                                                input(
                                                    input_type: InputType::Tel,
                                                    autocomplete: "tel",
                                                    placeholder: "+1 415 555 0123",
                                                    attrs: attributes! {
                                                        id="field-phone"
                                                         aria-describedby="phone-help"
                                                    }
                                                )
                                                field_description(
                                                    attrs: attributes! { id="phone-help" },
                                                    "Include your country code."
                                                )
                                            )
                                        </div>
                                        <div id="example-field-password" data-example="Password">
                                            field(
                                                field_label(for_id: "field-password", "Password")
                                                input_group(
                                                    label: "Password and visibility",
                                                    input(input_type: InputType::Password, autocomplete: "current-password", placeholder: "Enter your password", attrs: attributes! { id="field-password" })
                                                    input_group_addon(
                                                        align: InputGroupAlign::InlineEnd,
                                                        input_group_password_toggle(attrs: attributes! { aria-controls="field-password" })
                                                    )
                                                )
                                            )
                                        </div>
                                        <div id="example-field-validation" data-example="Live validation">
                                            field(
                                                field_label(for_id: "field-website", "Website")
                                                input(
                                                    input_type: InputType::Url,
                                                    value: "example.com",
                                                    invalid: true,
                                                    attrs: attributes! {
                                                        id="field-website"
                                                         aria-describedby="website-error"
                                                    }
                                                )
                                                field_error(
                                                    attrs: attributes! { id="website-error" },
                                                    "Enter a full URL, such as https://example.com."
                                                )
                                            )
                                        </div>
                                        <div id="example-field-textarea" data-example="Textarea" hidden=(true)>
                                            field(
                                                field_label(for_id: "field-bio", "Bio")
                                                textarea(placeholder: "Tell us about yourself", maxlength: 160, attrs: attributes! { id="field-bio" aria-describedby="bio-help" })
                                                field_description(attrs: attributes! { id="bio-help" }, "Use up to 160 characters.")
                                            )
                                        </div>
                                        <div id="example-field-select" data-example="Select" hidden=(true)>
                                            field(
                                                field_label(for_id: "field-team", "Team")
                                                select(
                                                    attrs: attributes! { id="field-team" aria-describedby="team-help" },
                                                    <option>"Design"</option>
                                                    <option>"Engineering"</option>
                                                    <option>"Support"</option>
                                                )
                                                field_description(attrs: attributes! { id="team-help" }, "New projects will open in this team.")
                                            )
                                        </div>
                                        <div id="example-field-checkbox" data-example="Checkbox" hidden=(true)>
                                            field(
                                                orientation: FieldOrientation::Horizontal,
                                                checkbox(attrs: attributes! { id="field-digest" aria-describedby="digest-help" })
                                                field_content(
                                                    field_label(for_id: "field-digest", "Weekly digest")
                                                    field_description(attrs: attributes! { id="digest-help" }, "Email me a summary every Friday.")
                                                )
                                            )
                                        </div>
                                        <div id="example-field-radio" data-example="Radio group" hidden=(true)>
                                            field_set(
                                                field_legend(attrs: attributes! { id="delivery-label" }, "Delivery speed")
                                                radio_group(
                                                    attrs: attributes! { aria-labelledby="delivery-label" },
                                                    for (id, title) in [("standard", "Standard"), ("express", "Express")] {
                                                        field(
                                                            orientation: FieldOrientation::Horizontal,
                                                            radio_group_item(checked: id == "standard", attrs: attributes! { id=(id) name="delivery" value=(id) })
                                                            field_label(for_id: id, (title))
                                                        )
                                                    }
                                                )
                                            )
                                        </div>
                                        <div id="example-field-switch" data-example="Switch" hidden=(true)>
                                            field(
                                                orientation: FieldOrientation::Horizontal,
                                                field_content(
                                                    field_label(for_id: "field-sync", "Offline access")
                                                    field_description(attrs: attributes! { id="sync-help" }, "Keep a local copy on this device.")
                                                )
                                                switch(attrs: attributes! { id="field-sync" aria-describedby="sync-help" })
                                            )
                                        </div>
                                        <div id="example-field-slider" data-example="Slider" hidden=(true)>
                                            field(
                                                slider(
                                                    label: "Volume", name: "volume", value: 60, step: 5,
                                                    attrs: attributes! { id="field-volume" aria-describedby="volume-help" }
                                                )
                                                field_description(attrs: attributes! { id="volume-help" }, "Adjust the volume of notification sounds.")
                                            )
                                        </div>
                                        <div id="example-field-group" data-example="Input group" hidden=(true)>
                                            field(
                                                field_label(for_id: "field-domain", "Workspace address")
                                                input_group(
                                                    label: "Workspace URL",
                                                    input(placeholder: "studio", attrs: attributes! { id="field-domain"  aria-describedby="domain-help" })
                                                    input_group_addon("https://")
                                                    input_group_addon(align: InputGroupAlign::InlineEnd, ".dev")
                                                )
                                                field_description(attrs: attributes! { id="domain-help" }, "Enter the name that comes before .dev.")
                                            )
                                        </div>
                                        <div id="example-field-choice" data-example="Choice card" class="min-w-0 max-w-full" hidden=(true)>
                                            field_choice(
                                                checkbox(attrs: attributes! { aria-describedby="news-help" })
                                                <span class="grid min-w-0 gap-1">
                                                    <strong>"Product news"</strong>
                                                    <span id="news-help" class="text-xs text-muted-foreground">"Receive a monthly newsletter"</span>
                                                </span>
                                            )
                                        </div>
                                        <div id="example-field-fieldset" data-example="Grouped fields" hidden=(true)>
                                            field_set(
                                                attrs: attributes! { aria-describedby="shipping-help" },
                                                field_legend("Shipping address")
                                                field_description(attrs: attributes! { id="shipping-help" }, "Where should we send your order?")
                                                field_group(
                                                    field(
                                                        field_label(for_id: "shipping-name", "Recipient")
                                                        input(autocomplete: "shipping name", attrs: attributes! { id="shipping-name" })
                                                    )
                                                    field_separator("Address")
                                                    field(
                                                        field_label(for_id: "shipping-street", "Street address")
                                                        input(autocomplete: "shipping address-line1", attrs: attributes! { id="shipping-street" })
                                                    )
                                                    field(
                                                        field_label(for_id: "shipping-city", "City")
                                                        input(autocomplete: "shipping address-level2", attrs: attributes! { id="shipping-city" })
                                                    )
                                                )
                                            )
                                        </div>
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "floating",
                                    popover(
                                        popover_trigger(target: "above", "Open above")
                                        popover_content(
                                            id: "above",
                                            side: FloatingSide::Top,
                                            "Positioned with FloatingSide::Top"
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "hover_card",
                                    hover_card(
                                        <a href="/docs">"Topcoat Docs"</a>
                                        hover_card_content("Browse installation guides.")
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "input",
                                    <div class="grid w-full gap-3">
                                        <div id="example-input-text" data-example="Text" class="min-w-0">
                                            input(
                                                name: "full_name", autocomplete: "name",
                                                placeholder: "Full name",
                                                attrs: attributes! { aria-label="Full name" }
                                            )
                                        </div>
                                        <div id="example-input-email" data-example="Email" class="min-w-0">
                                            input(
                                                input_type: InputType::Email,
                                                autocomplete: "email",
                                                placeholder: "Email address",
                                                attrs: attributes! { aria-label="Email address" }
                                            )
                                        </div>
                                        <div id="example-input-tel" data-example="Phone number" class="min-w-0">
                                            input(
                                                input_type: InputType::Tel,
                                                autocomplete: "tel",
                                                placeholder: "Phone number",
                                                attrs: attributes! { aria-label="Phone number" }
                                            )
                                        </div>
                                        <div id="example-input-password" data-example="Password" class="min-w-0">
                                            input(
                                                input_type: InputType::Password,
                                                autocomplete: "new-password",
                                                placeholder: "New password",
                                                attrs: attributes! { aria-label="New password" }
                                            )
                                        </div>
                                        <div id="example-input-search" data-example="Search" class="min-w-0" hidden=(true)>
                                            input(
                                                input_type: InputType::Search,
                                                placeholder: "Search projects",
                                                attrs: attributes! { aria-label="Search projects" }
                                            )
                                        </div>
                                        <div id="example-input-url" data-example="URL" class="min-w-0" hidden=(true)>
                                            input(
                                                input_type: InputType::Url,
                                                autocomplete: "url",
                                                placeholder: "https://example.com",
                                                attrs: attributes! { aria-label="Website" }
                                            )
                                        </div>
                                        <div id="example-input-number" data-example="Number" class="min-w-0" hidden=(true)>
                                            input(
                                                input_type: InputType::Number,
                                                value: "3",
                                                attrs: attributes! { aria-label="Quantity" min="1" max="99" }
                                            )
                                        </div>
                                        <div id="example-input-date" data-example="Date" class="min-w-0" hidden=(true)>
                                            input(
                                                input_type: InputType::Date,
                                                attrs: attributes! { aria-label="Start date" }
                                            )
                                        </div>
                                        <div id="example-input-file" data-example="File" class="min-w-0" hidden=(true)>
                                            input(
                                                input_type: InputType::File,
                                                attrs: attributes! { aria-label="Choose a file" }
                                            )
                                        </div>
                                        <div id="example-input-required" data-example="Required" class="min-w-0" hidden=(true)>
                                            input(
                                                placeholder: "Project name (required)",
                                                required: true,
                                                attrs: attributes! { aria-label="Project name" }
                                            )
                                        </div>
                                        <div id="example-input-readonly" data-example="Read-only" class="min-w-0" hidden=(true)>
                                            input(
                                                value: "Order #1024",
                                                readonly: true,
                                                attrs: attributes! { aria-label="Order number" }
                                            )
                                        </div>
                                        <div id="example-input-disabled" data-example="Disabled" class="min-w-0" hidden=(true)>
                                            input(
                                                value: "Account inactive",
                                                disabled: true,
                                                attrs: attributes! { aria-label="Account status" }
                                            )
                                        </div>
                                        <div id="example-input-invalid" data-example="Invalid email" class="min-w-0" hidden=(true)>
                                            input(
                                                input_type: InputType::Email,
                                                value: "alex.example.com",
                                                required: true,
                                                invalid: true,
                                                attrs: attributes! {
                                                    aria-label="Contact email"
                                                     aria-describedby="input-email-error"
                                                    oninput="this.setAttribute('aria-invalid', String(!this.validity.valid)); this.nextElementSibling.hidden = this.validity.valid"
                                                }
                                            )
                                            <p id="input-email-error" class="mt-2 text-sm text-destructive" role="alert">
                                                "Enter an email address like alex@example.com."
                                            </p>
                                        </div>
                                        <div id="example-input-rtl" data-example="Right to left" class="min-w-0" hidden=(true)>
                                            <div dir="rtl" lang="ar">
                                                input(
                                                    value: "مشروع جديد",
                                                    attrs: attributes! { aria-label="اسم المشروع" }
                                                )
                                            </div>
                                        </div>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "kbd",
                                    <div id="kbd-default" data-example="Key group" class="w-full min-w-0">
                                        kbd(kbd_group("Ctrl + K"))
                                    </div>
                                    <div id="kbd-button" data-example="Button shortcut" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-command-key="" aria-label="Open search" aria-keyshortcuts="/" class="flex items-center gap-4 rounded-md border p-2">
                                            "Open search" kbd(attrs: attributes! { aria-hidden="true" }, "/")
                                        </button>
                                        <input hidden=(true) aria-label="Search commands" class="mt-2 w-full rounded border p-2" placeholder="Search commands">
                                    </div>
                                    <div id="kbd-tooltip" data-example="Tooltip" class="w-full min-w-0" hidden=(true)>
                                        tooltip(
                                            <button type="button" aria-describedby="save-keys">"Save draft"</button>
                                            tooltip_content(attrs: attributes! { id="save-keys" }, "Save " kbd("Ctrl") kbd("S"))
                                        )
                                    </div>
                                    <div id="kbd-group" data-example="Input group" class="w-full min-w-0" hidden=(true)>
                                        input_group(
                                            label: "Search commands",
                                            input(input_type: InputType::Search, placeholder: "Search", attrs: attributes! { aria-label="Search commands" data-search-shortcut="" aria-keyshortcuts="/" })
                                            input_group_addon(align: InputGroupAlign::InlineEnd, kbd("/"))
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "label",
                                    <div id="label-default" data-example="Checkbox" class="flex items-center justify-center gap-2 min-w-0">
                                        label(for_id: "updates", "Updates")
                                        checkbox(attrs: attributes! { id="updates" })
                                    </div>
                                    <div id="label-explicit" data-example="Explicit association" class="flex items-center justify-center gap-2 min-w-0" hidden=(true)>
                                        <div class="grid gap-2">
                                            label(for_id: "display-name", "Display name")
                                            <input type="text" id="display-name" class="rounded border px-3 py-2">
                                        </div>
                                    </div>
                                    <div id="label-wrap" data-example="Wrapping label" class="flex items-center justify-center gap-2 min-w-0" hidden=(true)>
                                        label(
                                            <input type="checkbox" name="news">
                                            "Subscribe to news"
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "navigation_menu",
                                    navigation_menu(
                                        attrs: attributes! {
                                            aria-label="Topcoat Blocks"
                                            class="@container w-full justify-between rounded-xl border border-border bg-background p-2 shadow-xs"
                                        },
                                        <a
                                            href="/components" target="_top" aria-label="Topcoat Blocks home"
                                            class="flex shrink-0 items-center gap-2 pl-1 font-semibold tracking-tight"
                                        >
                                            <img src="/mark.svg" width="24" height="24" alt="">
                                            <span class="hidden @lg:inline">"Topcoat Blocks"</span>
                                        </a>
                                        navigation_menu_list(
                                            attrs: attributes! { class="relative" },
                                            for (title, links) in [
                                                ("Components", [
                                                    ("Foundations", "Buttons, inputs, and dialogs", "/category/foundations"),
                                                    ("Forms", "Selects and date pickers", "/category/forms"),
                                                    ("Charts", "Graphs, gauges, and maps", "/category/charts"),
                                                ]),
                                                ("Resources", [
                                                    ("Getting started", "Build your first Topcoat app", "/docs/start"),
                                                    ("Theming", "Customize colors and corners", "/docs/themes"),
                                                    ("Agent skill", "Install shared coding guides", "/docs/skill"),
                                                ]),
                                            ] {
                                                navigation_menu_item(
                                                    attrs: attributes! {
                                                        class="static! [&>div]:pt-4! [&:nth-child(2)>div]:right-0 [&:nth-child(2)>div]:left-auto!"
                                                    },
                                                    navigation_menu_trigger(
                                                        attrs: attributes! { class="px-2!" },
                                                        (title)
                                                    )
                                                    navigation_menu_content(
                                                        attrs: attributes! { class="w-56 [&_a]:py-2!" },
                                                        for (name, description, href) in links {
                                                            navigation_menu_link(
                                                                href: href,
                                                                target: "_top",
                                                                <span class="font-medium">(name)</span>
                                                                <span class="text-xs text-muted-foreground">(description)</span>
                                                            )
                                                        }
                                                    )
                                                )
                                            }
                                            navigation_menu_item(
                                                attrs: attributes! { class="hidden @sm:block" },
                                                navigation_menu_link(
                                                    variant: NavigationMenuLinkVariant::Trigger,
                                                    href: "/docs/themes",
                                                    target: "_top",
                                                    "Themes"
                                                )
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "pagination",
                                    <div id="pagination-default" data-example="Compact" class="w-full min-w-0">
                                        pagination(
                                            attrs: attributes! { data-pager="" },
                                            pagination_content(
                                                for page in 1..=3 {
                                                    pagination_item(pagination_link(
                                                        active: page == 1,
                                                        href: format!("#page-{page}"),
                                                        attrs: attributes! { data-page=(page) },
                                                        (page)
                                                    ))
                                                }
                                            )
                                        )
                                        <output class="block mt-2 text-center text-sm">"Page 1 of 3"</output>
                                    </div>
                                    <div id="pagination-icons" data-example="Icons only" class="w-full min-w-0" hidden=(true)>
                                        pagination(
                                            attrs: attributes! { data-pager="" },
                                            pagination_content(
                                                pagination_item(pagination_link(href: "#pages", attrs: attributes! { aria-label="Previous page"  data-move="-1" }, "‹"))
                                                pagination_item(pagination_link(active: false, href: "#page-1", attrs: attributes! { data-page="1" }, "1"))
                                                pagination_item(pagination_link(active: true, href: "#page-2", attrs: attributes! { data-page="2" }, "2"))
                                                pagination_item(pagination_link(active: false, href: "#page-3", attrs: attributes! { data-page="3" }, "3"))
                                                pagination_item(pagination_link(href: "#pages", attrs: attributes! { aria-label="Next page"  data-move="1" }, "›"))
                                            )
                                        )
                                        <output class="block mt-2 text-center text-sm">"Page 2 of 3"</output>
                                    </div>
                                    <div id="pagination-first" data-example="First page" class="w-full min-w-0" hidden=(true)>
                                        pagination(
                                            attrs: attributes! { data-pager="" },
                                            pagination_content(
                                                pagination_item(pagination_previous(disabled: true, attrs: attributes! { data-move="-1" }))
                                                pagination_item(pagination_link(active: true, href: "#page-1", attrs: attributes! { data-page="1" }, "1"))
                                                pagination_item(pagination_link(active: false, href: "#page-2", attrs: attributes! { data-page="2" }, "2"))
                                                pagination_item(pagination_link(active: false, href: "#page-3", attrs: attributes! { data-page="3" }, "3"))
                                                pagination_item(pagination_next(href: "#pages", attrs: attributes! { data-move="1" }))
                                            )
                                        )
                                        <output class="block mt-2 text-center text-sm">"Page 1 of 3"</output>
                                    </div>
                                    <div id="pagination-last" data-example="Last page" class="w-full min-w-0" hidden=(true)>
                                        pagination(
                                            attrs: attributes! { data-pager="" },
                                            pagination_content(
                                                pagination_item(pagination_previous(href: "#pages", attrs: attributes! { data-move="-1" }))
                                                pagination_item(pagination_link(active: false, href: "#page-1", attrs: attributes! { data-page="1" }, "1"))
                                                pagination_item(pagination_link(active: false, href: "#page-2", attrs: attributes! { data-page="2" }, "2"))
                                                pagination_item(pagination_link(active: true, href: "#page-3", attrs: attributes! { data-page="3" }, "3"))
                                                pagination_item(pagination_next(disabled: true, attrs: attributes! { data-move="1" }))
                                            )
                                        )
                                        <output class="block mt-2 text-center text-sm">"Page 3 of 3"</output>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "popover",
                                    <div id="popover-default" data-example="Details" class="min-w-0 text-center">
                                        popover(
                                            popover_trigger(target: "help", "Show details")
                                            popover_content(id: "help", "Saved to your workspace.")
                                        )
                                    </div>
                                    <div id="popover-start" data-example="Form · start" class="min-w-0 text-center" hidden=(true)>
                                        popover(
                                            popover_trigger(target: "rename-start", "Rename project")
                                            popover_content(
                                                id: "rename-start", align: FloatingAlign::Start,
                                                label: "Rename project",
                                                attrs: attributes! { role="dialog"  class="w-56" },
                                                <form data-rename="" class="grid gap-3">
                                                    <label class="grid gap-1">"Project name"
                                                        <input autofocus=(true) required=(true) name="project" value="Alpine" class="w-full rounded border p-2">
                                                    </label>
                                                    <div class="flex justify-end gap-3">
                                                        <button type="button" popovertarget="rename-start" popovertargetaction="hide">"Cancel"</button>
                                                        <button type="submit" class="font-semibold">"Save"</button>
                                                    </div>
                                                </form>
                                            )
                                        )
                                        <output class="block mt-2">"Alpine"</output>
                                    </div>
                                    <div id="popover-center" data-example="Form · center" class="min-w-0 text-center" hidden=(true)>
                                        popover(
                                            popover_trigger(target: "rename-center", "Rename project")
                                            popover_content(
                                                id: "rename-center", align: FloatingAlign::Center,
                                                label: "Rename project",
                                                attrs: attributes! { role="dialog"  class="w-56" },
                                                <form data-rename="" class="grid gap-3">
                                                    <label class="grid gap-1">"Project name"
                                                        <input autofocus=(true) required=(true) name="project" value="Alpine" class="w-full rounded border p-2">
                                                    </label>
                                                    <div class="flex justify-end gap-3">
                                                        <button type="button" popovertarget="rename-center" popovertargetaction="hide">"Cancel"</button>
                                                        <button type="submit" class="font-semibold">"Save"</button>
                                                    </div>
                                                </form>
                                            )
                                        )
                                        <output class="block mt-2">"Alpine"</output>
                                    </div>
                                    <div id="popover-end" data-example="Form · end" class="min-w-0 text-center" hidden=(true)>
                                        popover(
                                            popover_trigger(target: "rename-end", "Rename project")
                                            popover_content(
                                                id: "rename-end", align: FloatingAlign::End,
                                                label: "Rename project",
                                                attrs: attributes! { role="dialog"  class="w-56" },
                                                <form data-rename="" class="grid gap-3">
                                                    <label class="grid gap-1">"Project name"
                                                        <input autofocus=(true) required=(true) name="project" value="Alpine" class="w-full rounded border p-2">
                                                    </label>
                                                    <div class="flex justify-end gap-3">
                                                        <button type="button" popovertarget="rename-end" popovertargetaction="hide">"Cancel"</button>
                                                        <button type="submit" class="font-semibold">"Save"</button>
                                                    </div>
                                                </form>
                                            )
                                        )
                                        <output class="block mt-2">"Alpine"</output>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "progress",
                                    <div id="progress-default" data-example="Default" class="w-full min-w-0">
                                        progress(
                                            value: 62.0,
                                            label: "Uploading"
                                        )
                                    </div>
                                    <div id="progress-labeled" data-example="Label and value" class="w-full min-w-0" hidden=(true)>
                                        <label class="grid gap-2">"Library sync · 7 of 10"
                                            progress(value: 7.0, max: 10.0)
                                        </label>
                                    </div>
                                    <div id="progress-live" data-example="Interactive progress" class="w-full min-w-0" hidden=(true)>
                                        <div class="grid gap-3" data-transfer="">
                                            <label for="file-transfer">"File transfer"</label>
                                            progress(value: 0.0, attrs: attributes! { id="file-transfer" })
                                            <div class="flex items-center justify-between">
                                                <output>"0%"</output>
                                                <button type="button" class="rounded border px-3 py-1">"Advance 25%"</button>
                                            </div>
                                        </div>
                                    </div>
                                    <div id="progress-complete" data-example="Complete" class="w-full min-w-0" hidden=(true)>
                                        <label>"Upload complete · 100%" progress(value: 100.0)</label>
                                    </div>
                                    <div id="progress-pending" data-example="Indeterminate" class="w-full min-w-0" hidden=(true)>
                                        <label class="grid gap-2">"Checking files…"
                                            progress(attrs: attributes! { class="motion-safe:animate-pulse bg-primary/40!" })
                                        </label>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "radio_group",
                                    <div id="radio_group-default" data-example="Default" class="min-w-0 max-w-full">
                                        radio_group(
                                            name: "billing", label: "Billing period",
                                            default_value: "monthly",
                                            radio_group_item(value: "monthly", "Monthly")
                                            radio_group_item(value: "annual", "Annual")
                                        )
                                    </div>
                                    <div id="radio_group-horizontal" data-example="Horizontal" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "row", label: "Billing period",
                                            orientation: RadioGroupOrientation::Horizontal,
                                            radio_group_item(value: "monthly", "Monthly")
                                            radio_group_item(value: "annual", "Annual")
                                        )
                                    </div>
                                    <div id="radio_group-vertical" data-example="Vertical" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "column", label: "Billing period",
                                            orientation: RadioGroupOrientation::Vertical,
                                            radio_group_item(value: "monthly", "Monthly")
                                            radio_group_item(value: "annual", "Annual")
                                        )
                                    </div>
                                    <div id="radio_group-description" data-example="With descriptions" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "shipping", label: "Delivery speed",
                                            radio_group_item(value: "standard",
                                                "Standard" <span class="block text-xs text-muted-foreground">"3–5 business days"</span>
                                            )
                                            radio_group_item(value: "express",
                                                "Express" <span class="block text-xs text-muted-foreground">"Next business day"</span>
                                            )
                                        )
                                    </div>
                                    <div id="radio_group-cards" data-example="Choice cards" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "plan", label: "Plan",
                                            default_value: "free",
                                            field_choice(
                                                radio_group_item(attrs: attributes! { value="free" aria-describedby="planFree-help" })
                                                <span class="grid min-w-0 gap-1">
                                                    <strong>"Free"</strong>
                                                    <span id="planFree-help" class="text-xs text-muted-foreground">"For personal projects"</span>
                                                </span>
                                            )
                                            field_choice(
                                                radio_group_item(attrs: attributes! { value="pro" aria-describedby="planPro-help" })
                                                <span class="grid min-w-0 gap-1">
                                                    <strong>"Pro"</strong>
                                                    <span id="planPro-help" class="text-xs text-muted-foreground">"For teams of up to ten"</span>
                                                </span>
                                            )
                                        )
                                    </div>
                                    <div id="radio_group-plans" data-example="Subscription plans" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            radio_group(
                                                name: "subscription", label: "Subscription",
                                                default_value: "free",
                                                attrs: attributes! { onchange="this.nextElementSibling.value = this.querySelector(':checked').value === 'pro' ? '$24 / month' : '$0 / month'" },
                                                field_choice(
                                                    radio_group_item(attrs: attributes! { value="free" aria-describedby="subscriptionFree-help" })
                                                    <span class="grid min-w-0 gap-1">
                                                        <strong>"Free"</strong>
                                                        <span id="subscriptionFree-help" class="text-xs text-muted-foreground">"For personal projects"</span>
                                                    </span>
                                                )
                                                field_choice(
                                                    radio_group_item(attrs: attributes! { value="pro" aria-describedby="subscriptionPro-help" })
                                                    <span class="grid min-w-0 gap-1">
                                                        <strong>"Pro"</strong>
                                                        <span id="subscriptionPro-help" class="text-xs text-muted-foreground">"For teams of up to ten"</span>
                                                    </span>
                                                )
                                            )
                                            <output class="text-sm font-medium">"$0 / month"</output>
                                        </div>
                                    </div>
                                    <div id="radio_group-fieldset" data-example="Fieldset and legend" class="min-w-0 max-w-full" hidden=(true)>
                                        field_set(
                                            field_legend("Billing period")
                                            field_description("Choose how often you pay.")
                                            radio_group(
                                                name: "period", label: "Billing period",
                                                radio_group_item(value: "monthly", "Monthly")
                                                radio_group_item(value: "annual", "Annual")
                                            )
                                        )
                                    </div>
                                    <div id="radio_group-selected" data-example="Default selection" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "start", label: "Billing period",
                                            default_value: "annual",
                                            radio_group_item(value: "monthly", "Monthly")
                                            radio_group_item(value: "annual", "Annual")
                                        )
                                    </div>
                                    <div id="radio_group-disabled" data-example="Disabled item" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "available", label: "Billing period",
                                            default_value: "monthly",
                                            radio_group_item(value: "monthly", "Monthly")
                                            radio_group_item(value: "annual", disabled: true, "Annual")
                                        )
                                    </div>
                                    <div id="radio_group-disabled-group" data-example="Disabled group" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "locked-plan", label: "Billing period",
                                            default_value: "monthly", disabled: true,
                                            radio_group_item(value: "monthly", "Monthly")
                                            radio_group_item(value: "annual", "Annual")
                                        )
                                    </div>
                                    <div id="radio_group-required" data-example="Required" class="min-w-0 max-w-full" hidden=(true)>
                                        <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').value = 'Confirmed'">
                                            radio_group(
                                                name: "required-plan", label: "Billing period",
                                                required: true,
                                                radio_group_item(value: "monthly", "Monthly")
                                                radio_group_item(value: "annual", "Annual")
                                            )
                                            <button type="submit" class="rounded-md border border-border px-3 py-1 text-sm">"Confirm"</button>
                                            <output class="text-sm"></output>
                                        </form>
                                    </div>
                                    <div id="radio_group-invalid" data-example="Invalid" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            radio_group(
                                                name: "invalid-plan", label: "Billing period",
                                                required: true, invalid: true, attrs: attributes! { aria-describedby="plan-error" },
                                                radio_group_item(value: "monthly", invalid: true, "Monthly")
                                                radio_group_item(value: "annual", invalid: true, "Annual")
                                            )
                                            field_error(attrs: attributes! { id="plan-error" }, "Choose a billing period.")
                                        </div>
                                    </div>
                                    <div id="radio_group-spacing" data-example="Custom spacing" class="min-w-0 max-w-full" hidden=(true)>
                                        radio_group(
                                            name: "spaced", label: "Billing period",
                                            spacing: 6,
                                            radio_group_item(value: "monthly", "Monthly")
                                            radio_group_item(value: "annual", "Annual")
                                        )
                                    </div>
                                    <div id="radio_group-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                        <div dir="rtl" lang="ar">
                                            radio_group(
                                                name: "ar-period", label: "الفترة",
                                                orientation: RadioGroupOrientation::Horizontal,
                                                radio_group_item(value: "monthly", "شهري")
                                                radio_group_item(value: "annual", "سنوي")
                                            )
                                        </div>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "select",
                                    <div id="select-default" data-example="Custom select" class="min-w-0 w-full max-w-72">
                                        custom_select(
                                            label: "Fruit", name: "fruit", placeholder: "Choose a fruit",
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "cherry", label: "Cherry")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                    </div>
                                    <div id="select-initial" data-example="Initial value" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Fruit", selected: "mango",
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "cherry", label: "Cherry")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                    </div>
                                    <div id="select-groups" data-example="Grouped options" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Produce",
                                            select_group(
                                                label: "Fruit",
                                                select_option(value: "apple", label: "Apple")
                                                select_option(value: "banana", label: "Banana")
                                                select_option(value: "mango", label: "Mango")
                                            )
                                            select_group(
                                                label: "Vegetables",
                                                select_option(value: "carrot", label: "Carrot")
                                                select_option(value: "kale", label: "Kale")
                                                select_option(value: "onion", label: "Onion")
                                            )
                                        )
                                    </div>
                                    <div id="select-icons" data-example="Options with icons" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Folder", selected: "inbox",
                                            select_option(value: "inbox", label: "Inbox", icon(data: iconify_icon!("lucide:inbox")) "Inbox")
                                            select_option(value: "archive", label: "Archive", icon(data: iconify_icon!("lucide:archive")) "Archive")
                                            select_option(value: "trash", label: "Trash", icon(data: iconify_icon!("lucide:trash-2")) "Trash")
                                        )
                                    </div>
                                    <div id="select-trigger" data-example="Custom trigger" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Destination", placeholder: "Move to…",
                                            select_trigger(
                                                icon(data: iconify_icon!("lucide:folder"))
                                                <span data-value=""></span>
                                                icon(data: iconify_icon!("lucide:chevrons-up-down"))
                                            )
                                            select_option(value: "inbox", label: "Inbox", icon(data: iconify_icon!("lucide:inbox")) "Inbox")
                                            select_option(value: "archive", label: "Archive", icon(data: iconify_icon!("lucide:archive")) "Archive")
                                            select_option(value: "trash", label: "Trash", icon(data: iconify_icon!("lucide:trash-2")) "Trash")
                                        )
                                    </div>
                                    <div id="select-rich" data-example="Custom rows" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Assignee",
                                            select_option(value: "avery", label: "Avery", keywords: "Design",
                                                <span class="grid"><strong>"Avery"</strong><span class="text-xs text-muted-foreground">"Design"</span></span>
                                            )
                                            select_option(value: "sam", label: "Sam", keywords: "Engineering",
                                                <span class="grid"><strong>"Sam"</strong><span class="text-xs text-muted-foreground">"Engineering"</span></span>
                                            )
                                            select_option(value: "cleo", label: "Cleo", keywords: "Research",
                                                <span class="grid"><strong>"Cleo"</strong><span class="text-xs text-muted-foreground">"Research"</span></span>
                                            )
                                        )
                                    </div>
                                    <div id="select-align" data-example="Align selected item" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Fruit", selected: "banana", align_item: true,
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "cherry", label: "Cherry")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                    </div>
                                    <div id="select-scroll" data-example="Scrollable list" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "City",
                                            for city in ["Athens", "Berlin", "Cairo", "Delhi", "Hanoi", "Lisbon", "Lyon", "Oslo", "Paris", "Rome", "Seoul", "Tokyo"] {
                                                select_option(value: city, label: city)
                                            }
                                        )
                                    </div>
                                    <div id="select-clear" data-example="Clear selection" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Fruit", selected: "apple", clearable: true,
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "cherry", label: "Cherry")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                    </div>
                                    <div id="select-option" data-example="Disabled option" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Plan",
                                            select_option(value: "starter", label: "Starter")
                                            select_option(value: "team", label: "Team", disabled: true)
                                            select_option(value: "pro", label: "Pro")
                                        )
                                    </div>
                                    <div id="select-disabled" data-example="Disabled" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Fruit", disabled: true, selected: "cherry",
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "cherry", label: "Cherry")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                    </div>
                                    <div id="select-invalid" data-example="Invalid" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "Fruit", invalid: true,
                                            select_option(value: "apple", label: "Apple")
                                            select_option(value: "banana", label: "Banana")
                                            select_option(value: "cherry", label: "Cherry")
                                            select_option(value: "mango", label: "Mango")
                                        )
                                        <p class="mt-2 text-sm text-destructive">"Choose a fruit to continue."</p>
                                    </div>
                                    <div id="select-form" data-example="Required form" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').value = new FormData(this).get('fruit')">
                                            custom_select(
                                                label: "Fruit", name: "fruit", required: true,
                                                select_option(value: "apple", label: "Apple")
                                                select_option(value: "banana", label: "Banana")
                                                select_option(value: "cherry", label: "Cherry")
                                                select_option(value: "mango", label: "Mango")
                                            )
                                            <div class="flex gap-3">
                                                <button type="submit" class="rounded-md border border-border px-3 py-1">"Confirm"</button>
                                                <button type="reset">"Reset"</button>
                                            </div>
                                            <output></output>
                                        </form>
                                    </div>
                                    <div id="select-rtl" data-example="Right to left" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        custom_select(
                                            label: "فاكهة", attrs: attributes! { dir="rtl" lang="ar" }, placeholder: "اختر فاكهة",
                                            select_option(value: "تفاح", label: "تفاح")
                                            select_option(value: "موز", label: "موز")
                                            select_option(value: "كرز", label: "كرز")
                                        )
                                    </div>
                                    <div id="select-native" data-example="Native select" class="min-w-0 w-full max-w-72" hidden=(true)>
                                        select(
                                            attrs: attributes! { aria-label="Plan" },
                                            <option>"Starter"</option>
                                            <option>"Team"</option>
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "separator",
                                    <div id="separator-default" data-example="Horizontal" class="w-full min-w-0">
                                        <div class="grid w-full gap-2">
                                            "Projects"
                                            separator()
                                            "Archive"
                                        </div>
                                    </div>
                                    <div id="separator-vertical" data-example="Vertical" class="w-full min-w-0" hidden=(true)>
                                        <div class="flex h-6 items-center justify-center gap-3">
                                            <span>"Drafts"</span> separator(orientation: SeparatorOrientation::Vertical) <span>"Published"</span>
                                        </div>
                                    </div>
                                    <div id="separator-list" data-example="Decorative list" class="w-full min-w-0" hidden=(true)>
                                        <div class="grid gap-3">
                                            <strong>"Team members"</strong>
                                            <p>"Jules · Editor"</p>
                                            separator(attrs: attributes! { aria-hidden="true" })
                                            <p>"Avery · Designer"</p>
                                        </div>
                                    </div>
                                    <div id="separator-menu" data-example="Navigation groups" class="w-full min-w-0" hidden=(true)>
                                        <nav aria-label="Project links" class="grid gap-2">
                                            <a href="/components" target="_top">"Components"</a>
                                            <a href="/docs/start" target="_top">"Docs"</a>
                                            separator()
                                            <a href="/docs/themes" target="_top">"Themes"</a>
                                        </nav>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "sheet",
                                    <div id="sheet-default" data-example="Right" class="w-full min-w-0">
                                        <button type="button" data-open="">"Open sheet"</button>
                                        sheet(
                                            open: false,
                                            close_on_backdrop: true,
                                            label: "Preview",
                                            sheet_content(
                                                <p>"Preview"</p>
                                                <form method="dialog"><button>"Close"</button></form>
                                            )
                                        )
                                    </div>
                                    <div id="sheet-left" data-example="Left" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="">"Open Left sheet"</button>
                                        sheet(
                                            open: false, close_on_backdrop: true, label: "Reading list",
                                            sheet_content(
                                                side: SheetSide::Left,
                                                attrs: attributes! { class="max-h-[85dvh]!" },
                                                <form method="dialog" class="flex items-center justify-between">
                                                    <h2 class="font-semibold">"Reading list"</h2>
                                                    <button autofocus=(true)>"Close"</button>
                                                </form>
                                                <div class="min-h-0 overflow-y-auto" tabindex="0" role="region" aria-label="Chapters">
                                                    for chapter in 1..=18 {
                                                        <p class="border-b py-2">(format!("Chapter {chapter}"))</p>
                                                    }
                                                </div>
                                            )
                                        )
                                    </div>
                                    <div id="sheet-top" data-example="Top" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="">"Open Top sheet"</button>
                                        sheet(
                                            open: false, close_on_backdrop: true, label: "Reading list",
                                            sheet_content(
                                                side: SheetSide::Top,
                                                attrs: attributes! { class="max-h-[85dvh]!" },
                                                <form method="dialog" class="flex items-center justify-between">
                                                    <h2 class="font-semibold">"Reading list"</h2>
                                                    <button autofocus=(true)>"Close"</button>
                                                </form>
                                                <div class="min-h-0 overflow-y-auto" tabindex="0" role="region" aria-label="Chapters">
                                                    for chapter in 1..=18 {
                                                        <p class="border-b py-2">(format!("Chapter {chapter}"))</p>
                                                    }
                                                </div>
                                            )
                                        )
                                    </div>
                                    <div id="sheet-bottom" data-example="Bottom" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="">"Open Bottom sheet"</button>
                                        sheet(
                                            open: false, close_on_backdrop: true, label: "Reading list",
                                            sheet_content(
                                                side: SheetSide::Bottom,
                                                attrs: attributes! { class="max-h-[85dvh]!" },
                                                <form method="dialog" class="flex items-center justify-between">
                                                    <h2 class="font-semibold">"Reading list"</h2>
                                                    <button autofocus=(true)>"Close"</button>
                                                </form>
                                                <div class="min-h-0 overflow-y-auto" tabindex="0" role="region" aria-label="Chapters">
                                                    for chapter in 1..=18 {
                                                        <p class="border-b py-2">(format!("Chapter {chapter}"))</p>
                                                    }
                                                </div>
                                            )
                                        )
                                    </div>
                                    <div id="sheet-custom" data-example="Custom close" class="w-full min-w-0" hidden=(true)>
                                        <button type="button" data-open="">"Open Right sheet"</button>
                                        sheet(
                                            open: false, close_on_backdrop: true, label: "Reading list",
                                            sheet_content(
                                                side: SheetSide::Right,
                                                attrs: attributes! { class="max-h-[85dvh]!" },
                                                <form method="dialog" class="flex items-center justify-between">
                                                    <h2 class="font-semibold">"Reading list"</h2>
                                                    <button aria-label="Close reading list" autofocus=(true)>icon(data: iconify_icon!("lucide:x"))</button>
                                                </form>
                                                <div class="min-h-0 overflow-y-auto" tabindex="0" role="region" aria-label="Chapters">
                                                    for chapter in 1..=18 {
                                                        <p class="border-b py-2">(format!("Chapter {chapter}"))</p>
                                                    }
                                                </div>
                                            )
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "sidebar",
                                    <div id="sidebar-default" data-example="Static" class="w-full min-w-0">
                                        sidebar_provider(
                                            sidebar(
                                                collapsible: SidebarCollapsible::None,
                                                sidebar_content(
                                                    <a href="/docs">"Documentation"</a>
                                                    <a href="/docs/themes">"Themes"</a>
                                                )
                                            )
                                        )
                                    </div>
                                    <div id="sidebar-icons" data-example="Collapse to icons" class="w-full min-w-0" hidden=(true)>
                                        sidebar_provider(
                                            attrs: attributes! { data-demo-sidebar="icons" },
                                            sidebar(
                                                collapsible: SidebarCollapsible::Icon,
                                                sheet_attrs: attributes! { id="links-icons" },
                                                sidebar_content(

                                                    sidebar_menu(
                                                        sidebar_menu_item(
                                                            sidebar_menu_button(
                                                                href: Some("/components"), tooltip: Some("Components"),
                                                                attrs: attributes! { target="_top" aria-label="Components" },
                                                                icon(data: iconify_icon!("lucide:blocks")) <span>"Components"</span>
                                                            )
                                                        )
                                                        sidebar_menu_item(
                                                            sidebar_menu_button(
                                                                href: Some("/docs/start"), tooltip: Some("Docs"),
                                                                attrs: attributes! { target="_top" aria-label="Docs" },
                                                                icon(data: iconify_icon!("lucide:book")) <span>"Docs"</span>
                                                            )

                                                        )
                                                    )
                                                )
                                            )
                                            <div class="flex flex-1 flex-col items-center justify-center gap-2">
                                                sidebar_trigger(
                                                    open: true,
                                                    attrs: attributes! { aria-controls="links-icons" aria-keyshortcuts="Alt+B" }
                                                )
                                                <small>"Alt + B"</small>
                                            </div>
                                        )
                                    </div>
                                    <div id="sidebar-mobile" data-example="Mobile drawer" class="w-full min-w-0" hidden=(true)>
                                        sidebar_provider(
                                            attrs: attributes! { data-demo-sidebar="mobile" },
                                            sidebar(
                                                collapsible: SidebarCollapsible::Offcanvas,
                                                sheet_attrs: attributes! { id="links-mobile" },
                                                sidebar_content(
                                                    <form method="dialog"><button autofocus=(true)>"Close sidebar"</button></form>
                                                    sidebar_menu(
                                                        sidebar_menu_item(
                                                            sidebar_menu_button(
                                                                href: Some("/components"), tooltip: Some("Components"),
                                                                attrs: attributes! { target="_top" aria-label="Components" },
                                                                icon(data: iconify_icon!("lucide:blocks")) <span>"Components"</span>
                                                            )
                                                        )
                                                        sidebar_menu_item(
                                                            sidebar_menu_button(
                                                                href: Some("/docs/start"), tooltip: Some("Docs"),
                                                                attrs: attributes! { target="_top" aria-label="Docs" },
                                                                icon(data: iconify_icon!("lucide:book")) <span>"Docs"</span>
                                                            )

                                                        )
                                                    )
                                                )
                                            )
                                            <div class="flex flex-1 flex-col items-center justify-center gap-2">
                                                sidebar_trigger(
                                                    open: false,
                                                    attrs: attributes! { aria-controls="links-mobile" aria-keyshortcuts="Alt+B" }
                                                )
                                                <small>"Alt + B"</small>
                                            </div>
                                        )
                                    </div>
                                    <div id="sidebar-nested" data-example="Nested links and shortcut" class="w-full min-w-0" hidden=(true)>
                                        sidebar_provider(
                                            attrs: attributes! { data-demo-sidebar="nested" },
                                            sidebar(
                                                collapsible: SidebarCollapsible::Icon,
                                                sheet_attrs: attributes! { id="links-nested" },
                                                sidebar_content(

                                                    sidebar_menu(
                                                        sidebar_menu_item(
                                                            sidebar_menu_button(
                                                                href: Some("/components"), tooltip: Some("Components"),
                                                                attrs: attributes! { target="_top" aria-label="Components" },
                                                                icon(data: iconify_icon!("lucide:blocks")) <span>"Components"</span>
                                                            )
                                                        )
                                                        sidebar_menu_item(
                                                            sidebar_menu_button(
                                                                href: Some("/docs/start"), tooltip: Some("Docs"),
                                                                attrs: attributes! { target="_top" aria-label="Docs" },
                                                                icon(data: iconify_icon!("lucide:book")) <span>"Docs"</span>
                                                            )
                                                            sidebar_menu_sub(
                                                                sidebar_menu_sub_item(
                                                                    sidebar_menu_sub_button(href: "/docs/themes", attrs: attributes! { target="_top" }, "Themes")
                                                                )
                                                                sidebar_menu_sub_item(
                                                                    sidebar_menu_sub_button(href: "/docs/install", attrs: attributes! { target="_top" }, "Install")
                                                                )
                                                            )
                                                        )
                                                    )
                                                )
                                            )
                                            <div class="flex flex-1 flex-col items-center justify-center gap-2">
                                                sidebar_trigger(
                                                    open: true,
                                                    attrs: attributes! { aria-controls="links-nested" aria-keyshortcuts="Alt+B" }
                                                )
                                                <small>"Alt + B"</small>
                                            </div>
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "skeleton",
                                    <div id="skeleton-default" data-example="Text" class="w-full min-w-0">
                                        <div aria-busy="true" aria-label="Loading preview" role="group">
                                            <div aria-hidden="true" class="grid gap-3">
                                                skeleton(attrs: attributes! { class="h-4 w-3/4" })
                                                skeleton(attrs: attributes! { class="h-4 w-full" })
                                                skeleton(attrs: attributes! { class="h-4 w-1/2" })
                                            </div>
                                        </div>
                                    </div>
                                    <div id="skeleton-avatar" data-example="Avatar" class="w-full min-w-0" hidden=(true)>
                                        <div aria-busy="true" aria-label="Loading preview" role="group">
                                            <div aria-hidden="true" class="grid gap-3">
                                                <div class="flex gap-3 items-center">
                                                    skeleton(attrs: attributes! { class="size-12 rounded-full!" })
                                                    skeleton(attrs: attributes! { class="h-4 w-32" })
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                    <div id="skeleton-card" data-example="Card" class="w-full min-w-0" hidden=(true)>
                                        <div aria-busy="true" aria-label="Loading preview" role="group">
                                            <div aria-hidden="true" class="grid gap-3">
                                                skeleton(attrs: attributes! { class="h-28 w-full" })
                                                skeleton(attrs: attributes! { class="h-4 w-3/4" })
                                                skeleton(attrs: attributes! { class="h-4 w-full" })
                                                skeleton(attrs: attributes! { class="h-4 w-1/2" })
                                            </div>
                                        </div>
                                    </div>
                                    <div id="skeleton-form" data-example="Form" class="w-full min-w-0" hidden=(true)>
                                        <div aria-busy="true" aria-label="Loading preview" role="group">
                                            <div aria-hidden="true" class="grid gap-3">
                                                skeleton(attrs: attributes! { class="h-3 w-20" })
                                                skeleton(attrs: attributes! { class="h-10 w-full" })
                                                skeleton(attrs: attributes! { class="h-8 w-24" })
                                            </div>
                                        </div>
                                    </div>
                                    <div id="skeleton-table" data-example="Table" class="w-full min-w-0" hidden=(true)>
                                        <div aria-busy="true" aria-label="Loading preview" role="group">
                                            <div aria-hidden="true" class="grid gap-3">
                                                for _ in 0..4 {
                                                    <div class="grid grid-cols-3 gap-2">
                                                        for _ in 0..3 { skeleton(attrs: attributes! { class="h-5 w-full" }) }
                                                    </div>
                                                }
                                            </div>
                                        </div>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "spinner",
                                    <div id="spinner-default" data-example="Sizes" class="w-full min-w-0">
                                        <div class="grid grid-cols-4 gap-4">
                                            for size in [16, 24, 32, 48] {
                                                <div class="grid grid-rows-[3rem_auto] place-items-center gap-2">
                                                    spinner(size: topcoat::view::Length::px(size as f32))
                                                    <span class="text-xs text-muted-foreground">(size)"px"</span>
                                                </div>
                                            }
                                        </div>
                                    </div>
                                    <div id="spinner-button" data-example="Loading button" class="w-full min-w-0" hidden=(true)>
                                        button(
                                            button_type: ButtonType::Button,
                                            loading: true,
                                            spinner(decorative: true) "Saving…"
                                        )
                                    </div>
                                    <div id="spinner-badge" data-example="Status badge" class="w-full min-w-0" hidden=(true)>
                                        <span role="status">
                                            badge(variant: BadgeVariant::Outline, spinner(decorative: true) "Processing")
                                        </span>
                                    </div>
                                    <div id="spinner-input" data-example="Input group" class="w-full min-w-0" hidden=(true)>
                                        input_group(
                                            label: "Project lookup",
                                            input(input_type: InputType::Search, value: "Alpine", attrs: attributes! { aria-label="Project" })
                                            input_group_addon(
                                                align: InputGroupAlign::InlineEnd,
                                                <span role="status" class="flex items-center gap-2">
                                                    spinner(decorative: true) "Searching"
                                                </span>
                                            )
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "switch",
                                    <div id="switch-default" data-example="Default" class="min-w-0 max-w-full">
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            switch()
                                            <span>"Notifications"</span>
                                        </label>
                                    </div>
                                    <div id="switch-checked" data-example="Initially checked" class="min-w-0 max-w-full" hidden=(true)>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            switch(checked: true)
                                            <span>"Auto-save"</span>
                                        </label>
                                    </div>
                                    <div id="switch-sizes" data-example="Sizes" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(size: SwitchSize::Sm)
                                                <span>"Small"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(size: SwitchSize::Md)
                                                <span>"Medium"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(size: SwitchSize::Lg)
                                                <span>"Large"</span>
                                            </label>
                                        </div>
                                    </div>
                                    <div id="switch-description" data-example="With description" class="min-w-0 max-w-full" hidden=(true)>
                                        field(
                                            orientation: FieldOrientation::Horizontal,
                                            switch(attrs: attributes! { id="switch-notice" aria-describedby="switch-help" })
                                            field_content(
                                                field_label(for_id: "switch-notice", "Offline mode")
                                                field_description(attrs: attributes! { id="switch-help" }, "Save a copy on this device.")
                                            )
                                        )
                                    </div>
                                    <div id="switch-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(disabled: true)
                                                <span>"Location"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(disabled: true, checked: true)
                                                <span>"Security alerts"</span>
                                            </label>
                                        </div>
                                    </div>
                                    <div id="switch-invalid" data-example="Invalid" class="min-w-0 max-w-full" hidden=(true)>
                                        field(
                                            invalid: true,
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(invalid: true, required: true, attrs: attributes! { aria-describedby="switch-error" })
                                                <span>"Enable backup"</span>
                                            </label>
                                            field_error(attrs: attributes! { id="switch-error" }, "Enable backup to continue.")
                                        )
                                    </div>
                                    <div id="switch-required" data-example="Required" class="min-w-0 max-w-full" hidden=(true)>
                                        <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').value = 'Confirmed'">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(required: true, name: "consent")
                                                <span>"Enable encryption"</span>
                                            </label>
                                            <button type="submit" class="rounded-md border border-border px-3 py-1 text-sm">"Confirm"</button>
                                            <output class="text-sm"></output>
                                        </form>
                                    </div>
                                    <div id="switch-card" data-example="Choice card" class="min-w-0 max-w-full" hidden=(true)>
                                        field_choice(
                                            switch(attrs: attributes! { aria-describedby="quiet-help" })
                                            <span class="grid min-w-0 gap-1">
                                                <strong>"Focus mode"</strong>
                                                <span id="quiet-help" class="text-xs text-muted-foreground">"Silence alerts for an hour"</span>
                                            </span>
                                        )
                                    </div>
                                    <div id="switch-preferences" data-example="Notification preferences" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(name: "email")
                                                <span>"Email"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(name: "sms")
                                                <span>"SMS"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(name: "push")
                                                <span>"Push"</span>
                                            </label>
                                        </div>
                                    </div>
                                    <div id="switch-colors" data-example="Custom colors" class="min-w-0 max-w-full" hidden=(true)>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            switch(checked: true, attrs: attributes! { class="[--primary:#047857]" })
                                            <span>"Available"</span>
                                        </label>
                                    </div>
                                    <div id="switch-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                        <div dir="rtl" lang="ar">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch()
                                                <span>"الإشعارات"</span>
                                            </label>
                                        </div>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "table",
                                    <div id="table-default" data-example="Orders and totals" class="w-full min-w-0">
                                        <div class="w-full overflow-hidden rounded-lg border border-border">
                                            table(
                                                label: "Recent orders",
                                                attrs: attributes! { class="tabular-nums [&_td]:px-3! [&_td]:py-2! [&_th]:px-3! [&_th]:py-2!" },
                                                table_header(
                                                    table_row(
                                                        table_head(scope: TableScope::Col, "Order")
                                                        table_head(scope: TableScope::Col, "Status")
                                                        table_head(scope: TableScope::Col, attrs: attributes! { class="text-right!" }, "Total")
                                                    )
                                                )
                                                table_body(
                                                    for (order, method, status, total) in [
                                                        ("#1048", "Express", "Shipped", 84),
                                                        ("#1047", "Overnight", "Packing", 128),
                                                        ("#1046", "Standard", "Delivered", 36),
                                                    ] {
                                                        table_row(
                                                            table_cell(
                                                                <span class="font-medium">(order)</span>
                                                                <span class="block text-xs text-muted-foreground">(method)</span>
                                                            )
                                                            table_cell(
                                                                badge(
                                                                    variant: BadgeVariant::Outline,
                                                                    match status {
                                                                        "Shipped" => <span class="size-2 rounded-full bg-blue-500"></span>,
                                                                        "Packing" => <span class="size-2 rounded-full bg-amber-500"></span>,
                                                                        _ => <span class="size-2 rounded-full bg-emerald-500"></span>,
                                                                    }
                                                                    (status)
                                                                )
                                                            )
                                                            table_cell(
                                                                attrs: attributes! { class="text-right" },
                                                                (format!("${total}.00"))
                                                            )
                                                        )
                                                    }
                                                )
                                                table_footer(
                                                    table_row(
                                                        table_cell(colspan: 2, "3 orders")
                                                        table_cell(attrs: attributes! { class="text-right" }, "$248.00")
                                                    )
                                                )
                                            )
                                        </div>
                                    </div>
                                    <div id="table-actions" data-example="Row actions and caption" class="w-full min-w-0" hidden=(true)>
                                        <div class="w-full overflow-x-auto [&>[data-slot=table]]:overflow-visible" tabindex="0" role="region" aria-label="Invoices">
                                            table(

                                                table_caption("Invoices · October")
                                                table_header(
                                                    table_row(
                                                        table_head(scope: TableScope::Col, "Invoice")
                                                        table_head(scope: TableScope::Col, "Total")
                                                        table_head(scope: TableScope::Col, "Actions")
                                                    )
                                                )
                                                table_body(
                                                    for (reference, total) in [("INV-12", "$80"), ("INV-13", "$45"), ("INV-14", "$120")] {
                                                        table_row(
                                                            table_head(scope: TableScope::Row, (reference))
                                                            table_cell((total))
                                                            table_cell(
                                                                <button type="button" class="underline" data-invoice=(reference) aria-label=(format!("View {reference}"))>"View"</button>
                                                            )
                                                        )
                                                    }
                                                )
                                            )
                                        </div>
                                        <output class="block text-sm"></output>
                                    </div>
                                    <div id="table-span" data-example="Grouped rows" class="w-full min-w-0" hidden=(true)>
                                        table(
                                            label: "Office hours",
                                            table_header(table_row(
                                                table_head(scope: TableScope::Col, "Day")
                                                table_head(scope: TableScope::Col, "Session")
                                                table_head(scope: TableScope::Col, "Time")
                                            ))
                                            table_body(
                                                table_row(table_cell(rowspan: 2, "Monday") table_cell("Design") table_cell("10 AM"))
                                                table_row(table_cell("Code review") table_cell("2 PM"))
                                                table_row(table_cell("Tuesday") table_cell(colspan: 2, "Closed"))
                                            )
                                        )
                                    </div>
                                    <div id="table-scroll" data-example="Horizontal overflow" class="w-full min-w-0" hidden=(true)>
                                        <div class="w-full overflow-x-auto [&>[data-slot=table]]:overflow-visible" tabindex="0" role="region" aria-label="Invoices">
                                            table(
                                                attrs: attributes! { class="min-w-[36rem]" },
                                                table_caption("Invoices · October")
                                                table_header(
                                                    table_row(
                                                        table_head(scope: TableScope::Col, "Invoice")
                                                        table_head(scope: TableScope::Col, "Total")
                                                        table_head(scope: TableScope::Col, "Billing period")
                                                    )
                                                )
                                                table_body(
                                                    for (reference, total) in [("INV-12", "$80"), ("INV-13", "$45"), ("INV-14", "$120")] {
                                                        table_row(
                                                            table_head(scope: TableScope::Row, (reference))
                                                            table_cell((total))
                                                            table_cell("October 1 – October 31")
                                                        )
                                                    }
                                                )
                                            )
                                        </div>
                                        <output class="block text-sm"></output>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "tabs",
                                    tabs(
                                        attrs: attributes! { class="w-full max-w-xs" },
                                        tabs_list(
                                            attrs: attributes! { role="tablist" aria-label="Component libraries" },
                                            tabs_trigger(
                                                active: true,
                                                href: "#blocks-panel",
                                                attrs: attributes! {
                                                    role="tab" id="blocks-tab"
                                                    aria-controls="blocks-panel" aria-selected="true"
                                                },
                                                "Blocks"
                                            )
                                            tabs_trigger(
                                                href: "#ui-panel",
                                                attrs: attributes! {
                                                    role="tab" id="ui-tab"
                                                    aria-controls="ui-panel" aria-selected="false" tabindex="-1"
                                                },
                                                "Topcoat UI"
                                            )
                                        )
                                        tabs_content(
                                            attrs: attributes! {
                                                role="tabpanel" id="blocks-panel" aria-labelledby="blocks-tab" tabindex="0"
                                            },
                                            <strong>"Topcoat Blocks"</strong>
                                            <p class="mt-1 text-muted-foreground">
                                                "Add a carousel, toast, or slider with the Topcoat Blocks CLI."
                                            </p>
                                        )
                                        tabs_content(
                                            hidden: true,
                                            attrs: attributes! {
                                                role="tabpanel" id="ui-panel" aria-labelledby="ui-tab" tabindex="0"
                                            },
                                            <strong>"Topcoat UI"</strong>
                                            <p class="mt-1 text-muted-foreground">
                                                "Use the Topcoat CLI for built-in components like buttons, tabs, and dialogs."
                                            </p>
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "textarea",
                                    <div id="textarea-default" data-example="Default" class="w-full min-w-0">
                                        textarea(
                                            rows: 4, maxlength: 500, placeholder: "Write a note",
                                            attrs: attributes! { aria-label="Notes" }
                                        )
                                    </div>
                                    <div id="textarea-field" data-example="Field with description" class="w-full min-w-0" hidden=(true)>
                                        field(
                                            field_label(for_id: "summary", "Summary")
                                            textarea(attrs: attributes! { id="summary" aria-describedby="summary-help" })
                                            field_description(attrs: attributes! { id="summary-help" }, "Include the project goal and timeline.")
                                        )
                                    </div>
                                    <div id="textarea-readonly" data-example="Read only" class="w-full min-w-0" hidden=(true)>
                                        textarea(name: "receipt", readonly: true, rows: 2, attrs: attributes! { aria-label="Receipt" }, "Order 4312 has shipped.")
                                    </div>
                                    <div id="textarea-disabled" data-example="Disabled" class="w-full min-w-0" hidden=(true)>
                                        textarea(disabled: true, attrs: attributes! { aria-label="Archived notes" }, "This record is archived.")
                                    </div>
                                    <div id="textarea-invalid" data-example="Invalid" class="w-full min-w-0" hidden=(true)>
                                        field(
                                            field_label(for_id: "comment", "Comment")
                                            textarea(invalid: true, attrs: attributes! { id="comment"  aria-describedby="comment-error" }, "Hi")
                                            <p id="comment-error" class="text-sm text-destructive">"Enter at least 10 characters."</p>
                                        )
                                    </div>
                                    <div id="textarea-submit" data-example="Submit a message" class="w-full min-w-0" hidden=(true)>
                                        <form data-message-form="" class="grid gap-3">
                                            <label for="message-body">"Message"</label>
                                            textarea(required: true, name: "message", placeholder: "Write a message", attrs: attributes! { id="message-body" })
                                            <button type="submit" class="justify-self-end rounded-md border px-3 py-1">"Preview message"</button>
                                            <output class="whitespace-pre-wrap break-words"></output>
                                        </form>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "toggle",
                                    <div id="toggle-default" data-example="Default" class="min-w-0 max-w-full">
                                        toggle("Bold")
                                    </div>
                                    <div id="toggle-outline" data-example="Outline" class="min-w-0 max-w-full" hidden=(true)>
                                        toggle(variant: ToggleVariant::Outline, "Italic")
                                    </div>
                                    <div id="toggle-icon" data-example="Icon only" class="min-w-0 max-w-full" hidden=(true)>
                                        toggle(attrs: attributes! { aria-label="Bold" }, icon(data: iconify_icon!("lucide:bold")))
                                    </div>
                                    <div id="toggle-text" data-example="Icon with text" class="min-w-0 max-w-full" hidden=(true)>
                                        toggle(
                                            icon(data: iconify_icon!("lucide:italic"))
                                            "Italic"
                                        )
                                    </div>
                                    <div id="toggle-bookmark" data-example="Bookmark" class="min-w-0 max-w-full" hidden=(true)>
                                        toggle(
                                            variant: ToggleVariant::Outline,
                                            icon(data: iconify_icon!("lucide:bookmark"), attrs: attributes! { class="peer-checked:fill-current" })
                                            "Bookmark"
                                        )
                                    </div>
                                    <div id="toggle-sizes" data-example="Sizes" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="flex flex-wrap items-center justify-center gap-1">
                                            toggle(size: ToggleSize::Sm, "Small")
                                            toggle(size: ToggleSize::Md, "Medium")
                                            toggle(size: ToggleSize::Lg, "Large")
                                        </div>
                                    </div>
                                    <div id="toggle-selected" data-example="Initially selected" class="min-w-0 max-w-full" hidden=(true)>
                                        toggle(name: "pinned", checked: true, "Pin")
                                    </div>
                                    <div id="toggle-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="flex gap-2">
                                            toggle(disabled: true, "Off")
                                            toggle(checked: true, disabled: true, "On")
                                        </div>
                                    </div>
                                    <div id="toggle-colors" data-example="Custom colors" class="min-w-0 max-w-full" hidden=(true)>
                                        toggle(
                                            checked: true,
                                            attrs: attributes! { class="[--primary:#047857] [--primary-foreground:white]" },
                                            icon(data: iconify_icon!("lucide:check"))
                                            "Approved"
                                        )
                                    </div>
                                    <div id="toggle-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                        <div dir="rtl" lang="ar">
                                            toggle(
                                                icon(data: iconify_icon!("lucide:bookmark"), attrs: attributes! { class="peer-checked:fill-current" })
                                                "إشارة مرجعية"
                                            )
                                        </div>
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "tooltip",
                                    <div class="grid gap-4 text-center">
                                        #[key(group)]
                                        for (group, placements) in [
                                            ("Side", &[
                                                ("Top", FloatingSide::Top, FloatingAlign::Center, "Above"),
                                                ("Left", FloatingSide::Left, FloatingAlign::Center, "Left"),
                                                ("Right", FloatingSide::Right, FloatingAlign::Center, "Right"),
                                                ("Bottom", FloatingSide::Bottom, FloatingAlign::Center, "Below"),
                                            ][..]),
                                            ("Alignment", &[
                                                ("Start", FloatingSide::Bottom, FloatingAlign::Start, "Aligned to start"),
                                                ("Center", FloatingSide::Bottom, FloatingAlign::Center, "Centered below"),
                                                ("End", FloatingSide::Bottom, FloatingAlign::End, "Aligned to end"),
                                            ][..]),
                                        ] {
                                            <div role="group" aria-label=(group) class="grid gap-2">
                                                <span class="text-xs text-muted-foreground">(group)</span>
                                                <div class="flex flex-wrap justify-center gap-2">
                                                    #[key(label)]
                                                    for &(label, side, align, hint) in placements {
                                                        let id = topcoat::view::element_id(cx);
                                                        tooltip(
                                                            button(
                                                                variant: ButtonVariant::Outline,
                                                                size: ButtonSize::Sm,
                                                                button_type: ButtonType::Button,
                                                                attrs: attributes! { aria-describedby=(&id) },
                                                                (label)
                                                            )
                                                            tooltip_content(
                                                                side: side,
                                                                align: align,
                                                                attrs: attributes! { id=(&id) },
                                                                (hint)
                                                            )
                                                        )
                                                    }
                                                </div>
                                            </div>
                                        }
                                    </div>
                                )
                            </div>
                        </div>
                    }
                    if !embedded {
                        if std::env::var_os("RUST_BLOCKS_EXPORT").is_some() {
                            <script defer=(true) src="/example-tabs.js"></script>
                        }
                    }
                </main>
            </body>
        </html>
    })
}
