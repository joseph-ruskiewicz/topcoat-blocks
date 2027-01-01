---
description: Build application screens from reusable controls in Rust applications using topcoat-patterns and Topcoat.
---

# topcoat-patterns

Choose the block that fits your screen. Each command installs the controls it uses. Serve `crate::components::topcoat_patterns::CSS` once alongside your theme.

## Add the component

```sh
topcoat-blocks add task_planner
```

## Page example

```rust
use crate::components::task_planner::task_planner;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            task_planner(
                title: "Launch checklist",
                tasks: &[
                    ("Review copy", true),
                    ("Test on mobile", false),
                    ("Publish", false),
                ]
            )
        },
    )
}
```

## Available blocks

- `login_form` Choose password or email-link access. Handle loginrequest on the form to connect your own sign-in service. The preview never sends email.
- `registration_form` Set invite for invitation-only accounts. Handle registerrequest on the form and read its fields with FormData. The preview validates locally.
- `analytics_dashboard` Pass a label and three consecutive readings for each metric. Choose a comparison period, then select a metric to inspect its history.
- `chat_workspace` Supply the opening message and suggestions. Pass sample_reply for a local demonstration, or listen for chatrequest and dispatch chatreply with a text field when your model responds.
- `ai_workflow_builder` Give each step a stable ID and a label. Use those IDs as endpoints in links. Drag steps, connect ports or pass locked for review.
- `order_checkout` Supply prices in US cents. Omit delivery options for a digital item. Handle orderrequest to open your own confirmation flow and recalculate the total on your server.
- `account_settings` Set the initial name and email. Pass schedules to offer notification preferences. Handle settingsrequest to persist the form in your app.
- `app_navigation` Supply a workspace name and a label and summary for each page. Start collapsed for a narrow layout or use horizontal for a top bar.
- `task_planner` Pass task titles with an initial completion flag. Use pending_only for a focused view. Listen for taskschange to store the full list after edits.
