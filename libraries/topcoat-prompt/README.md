# topcoat-prompt

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

**37 AI chat components for [Topcoat](https://github.com/tokio-rs/topcoat), written in Rust.**
Stream Markdown, show tool calls, and let people switch between answers.
The Topcoat Blocks CLI copies the components you choose into your app as editable Rust source.
Your app manages the conversation and calls the model.

[Website](https://topcoat-blocks.dev/prompt) ·
**[Watch the 40-second demo](https://topcoat-blocks.dev/prompt/showcase)** ·
[Try the chat without an API key](https://topcoat-blocks.dev/prompt/full/chat-app) ·
[Installation guide](https://topcoat-blocks.dev/prompt/docs/installation) ·
[Browse examples](https://topcoat-blocks.dev/prompt/blocks)

[![A chat streams a Rust cache lookup, then plots API response times with and without caching.](https://raw.githubusercontent.com/joseph-ruskiewicz/topcoat-blocks/main/libraries/topcoat-prompt/media/showcase.gif)](https://topcoat-blocks.dev/prompt/showcase)

The demo uses simulated data. The chart comes from [the charts library](https://topcoat-blocks.dev/graph).
[See how the chart fits into a reply](https://topcoat-blocks.dev/prompt/blocks#block_chart_answer).

[![Topcoat Prompt demo](../../docs/screenshots/prompt.jpg)](https://topcoat-blocks.dev/prompt)

## Install

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) and run the component command in a themed Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add conversation message prompt_input
```

## Components

Each link opens a live example with Rust source, installation steps, and the component API.

| Use case | Components |
| --- | --- |
| Conversation | [`conversation`](https://topcoat-blocks.dev/prompt/docs/conversation), [`message`](https://topcoat-blocks.dev/prompt/docs/message), [`message_edit`](https://topcoat-blocks.dev/prompt/docs/message_edit), [`branch_picker`](https://topcoat-blocks.dev/prompt/docs/branch_picker), [`feedback_bar`](https://topcoat-blocks.dev/prompt/docs/feedback_bar), [`system_message`](https://topcoat-blocks.dev/prompt/docs/system_message) |
| Composer | [`prompt_input`](https://topcoat-blocks.dev/prompt/docs/prompt_input), [`suggestion`](https://topcoat-blocks.dev/prompt/docs/suggestion), [`model_selector`](https://topcoat-blocks.dev/prompt/docs/model_selector), [`file_upload`](https://topcoat-blocks.dev/prompt/docs/file_upload), [`attachment`](https://topcoat-blocks.dev/prompt/docs/attachment) |
| Answer content | [`markdown`](https://topcoat-blocks.dev/prompt/docs/markdown), [`code_block`](https://topcoat-blocks.dev/prompt/docs/code_block), [`copy_button`](https://topcoat-blocks.dev/prompt/docs/copy_button), [`image`](https://topcoat-blocks.dev/prompt/docs/image), [`artifact`](https://topcoat-blocks.dev/prompt/docs/artifact), [`diff`](https://topcoat-blocks.dev/prompt/docs/diff), [`sources`](https://topcoat-blocks.dev/prompt/docs/sources) |
| Reasoning and tools | [`reasoning`](https://topcoat-blocks.dev/prompt/docs/reasoning), [`chain_of_thought`](https://topcoat-blocks.dev/prompt/docs/chain_of_thought), [`steps`](https://topcoat-blocks.dev/prompt/docs/steps), [`tool_call`](https://topcoat-blocks.dev/prompt/docs/tool_call), [`tool_approval`](https://topcoat-blocks.dev/prompt/docs/tool_approval) |
| Streaming status | [`loader`](https://topcoat-blocks.dev/prompt/docs/loader), [`text_shimmer`](https://topcoat-blocks.dev/prompt/docs/text_shimmer), [`thinking_bar`](https://topcoat-blocks.dev/prompt/docs/thinking_bar) |
| Token counts | [`token_usage`](https://topcoat-blocks.dev/prompt/docs/token_usage), [`context_meter`](https://topcoat-blocks.dev/prompt/docs/context_meter) |
| Agent work | `checkpoint`, `plan`, `queue`, `task`, `subagent`, `trace`, `questionnaire` |
| Diagnostics | `stack_trace`, `test_results` |

## Finding an AI Element

These are the closest Topcoat equivalents to [shadcn/ui AI Elements](https://ui.shadcn.com/docs/ai-elements). Your app supplies the data, handles restore requests and runs tools.

| AI Element | Topcoat component or helper |
| --- | --- |
| Chat, Message | `conversation` and `message` |
| Prompt Input, Suggestion | `prompt_input`, `suggestion` |
| Model Selector | `model_selector` with optional `effort_selector` |
| Sources, Inline Citation | `sources` includes `inline_citation` |
| Context | `context_meter` |
| Chain of Thought, Reasoning | `chain_of_thought`, `reasoning` |
| Tool, Confirmation | `tool_call`, `tool_approval` |
| Checkpoint, Plan, Queue | `checkpoint`, `plan`, `queue` |
| Task, Subagent | `task`, `subagent` |
| Stack Trace, Test Results | `stack_trace`, `test_results` |
| File Tree, Terminal | Install `file_tree` and `terminal_console` from the wider Topcoat Blocks catalog |

## AI workflows

Phase 4 covers seven components. Install the full set for an interactive diagram.

```sh
topcoat-blocks add workflow_canvas workflow_node workflow_edge workflow_connection workflow_controls workflow_panel workflow_toolbar
```

Place nodes and edges inside a canvas. Match each edge’s `from` and `to` to unique
`node_id` values. Add a connection for new links, controls for zoom and a panel
for run details. A toolbar can sit above the canvas. Handle `workflowaction` in
your app to start or stop work. Listen for `workflowmove` and `workflowconnect`
to save positions and links. Call `preventDefault()` on `workflowconnect` to
reject a proposed link before it appears.

## Render a conversation

This example uses the three quick-start components plus `markdown`. If you installed
only the quick-start components, add Markdown first.

```sh
topcoat-blocks add markdown
```

Your app supplies `messages`, a `draft` signal, the current prompt `status`, and a
`send` procedure that returns whether it accepted the message. Set `disable_images: true`
to show image descriptions without fetching remote images.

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

## Try the demos

The [sample chat](https://topcoat-blocks.dev/prompt/full/chat-app) uses a local fake model.
A Tokio task streams reasoning, tool calls, Markdown, and sources. Try stopping a reply,
regenerating it, or reloading while it streams.

The [live model demo](https://topcoat-blocks.dev/prompt/full/live) uses your Anthropic or
OpenAI API key. The server holds the key in memory for your session and sends it only
to the provider you choose. **Your provider bills your account for the requests.**

The live demo allows five replies per turn and 256 KiB of conversation content per
session. You can switch between versions of the most recent reply until you send
another message.

## Development

The [docs site](https://topcoat-blocks.dev/prompt/docs/introduction) installs all 37 components.
Run it locally with the fake API to test both providers without paid requests.

```sh
cd site
DEMO_FAKE_API=1 topcoat dev
```

The site renders each example from `site/src/examples/` and displays the same file as
source. It builds the API tables from the component signatures and doc comments.
`site/src/catalog.rs` drives navigation and [llms.txt](https://topcoat-blocks.dev/prompt/llms.txt).

Edit the source in `components/`. List new components in
`registry.toml`. Run the demo tests after editing.

```sh
cargo test --locked -p prompt-demo
```

Tests check that the demo imports each registered source and that examples cover the public
API. Run `cargo test -p prompt-demo concurrent_fake_streams` to exercise 32 simultaneous streams
or `cargo bench -p prompt-demo --bench render` to benchmark Markdown and highlighting.

Build the optional Docker image from `libraries/` with `docker build -f topcoat-prompt/Dockerfile .` so Docker can read the shared workspace and lockfile.

## License

[MIT](https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-prompt/LICENSE).
This community project is independent of Topcoat and tokio-rs.

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/prompt.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
