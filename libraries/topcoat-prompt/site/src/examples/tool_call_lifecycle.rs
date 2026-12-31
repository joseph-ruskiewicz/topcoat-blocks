use crate::components::{
    tool_approval::tool_approval,
    tool_call::{ToolStatus, tool_call, tool_call_output},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Unescaped, View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full gap-3">
            tool_approval(
                description: "Search the local project for TODOs?",
                reject_label: "Deny"
            )
            #[key(state)]
            for (state, status, output) in [
                ("running", ToolStatus::Running, "Searching…"),
                ("done", ToolStatus::Completed, "Found 2 TODOs in src/main.rs"),
                ("denied", ToolStatus::Denied, "Search skipped"),
            ] {
                <div data-state=(state) hidden=(true)>
                    tool_call(
                        name: "search_project",
                        status: status,
                        open: true,
                        tool_call_output((output))
                    )
                </div>
            }
            <button
                type="button"
                data-reset=""
                hidden=(true)
                class="justify-self-start rounded-lg border px-3 py-2"
            >
                "Reset"
            </button>
            <script>
                (Unescaped::new_unchecked(
                    r#"
        (() => {
            const root = document.currentScript.parentElement;
            const prompt = root.querySelector('[data-slot=tool-approval]');
            const reset = root.querySelector('[data-reset]');
            function show(state) {
                prompt.hidden = !!state;
                reset.hidden = !state || state === "running";
                for (const row of root.children) {
                    if (row.dataset.state) row.hidden = row.dataset.state !== state;
                }
            }
            // Simulate the response. Authorize any real action on your server.
            prompt.querySelector('[value=Approved]').onclick = () => {
                show("running");
                setTimeout(() => show("done"), 1000);
            };
            prompt.querySelector('[value=Rejected]').onclick = () => show("denied");
            reset.onclick = () => show("");
        })();
    "#,
                ))
            </script>
        </div>
    })
}
