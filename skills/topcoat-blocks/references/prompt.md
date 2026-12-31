---
description: Build or debug AI conversations, streamed Markdown, tool calls and answer branches in Rust apps using topcoat-prompt and Topcoat.
---

# topcoat-prompt

Use conversation and message for history, prompt_input for drafts, tool_call for tool state and branch_picker for alternatives. Install optional parts by component name. Keep model calls and stream state in the app. Update the active answer as chunks arrive.

Use `checkpoint` to restore saved turns and `questionnaire` to collect answers. Pair `model_selector` with `effort_selector` when the provider supports reasoning budgets. For visible progress, use `plan` for ordered steps, `queue` for outstanding work, `task` for a log and `subagent` for delegated results. These install `trace` and its `TraceStatus` enum. Render sanitized failures with `stack_trace` and per-suite outcomes with `test_results`.

Use `agent_terminal` for command logs, `file_changes` for patches, `schema_display` for fields and `snippet` for copyable commands. Pair `package_info` with `environment_variables` for setup review. Keep secrets on the server. Use `web_preview` for a script-disabled preview or `sandbox` for static HTML with source and build logs. Run code separately.

## Add the component

```sh
topcoat-blocks add conversation message prompt_input
topcoat-blocks add markdown
```

Enable icon-iconify and stage Lucide icons in build.rs. Import the installed component functions and Topcoat view and attributes macros. Supply messages with role and text, a draft signal, prompt status and an async send procedure returning acceptance.

## Page example

```rust
view! {
    conversation(
        conversation_content(
            for entry in messages {
                message(
                    role: entry.role,
                    message_content(markdown(source: &entry.text, disable_images: true))
                )
            }
        )
    )
    prompt_input(
        attrs: attributes! {
            @submit=$(async |e: Event| {
                e.prevent_default();
                let accepted = send(draft.get()).await;
                if accepted {
                    draft.set("".to_owned());
                }
            })
        },
        prompt_input_textarea(
            attrs: attributes! {
                :value=$(draft.get())
                @input=$(|e: Event| draft.set(e.target.value))
            }
        )
        prompt_input_toolbar(
            prompt_input_tools()
            prompt_input_submit(status: status, disabled: $(draft.get().trim().is_empty()))
        )
    )
}
```

## Check the integration

Reject a send and confirm the draft remains. Stop a stream, switch branches and verify late chunks stay with the original answer.

[Documentation and demo](https://topcoat-blocks.dev/prompt) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-prompt)
