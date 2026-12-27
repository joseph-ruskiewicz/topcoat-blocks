use crate::components::prompt_input::{
    prompt_input, prompt_input_button, prompt_input_submit, prompt_input_textarea,
    prompt_input_toolbar, prompt_input_tools,
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            prompt_input(
                prompt_input_textarea(readonly: true, "Summarize yesterday’s changes.")
                prompt_input_toolbar(
                    prompt_input_tools(
                        prompt_input_button(label: "Attachments unavailable", disabled: true, "Add")
                    )
                    prompt_input_submit(disabled: true)
                )
            )
            prompt_input(prompt_input_textarea(disabled: true, placeholder: "Waiting for a connection…"))
        </div>
    })
}
