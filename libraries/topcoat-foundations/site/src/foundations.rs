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
                            <a href="#extensions">"Blocks · 17"</a>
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
                                toast(trigger: "Show toast", message: "Draft saved")
                            )
                            sample(
                                name: "slider",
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
                            )
                            sample(
                                name: "input_group",
                                <div id="group-address" data-example="Workspace address" class="w-full min-w-0">
                                    input_group(
                                        label: "Workspace address",
                                        input(attrs: attributes! { aria-label="Workspace" placeholder="studio" })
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
                                        input(attrs: attributes! { type="search" aria-label="Search" placeholder="Search" accesskey="s" })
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
                                        input(attrs: attributes! { inputmode="decimal" aria-label="Amount" placeholder="0.00" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            <select aria-label="Currency"><option>"USD"</option><option>"EUR"</option><option>"CAD"</option></select>
                                        )
                                    )
                                </div>
                                <div id="group-notes" data-example="Textarea and action" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Textarea and action",
                                        textarea(attrs: attributes! { aria-label="Notes" placeholder="Write a note…" })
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
                                        input(attrs: attributes! { type="password" aria-label="Password" autocomplete="current-password" placeholder="Password" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_password_toggle()
                                        )
                                    )
                                </div>
                                <div id="group-copy" data-example="Copy button" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Copy button",
                                        input(attrs: attributes! { aria-label="Share link" value="https://example.com/share/7Q2-KD9" })
                                        input_group_addon(
                                            align: InputGroupAlign::InlineEnd,
                                            input_group_copy_button()
                                        )
                                    )
                                </div>
                                <div id="group-combined" data-example="Password with copy and reveal" class="w-full min-w-0" hidden=(true)>
                                    input_group(
                                        label: "Password with copy and reveal",
                                        input(attrs: attributes! { type="password" aria-label="Temporary password" autocomplete="new-password" value="demo-only" })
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
                                        input(attrs: attributes! { aria-label="Username" value="studio" autocomplete="off" })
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
                                        input(attrs: attributes! { type="number" aria-label="Seats" min="1" max="99" value="3" })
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
                                        input(attrs: attributes! { aria-label="Filter projects" placeholder="Filter projects" value="Dashboard" })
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
                                        input(attrs: attributes! { aria-label="Amount" aria-invalid="true" value="12x" })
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
                                        attrs: attributes! { disabled=(true) },
                                        input(attrs: attributes! { aria-label="Amount" value="25" })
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
                                        input(attrs: attributes! { aria-label="رمز" value="١٢٣٤٥" })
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
                                            input(attrs: attributes! { type="search" aria-label="Project name" placeholder="Search projects" })
                                            button(attrs: attributes! { type="submit" }, "Search")
                                        )
                                        <output class="mt-2 block text-sm">"Atlas, Studio, North"</output>
                                    </form>
                                </div>
                                <div id="button_group-input-group" data-example="URL with copy and open" class="min-w-0 max-w-full" hidden=(true)>
                                    button_group(
                                        label: "Documentation link",
                                        input_group(
                                            label: "Address",
                                            input(attrs: attributes! { aria-label="Documentation URL" value="https://topcoat-blocks.dev/docs/start" readonly=(true) })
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
                                        button(variant: ButtonVariant::Outline, attrs: attributes! { disabled=(true) }, "Previous")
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
                                name: "checkbox_group",
                                <div id="checkbox_group-default" data-example="Default" class="min-w-0 max-w-full">
                                    checkbox_group(
                                        label: "Topics", name: "interests",
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="design" checked=(true) })
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="engineering" })
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="research" })
                                            <span>"Research"</span>
                                        </label>
                                    )
                                </div>
                                <div id="checkbox_group-all" data-example="Select all" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Topics", name: "sections",
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { data-select-all="" })
                                            <span>"Select all"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="design" checked=(true) })
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="engineering" })
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="research" })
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
                                                checkbox(attrs: attributes! { value="design" checked=(true) })
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="engineering" })
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="research" })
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
                                                checkbox(attrs: attributes! { value="design" checked=(true) })
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="engineering" })
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="research" })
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
                                                checkbox(attrs: attributes! { value="design" checked=(true) })
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="engineering" })
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="research" })
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                </div>
                                <div id="checkbox_group-disabled" data-example="Disabled option" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Topics", name: "limited",
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { data-select-all="" })
                                            <span>"Select all"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="design" checked=(true) })
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="engineering" })
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="research" disabled=(true) })
                                            <span>"Research"</span>
                                        </label>
                                    )
                                </div>
                                <div id="checkbox_group-disabled-group" data-example="Disabled group" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Topics", name: "locked", disabled: true,
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="design" checked=(true) })
                                            <span>"Design"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="engineering" })
                                            <span>"Engineering"</span>
                                        </label>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            checkbox(attrs: attributes! { value="research" })
                                            <span>"Research"</span>
                                        </label>
                                    )
                                </div>
                                <div id="checkbox_group-cards" data-example="Choice cards" class="min-w-0 max-w-full" hidden=(true)>
                                    checkbox_group(
                                        label: "Storage", name: "services",
                                        field_choice(
                                            checkbox(attrs: attributes! { value="backup" aria-describedby="backup-help" })
                                            <span class="grid min-w-0 gap-1">
                                                <strong>"Cloud backup"</strong>
                                                <span id="backup-help" class="text-xs text-muted-foreground">"Save files nightly"</span>
                                            </span>
                                        )
                                        field_choice(
                                            checkbox(attrs: attributes! { value="local" aria-describedby="local-help" })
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
                                                <th class="p-2">checkbox(attrs: attributes! { data-select-all="" aria-label="Select all files" })</th>
                                                <th class="p-2 text-start">"File"</th>
                                            </tr></thead>
                                            <tbody>
                                                for file in ["Notes.md", "Design.svg", "Budget.csv"] {
                                                    <tr class="border-b border-border has-[:checked]:bg-primary/5">
                                                        <td class="p-2">checkbox(attrs: attributes! { value=(file) aria-label=(file) })</td>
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
                                                checkbox(attrs: attributes! { data-select-all="" })
                                                <span>"تحديد الكل"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="design" })
                                                <span>"التصميم"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="research" })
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
                                        label: "Text alignment",
                                        required: true, size: ToggleSize::Sm, variant: ToggleVariant::Outline, spacing: 0,
                                        toggle(attrs: attributes! { name="alignment" value="left" checked=(true) }, "Left")
                                        toggle(attrs: attributes! { name="alignment" value="center" }, "Center")
                                        toggle(attrs: attributes! { name="alignment" value="right" }, "Right")
                                    )
                                </div>
                                <div id="toggle_group-optional" data-example="Single · optional" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Time range",
                                        toggle(attrs: attributes! { name="optional" value="day" }, "Day")
                                        toggle(attrs: attributes! { name="optional" value="week" }, "Week")
                                        toggle(attrs: attributes! { name="optional" value="month" }, "Month")
                                    )
                                </div>
                                <div id="toggle_group-multiple" data-example="Multiple" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Formatting",
                                        mode: ToggleGroupMode::Multiple,
                                        toggle(attrs: attributes! { name="multiple" value="bold" checked=(true) aria-label="Bold" }, icon(data: iconify_icon!("lucide:bold")))
                                        toggle(attrs: attributes! { name="multiple" value="italic" aria-label="Italic" }, icon(data: iconify_icon!("lucide:italic")))
                                        toggle(attrs: attributes! { name="multiple" value="underline" aria-label="Underline" }, icon(data: iconify_icon!("lucide:underline")))
                                    )
                                </div>
                                <div id="toggle_group-required-many" data-example="Multiple · required" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Channels",
                                        mode: ToggleGroupMode::Multiple, required: true, size: ToggleSize::Sm,
                                        toggle(attrs: attributes! { name="required-many" value="email" checked=(true) }, "Email")
                                        toggle(attrs: attributes! { name="required-many" value="sms" }, "SMS")
                                        toggle(attrs: attributes! { name="required-many" value="push" }, "Push")
                                    )
                                </div>
                                <div id="toggle_group-outline" data-example="Outline" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Calls",
                                        variant: ToggleVariant::Outline,
                                        toggle(attrs: attributes! { name="outline" value="all" checked=(true) }, "All")
                                        toggle(attrs: attributes! { name="outline" value="missed" }, "Missed")
                                    )
                                </div>
                                <div id="toggle_group-sizes" data-example="Sizes" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid justify-items-center gap-3">
                                        toggle_group(
                                            label: "Small",
                                            variant: ToggleVariant::Outline, size: ToggleSize::Sm,
                                            toggle(attrs: attributes! { name="sizes-Sm" value="day" checked=(true) }, "Day")
                                            toggle(attrs: attributes! { name="sizes-Sm" value="week" }, "Week")
                                        )
                                        toggle_group(
                                            label: "Medium",
                                            variant: ToggleVariant::Outline, size: ToggleSize::Md,
                                            toggle(attrs: attributes! { name="sizes-Md" value="day" checked=(true) }, "Day")
                                            toggle(attrs: attributes! { name="sizes-Md" value="week" }, "Week")
                                        )
                                        toggle_group(
                                            label: "Large",
                                            variant: ToggleVariant::Outline, size: ToggleSize::Lg,
                                            toggle(attrs: attributes! { name="sizes-Lg" value="day" checked=(true) }, "Day")
                                            toggle(attrs: attributes! { name="sizes-Lg" value="week" }, "Week")
                                        )
                                    </div>
                                </div>
                                <div id="toggle_group-connected" data-example="Connected" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Layout",
                                        variant: ToggleVariant::Outline, spacing: 0,
                                        toggle(attrs: attributes! { name="connected" value="list" checked=(true) }, "List")
                                        toggle(attrs: attributes! { name="connected" value="grid" }, "Grid")
                                        toggle(attrs: attributes! { name="connected" value="map" }, "Map")
                                    )
                                </div>
                                <div id="toggle_group-spacing" data-example="Spacing" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Shirt size",
                                        variant: ToggleVariant::Outline, spacing: 3, size: ToggleSize::Sm,
                                        toggle(attrs: attributes! { name="spacing" value="xs" }, "XS")
                                        toggle(attrs: attributes! { name="spacing" value="s" checked=(true) }, "S")
                                        toggle(attrs: attributes! { name="spacing" value="m" }, "M")
                                        toggle(attrs: attributes! { name="spacing" value="l" }, "L")
                                    )
                                </div>
                                <div id="toggle_group-vertical" data-example="Vertical" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "View",
                                        variant: ToggleVariant::Outline, orientation: ToggleGroupOrientation::Vertical, spacing: 0,
                                        toggle(attrs: attributes! { name="vertical" value="list" checked=(true) }, "List")
                                        toggle(attrs: attributes! { name="vertical" value="grid" }, "Grid")
                                        toggle(attrs: attributes! { name="vertical" value="board" }, "Board")
                                    )
                                </div>
                                <div id="toggle_group-icons" data-example="Icon with text" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Display",
                                        variant: ToggleVariant::Outline,
                                        toggle(attrs: attributes! { name="icons" value="list" checked=(true) }, icon(data: iconify_icon!("lucide:list")) "List")
                                        toggle(attrs: attributes! { name="icons" value="grid" }, icon(data: iconify_icon!("lucide:grid-2x2")) "Grid")
                                    )
                                </div>
                                <div id="toggle_group-disabled" data-example="Disabled option" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Theme",
                                        required: true, size: ToggleSize::Sm,
                                        toggle(attrs: attributes! { name="disabled" value="light" checked=(true) }, "Light")
                                        toggle(attrs: attributes! { name="disabled" value="dark" disabled=(true) }, "Dark")
                                        toggle(attrs: attributes! { name="disabled" value="auto" }, "Auto")
                                    )
                                </div>
                                <div id="toggle_group-disabled-group" data-example="Disabled group" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "Billing period",
                                        variant: ToggleVariant::Outline, disabled: true,
                                        toggle(attrs: attributes! { name="disabled-group" value="day" checked=(true) }, "Day")
                                        toggle(attrs: attributes! { name="disabled-group" value="week" }, "Week")
                                    )
                                </div>
                                <div id="toggle_group-weight" data-example="Live font weight" class="min-w-0 max-w-full" hidden=(true)>
                                    <div class="grid justify-items-center gap-4">
                                        toggle_group(
                                            label: "Font weight", required: true,
                                            variant: ToggleVariant::Outline, size: ToggleSize::Sm, spacing: 0,
                                            attrs: attributes! { onchange="this.nextElementSibling.style.fontWeight = this.querySelector(':checked').value" },
                                            toggle(attrs: attributes! { name="weight" value="300" }, "Light")
                                            toggle(attrs: attributes! { name="weight" value="400" checked=(true) }, "Normal")
                                            toggle(attrs: attributes! { name="weight" value="500" }, "Medium")
                                            toggle(attrs: attributes! { name="weight" value="700" }, "Bold")
                                        )
                                        <p class="text-xl font-normal">"The quick brown fox"</p>
                                    </div>
                                </div>
                                <div id="toggle_group-rtl" data-example="Right to left" class="min-w-0 max-w-full" hidden=(true)>
                                    toggle_group(
                                        label: "الفترة",
                                        variant: ToggleVariant::Outline, spacing: 0,
                                        attrs: attributes! { dir="rtl" lang="ar" },
                                        toggle(attrs: attributes! { name="rtl" value="يوم" checked=(true) }, "يوم")
                                        toggle(attrs: attributes! { name="rtl" value="أسبوع" }, "أسبوع")
                                        toggle(attrs: attributes! { name="rtl" value="شهر" }, "شهر")
                                    )
                                </div>
                            )
                            sample(
                                name: "input_otp",
                                <div id="otp-digits" data-example="Digits only">
                                    input_otp(
                                        label: "Verification code",
                                        name: "code",
                                        attrs: attributes! { placeholder="000000" }
                                    )
                                </div>
                                <div id="otp-grouped" data-example="With separator" hidden=(true)>
                                    input_otp(
                                        label: "Grouped code",
                                        name: "grouped",
                                        group_size: 3,
                                        attrs: attributes! { placeholder="000000" }
                                    )
                                </div>
                                <div id="otp-pin" data-example="Four-digit PIN" hidden=(true)>
                                    input_otp(
                                        label: "PIN",
                                        name: "pin",
                                        digits: 4,
                                        attrs: attributes! { placeholder="0000" }
                                    )
                                </div>
                                <div id="otp-alphanumeric" data-example="Alphanumeric" hidden=(true)>
                                    input_otp(
                                        label: "Access code",
                                        name: "access",
                                        group_size: 2,
                                        pattern: OtpPattern::Alphanumeric,
                                        attrs: attributes! { placeholder="A7B2C9" }
                                    )
                                </div>
                                <div id="otp-letters" data-example="Letters only" hidden=(true)>
                                    input_otp(
                                        label: "Letter code",
                                        name: "letters",
                                        pattern: OtpPattern::Letters,
                                        attrs: attributes! { placeholder="ABCDEF" }
                                    )
                                </div>
                                <div id="otp-custom" data-example="Custom separator" hidden=(true)>
                                    input_otp(
                                        label: "Custom code",
                                        name: "custom",
                                        group_size: 2,
                                        separator: "·",
                                        attrs: attributes! { placeholder="000000" }
                                    )
                                </div>
                                <div id="otp-disabled" data-example="Disabled" hidden=(true)>
                                    input_otp(
                                        label: "Disabled code",
                                        name: "disabled_code",
                                        attrs: attributes! { disabled=(true) value="123456" }
                                    )
                                </div>
                                <div id="otp-invalid" data-example="Invalid" hidden=(true)>
                                    input_otp(
                                        label: "Invalid code",
                                        name: "invalid_code",
                                        attrs: attributes! { aria-invalid="true" aria-describedby="otp-error" value="123456" }
                                    )
                                    <p id="otp-error" class="mt-2 text-sm text-destructive">"This code has expired. Request a new one."</p>
                                </div>
                            )
                            sample(
                                name: "collapsible",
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
                            )
                            sample(
                                name: "context_menu",
                                context_menu(
                                    label: "Right-click or tap",
                                    actions: &["Open", "Duplicate", "Archive"]
                                )
                            )
                            sample(
                                name: "menubar",
                                menubar(
                                    label: "Document",
                                    menus: &[
                                        ("File", &["New", "Open", "Save"]),
                                        ("Edit", &["Cut", "Copy", "Paste"]),
                                        ("View", &["Zoom in", "Zoom out", "Actual size"]),
                                        ("Help", &["Keyboard shortcuts", "About"]),
                                    ]
                                )
                            )
                            sample(
                                name: "empty",
                                empty(
                                    title: "No drafts",
                                    description: "New drafts will appear here."
                                )
                            )
                            sample(
                                name: "item",
                                item(
                                    title: "Design brief",
                                    description: "Updated yesterday",
                                    <span>"PDF"</span>
                                )
                            )
                            sample(
                                name: "scroll_area",
                                scroll_area(
                                    label: "Recent versions",
                                    for i in (1..=12).rev() {
                                        <p>
                                            "Version "
                                            (i)
                                        </p>
                                    }
                                )
                            )
                            sample(
                                name: "carousel",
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
                                            attrs: attributes! { aria-label="Miles hiked" }
                                        )
                                    </section>
                                    <blockquote>
                                        "In autumn, follow the yellow maples down to the lake."
                                    </blockquote>
                                )
                            )
                            sample(
                                name: "aspect_ratio",
                                aspect_ratio(<span>"16 / 9"</span>)
                            )
                            sample(
                                name: "direction",
                                direction(
                                    rtl: true,
                                    <p lang="ar">"مرحباً بكم في توب كوت"</p>
                                )
                            )
                            sample(
                                name: "typography",
                                typography(
                                    <h3>"Release notes"</h3>
                                    <p>
                                        "Use "
                                        <code>"add"</code>
                                        " to install a component."
                                    </p>
                                )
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
                                )
                                sample(
                                    core: true,
                                    name: "alert",
                                    <div class="flex w-full flex-col items-center gap-3">
                                        button(
                                            variant: ButtonVariant::Outline,
                                            attrs: attributes! {
                                                type="button" aria-expanded="true" aria-controls="save-alert"
                                            },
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
                                )
                                sample(
                                    core: true,
                                    name: "alert_dialog",
                                    <button type="button" data-open="">
                                        "Open alert dialog"
                                    </button>
                                    alert_dialog(
                                        open: false,
                                        close_on_backdrop: true,
                                        attrs: attributes! { aria-label="Preview" },
                                        dialog_content(
                                            <p>"Preview"</p>
                                            <form method="dialog"><button>"Close"</button></form>
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "avatar",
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
                                                    attrs: attributes! {
                                                        class=(extra_class)
                                                        role="img" aria-label="Joseph Ruskiewicz"
                                                    },
                                                    avatar_image(
                                                        attrs: attributes! {
                                                            data-avatar-image=""
                                                            src="https://avatars.githubusercontent.com/u/5123574?s=160"
                                                        }
                                                    )
                                                    avatar_fallback("JR")
                                                )
                                                avatar(
                                                    size: size,
                                                    attrs: attributes! {
                                                        class=(extra_class)
                                                        role="img" aria-label="Joseph Ruskiewicz"
                                                    },
                                                    avatar_fallback("JR")
                                                )
                                                <span class="text-xs text-muted-foreground">(label)</span>
                                            </div>
                                        }
                                    </div>
                                )
                                sample(core: true, name: "badge", badge("Published"))
                                sample(
                                    core: true,
                                    name: "breadcrumb",
                                    <div data-demo-breadcrumb="" class="grid w-full text-sm">
                                        <div id="breadcrumb-foundations"
                                            class="col-start-1 row-start-1 [&[inert]]:invisible [&[inert]]:opacity-0 motion-safe:transition-opacity motion-safe:duration-200 motion-safe:[&[inert]]:[transition:opacity_200ms_ease,visibility_0s_200ms]">
                                            breadcrumb(
                                                breadcrumb_list(
                                                    breadcrumb_item(
                                                        breadcrumb_link(attrs: attributes! { href="#breadcrumb-home" }, "Home")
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
                                        <div id="breadcrumb-home" inert=""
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
                                    <div id="button-loading" data-example="Loading" class="min-w-0 max-w-full" hidden=(true)>
                                        button(
                                            attrs: attributes! { data-save="" class="min-w-28" },
                                            <span hidden=(true) data-icon="inline-start">spinner(label: "Saving")</span>
                                            <span>"Save draft"</span>
                                        )
                                    </div>
                                    <div id="button-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        button(attrs: attributes! { disabled=(true) }, "Unavailable")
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
                                    card(
                                        card_header(
                                            card_title("Team plan")
                                            card_description("5 seats available")
                                        )
                                    )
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
                                            checkbox(attrs: attributes! { checked=(true) })
                                            <span>"Save my preferences"</span>
                                        </label>
                                    </div>
                                    <div id="checkbox-description" data-example="With description" class="min-w-0 max-w-full" hidden=(true)>
                                        field(
                                            orientation: FieldOrientation::Horizontal,
                                            checkbox(attrs: attributes! { id="checkbox-notice" aria-describedby="checkbox-help" })
                                            field_content(
                                                field_label(attrs: attributes! { for="checkbox-notice" }, "Weekly digest")
                                                field_description(attrs: attributes! { id="checkbox-help" }, "Get a summary every Friday.")
                                            )
                                        )
                                    </div>
                                    <div id="checkbox-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { disabled=(true) })
                                                <span>"Email"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { checked=(true) disabled=(true) })
                                                <span>"Security alerts"</span>
                                            </label>
                                        </div>
                                    </div>
                                    <div id="checkbox-required" data-example="Required" class="min-w-0 max-w-full" hidden=(true)>
                                        <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').value = 'Confirmed'">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { required=(true) name="consent" })
                                                <span>"I accept the terms"</span>
                                            </label>
                                            <button type="submit" class="rounded-md border border-border px-3 py-1 text-sm">"Confirm"</button>
                                            <output class="text-sm"></output>
                                        </form>
                                    </div>
                                    <div id="checkbox-invalid" data-example="Invalid" class="min-w-0 max-w-full" hidden=(true)>
                                        field(
                                            attrs: attributes! { data-invalid="true" },
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { aria-invalid="true" required=(true) aria-describedby="checkbox-error" })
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
                                                checkbox(attrs: attributes! { value="design" checked=(true) })
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="engineering" })
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="research" })
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                    <div id="checkbox-all" data-example="Select all" class="min-w-0 max-w-full" hidden=(true)>
                                        checkbox_group(
                                            label: "Topics", name: "bulk",
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { data-select-all="" })
                                                <span>"Select all"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="design" checked=(true) })
                                                <span>"Design"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="engineering" })
                                                <span>"Engineering"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                checkbox(attrs: attributes! { value="research" })
                                                <span>"Research"</span>
                                            </label>
                                        )
                                    </div>
                                    <div id="checkbox-table" data-example="Table row selection" class="min-w-0 max-w-full" hidden=(true)>
                                        checkbox_group(
                                            label: "Files", name: "files",
                                            <table class="w-full text-sm">
                                                <thead><tr class="border-b border-border">
                                                    <th class="p-2">checkbox(attrs: attributes! { data-select-all="" aria-label="Select all files" })</th>
                                                    <th class="p-2 text-start">"File"</th>
                                                </tr></thead>
                                                <tbody>
                                                    for file in ["Notes.md", "Design.svg", "Budget.csv"] {
                                                        <tr class="border-b border-border has-[:checked]:bg-primary/5">
                                                            <td class="p-2">checkbox(attrs: attributes! { value=(file) aria-label=(file) })</td>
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
                                                checkbox(attrs: attributes! { checked=(true) aria-describedby="events-help" })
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
                                    <button type="button" data-open="">"Open dialog"</button>
                                    dialog(
                                        open: false,
                                        close_on_backdrop: true,
                                        attrs: attributes! { aria-label="Preview" },
                                        dialog_content(
                                            <p>"Preview"</p>
                                            <form method="dialog"><button>"Close"</button></form>
                                        )
                                    )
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
                                                field_label(attrs: attributes! { for="email" }, "Email")
                                                input(
                                                    attrs: attributes! { id="email" type="email" placeholder="you@example.com" }
                                                )
                                            )
                                        </div>
                                        <div id="example-field-horizontal" data-example="Horizontal">
                                            field_group(
                                                field(
                                                    orientation: FieldOrientation::Horizontal,
                                                    attrs: attributes! { class="@md/field-group:gap-4" },
                                                    field_label(
                                                        attrs: attributes! { for="field-name" class="@md/field-group:min-w-1/3" },
                                                        "Name"
                                                    )
                                                    input(
                                                        attrs: attributes! { id="field-name" placeholder="Alex Morgan" }
                                                    )
                                                )
                                            )
                                        </div>
                                        <div id="example-field-responsive" data-example="Responsive">
                                            field_group(
                                                field(
                                                    orientation: FieldOrientation::Responsive,
                                                    field_label(
                                                        attrs: attributes! { for="field-company" class="@md/field-group:self-center" },
                                                        "Company"
                                                    )
                                                    input(
                                                        attrs: attributes! { id="field-company" autocomplete="organization" placeholder="Acme Studio" }
                                                    )
                                                )
                                            )
                                        </div>
                                        <div id="example-field-phone" data-example="Input with description">
                                            field(
                                                field_label(attrs: attributes! { for="field-phone" }, "Phone")
                                                input(
                                                    attrs: attributes! {
                                                        id="field-phone" type="tel" autocomplete="tel"
                                                        placeholder="+1 415 555 0123" aria-describedby="phone-help"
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
                                                field_label(attrs: attributes! { for="field-password" }, "Password")
                                                input_group(
                                                    label: "Password and visibility",
                                                    input(attrs: attributes! { id="field-password" type="password" autocomplete="current-password" placeholder="Enter your password" })
                                                    input_group_addon(
                                                        align: InputGroupAlign::InlineEnd,
                                                        input_group_password_toggle(attrs: attributes! { aria-controls="field-password" })
                                                    )
                                                )
                                            )
                                        </div>
                                        <div id="example-field-validation" data-example="Live validation">
                                            field(
                                                field_label(attrs: attributes! { for="field-website" }, "Website")
                                                input(
                                                    attrs: attributes! {
                                                        id="field-website" type="url" value="example.com"
                                                        aria-invalid="true" aria-describedby="website-error"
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
                                                field_label(attrs: attributes! { for="field-bio" }, "Bio")
                                                textarea(attrs: attributes! {
                                                    id="field-bio" placeholder="Tell us about yourself" maxlength="160" aria-describedby="bio-help"
                                                })
                                                field_description(attrs: attributes! { id="bio-help" }, "Use up to 160 characters.")
                                            )
                                        </div>
                                        <div id="example-field-select" data-example="Select" hidden=(true)>
                                            field(
                                                field_label(attrs: attributes! { for="field-team" }, "Team")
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
                                                    field_label(attrs: attributes! { for="field-digest" }, "Weekly digest")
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
                                                            radio_group_item(attrs: attributes! {
                                                                id=(id) name="delivery" value=(id) checked=(id == "standard")
                                                            })
                                                            field_label(attrs: attributes! { for=(id) }, (title))
                                                        )
                                                    }
                                                )
                                            )
                                        </div>
                                        <div id="example-field-switch" data-example="Switch" hidden=(true)>
                                            field(
                                                orientation: FieldOrientation::Horizontal,
                                                field_content(
                                                    field_label(attrs: attributes! { for="field-sync" }, "Offline access")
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
                                                field_label(attrs: attributes! { for="field-domain" }, "Workspace address")
                                                input_group(
                                                    label: "Workspace URL",
                                                    input(attrs: attributes! { id="field-domain" placeholder="studio" aria-describedby="domain-help" })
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
                                                        field_label(attrs: attributes! { for="shipping-name" }, "Recipient")
                                                        input(attrs: attributes! { id="shipping-name" autocomplete="shipping name" })
                                                    )
                                                    field_separator("Address")
                                                    field(
                                                        field_label(attrs: attributes! { for="shipping-street" }, "Street address")
                                                        input(attrs: attributes! { id="shipping-street" autocomplete="shipping address-line1" })
                                                    )
                                                    field(
                                                        field_label(attrs: attributes! { for="shipping-city" }, "City")
                                                        input(attrs: attributes! { id="shipping-city" autocomplete="shipping address-level2" })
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
                                                attrs: attributes! {
                                                    aria-label="Full name" autocomplete="name" placeholder="Full name"
                                                }
                                            )
                                        </div>
                                        <div id="example-input-email" data-example="Email" class="min-w-0">
                                            input(
                                                attrs: attributes! {
                                                    type="email" aria-label="Email address" autocomplete="email"
                                                    placeholder="Email address"
                                                }
                                            )
                                        </div>
                                        <div id="example-input-tel" data-example="Phone number" class="min-w-0">
                                            input(
                                                attrs: attributes! {
                                                    type="tel" aria-label="Phone number" autocomplete="tel"
                                                    placeholder="Phone number"
                                                }
                                            )
                                        </div>
                                        <div id="example-input-password" data-example="Password" class="min-w-0">
                                            input(
                                                attrs: attributes! { type="password" aria-label="New password" autocomplete="new-password" placeholder="New password" }
                                            )
                                        </div>
                                        <div id="example-input-search" data-example="Search" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { type="search" aria-label="Search projects" placeholder="Search projects" }
                                            )
                                        </div>
                                        <div id="example-input-url" data-example="URL" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { type="url" aria-label="Website" autocomplete="url" placeholder="https://example.com" }
                                            )
                                        </div>
                                        <div id="example-input-number" data-example="Number" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { type="number" aria-label="Quantity" min="1" max="99" value="3" }
                                            )
                                        </div>
                                        <div id="example-input-date" data-example="Date" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { type="date" aria-label="Start date" }
                                            )
                                        </div>
                                        <div id="example-input-file" data-example="File" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { type="file" aria-label="Choose a file" }
                                            )
                                        </div>
                                        <div id="example-input-required" data-example="Required" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { aria-label="Project name" placeholder="Project name (required)" required=(true) }
                                            )
                                        </div>
                                        <div id="example-input-readonly" data-example="Read-only" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { aria-label="Order number" value="Order #1024" readonly=(true) }
                                            )
                                        </div>
                                        <div id="example-input-disabled" data-example="Disabled" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! { aria-label="Account status" value="Account inactive" disabled=(true) }
                                            )
                                        </div>
                                        <div id="example-input-invalid" data-example="Invalid email" class="min-w-0" hidden=(true)>
                                            input(
                                                attrs: attributes! {
                                                    type="email" aria-label="Contact email" value="alex.example.com" required=(true)
                                                    aria-invalid="true" aria-describedby="input-email-error"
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
                                                    attrs: attributes! { aria-label="اسم المشروع" value="مشروع جديد" }
                                                )
                                            </div>
                                        </div>
                                    </div>
                                )
                                sample(core: true, name: "kbd", kbd(kbd_group("Ctrl + K")))
                                sample(
                                    core: true,
                                    name: "label",
                                    label(attrs: attributes! { for="updates" }, "Updates")
                                    checkbox(attrs: attributes! { id="updates" })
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
                                                                attrs: attributes! { href=(href) target="_top" },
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
                                                    attrs: attributes! { href="/templates" target="_top" },
                                                    "Templates"
                                                )
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "pagination",
                                    pagination(
                                        pagination_content(
                                            pagination_item(
                                                pagination_link(
                                                    active: true,
                                                    attrs: attributes! { href="#extensions" },
                                                    "1"
                                                )
                                            )
                                            pagination_item(
                                                pagination_link(
                                                    attrs: attributes! { href="#built-ins" },
                                                    "2"
                                                )
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "popover",
                                    popover(
                                        popover_trigger(target: "help", "Show details")
                                        popover_content(id: "help", "Saved to your workspace.")
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "progress",
                                    progress(
                                        value: 62.0,
                                        attrs: attributes! { aria-label="Uploading" }
                                    )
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
                                            radio_group_item(value: "annual", attrs: attributes! { disabled=(true) }, "Annual")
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
                                                required: true, attrs: attributes! { aria-invalid="true" aria-describedby="plan-error" },
                                                radio_group_item(value: "monthly", attrs: attributes! { aria-invalid="true" }, "Monthly")
                                                radio_group_item(value: "annual", attrs: attributes! { aria-invalid="true" }, "Annual")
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
                                    select(
                                        attrs: attributes! { aria-label="Plan" },
                                        <option>"Starter"</option>
                                        <option>"Team"</option>
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "separator",
                                    <div class="w-full">
                                        "Projects"
                                        separator()
                                        "Archive"
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "sheet",
                                    <button type="button" data-open="">"Open sheet"</button>
                                    sheet(
                                        open: false,
                                        close_on_backdrop: true,
                                        attrs: attributes! { aria-label="Preview" },
                                        sheet_content(
                                            <p>"Preview"</p>
                                            <form method="dialog"><button>"Close"</button></form>
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "sidebar",
                                    sidebar_provider(
                                        sidebar(
                                            collapsible: SidebarCollapsible::None,
                                            sidebar_content(
                                                <a href="/docs">"Documentation"</a>
                                                <a href="/templates">"Templates"</a>
                                            )
                                        )
                                    )
                                )
                                sample(
                                    core: true,
                                    name: "skeleton",
                                    skeleton(attrs: attributes! { class="h-8 w-40" })
                                )
                                sample(
                                    core: true,
                                    name: "spinner",
                                    <div class="grid grid-cols-4 gap-4">
                                        for size in [16, 24, 32, 48] {
                                            <div class="grid grid-rows-[3rem_auto] place-items-center gap-2">
                                                spinner(size: topcoat::view::Length::px(size as f32))
                                                <span class="text-xs text-muted-foreground">(size)"px"</span>
                                            </div>
                                        }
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
                                            switch(attrs: attributes! { checked=(true) })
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
                                                field_label(attrs: attributes! { for="switch-notice" }, "Offline mode")
                                                field_description(attrs: attributes! { id="switch-help" }, "Save a copy on this device.")
                                            )
                                        )
                                    </div>
                                    <div id="switch-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="grid gap-3">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(attrs: attributes! { disabled=(true) })
                                                <span>"Location"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(attrs: attributes! { disabled=(true) checked=(true) })
                                                <span>"Security alerts"</span>
                                            </label>
                                        </div>
                                    </div>
                                    <div id="switch-invalid" data-example="Invalid" class="min-w-0 max-w-full" hidden=(true)>
                                        field(
                                            attrs: attributes! { data-invalid="true" },
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(attrs: attributes! { aria-invalid="true" required=(true) aria-describedby="switch-error" })
                                                <span>"Enable backup"</span>
                                            </label>
                                            field_error(attrs: attributes! { id="switch-error" }, "Enable backup to continue.")
                                        )
                                    </div>
                                    <div id="switch-required" data-example="Required" class="min-w-0 max-w-full" hidden=(true)>
                                        <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').value = 'Confirmed'">
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(attrs: attributes! { required=(true) name="consent" })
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
                                                switch(attrs: attributes! { name="email" })
                                                <span>"Email"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(attrs: attributes! { name="sms" })
                                                <span>"SMS"</span>
                                            </label>
                                            <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                                switch(attrs: attributes! { name="push" })
                                                <span>"Push"</span>
                                            </label>
                                        </div>
                                    </div>
                                    <div id="switch-colors" data-example="Custom colors" class="min-w-0 max-w-full" hidden=(true)>
                                        <label class="inline-flex items-center gap-2 text-sm cursor-pointer has-[:disabled]:text-muted-foreground">
                                            switch(attrs: attributes! { checked=(true) class="[--primary:#047857]" })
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
                                    <div class="w-full overflow-hidden rounded-lg border border-border">
                                        table(
                                            attrs: attributes! {
                                                aria-label="Recent orders"
                                                class="tabular-nums [&_td]:px-3! [&_td]:py-2! [&_th]:px-3! [&_th]:py-2!"
                                            },
                                            table_header(
                                                table_row(
                                                    table_head("Order")
                                                    table_head("Status")
                                                    table_head(attrs: attributes! { class="text-right!" }, "Total")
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
                                                    table_cell(attrs: attributes! { colspan="2" }, "3 orders")
                                                    table_cell(attrs: attributes! { class="text-right" }, "$248.00")
                                                )
                                            )
                                        )
                                    </div>
                                )
                                sample(
                                    core: true,
                                    name: "tabs",
                                    tabs(
                                        attrs: attributes! { class="w-full max-w-xs" data-demo-tabs="" },
                                        tabs_list(
                                            attrs: attributes! { role="tablist" aria-label="Component libraries" },
                                            tabs_trigger(
                                                active: true,
                                                attrs: attributes! {
                                                    role="tab" id="blocks-tab" href="#blocks-panel"
                                                    aria-controls="blocks-panel" aria-selected="true"
                                                },
                                                "Blocks"
                                            )
                                            tabs_trigger(
                                                attrs: attributes! {
                                                    role="tab" id="ui-tab" href="#ui-panel"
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
                                            attrs: attributes! {
                                                role="tabpanel" id="ui-panel" aria-labelledby="ui-tab" tabindex="0" hidden=""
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
                                    textarea(
                                        attrs: attributes! { aria-label="Notes" placeholder="Write a note" }
                                    )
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
                                        toggle(attrs: attributes! { name="pinned" checked=(true) }, "Pin")
                                    </div>
                                    <div id="toggle-disabled" data-example="Disabled" class="min-w-0 max-w-full" hidden=(true)>
                                        <div class="flex gap-2">
                                            toggle(attrs: attributes! { disabled=(true) }, "Off")
                                            toggle(attrs: attributes! { checked=(true) disabled=(true) }, "On")
                                        </div>
                                    </div>
                                    <div id="toggle-colors" data-example="Custom colors" class="min-w-0 max-w-full" hidden=(true)>
                                        toggle(
                                            attrs: attributes! { class="[--primary:#047857] [--primary-foreground:white]" checked=(true) },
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
                                                                attrs: attributes! {
                                                                    type="button" aria-describedby=(&id)
                                                                },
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
