use crate::components::questionnaire::questionnaire;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            <form class="grid gap-3" onsubmit="event.preventDefault(); this.querySelector('output').textContent = new FormData(this).getAll('format').join(', ') || 'Choose an option'">
                questionnaire(
                    question: "Which formats should I prepare?", name: "format",
                    options: &[("PDF", "PDF document"), ("HTML", "Web page"), ("Markdown", "Markdown file")],
                    multiple: true, selected: &["PDF"]
                )
                <div class="flex items-center gap-3">
                    <button type="submit" class="rounded-lg bg-primary px-3 py-1.5 text-sm text-primary-foreground">"Confirm"</button>
                    <output class="text-sm"></output>
                </div>
            </form>
        </div>
    })
}
