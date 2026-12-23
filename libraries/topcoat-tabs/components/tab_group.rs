use super::topcoat_tabs::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, component, view},
};

pub enum Panel<'a> {
    Text(String),
    Content(Child<'a>),
}

impl<'a> Tabs<Panel<'a>> {
    pub fn views(items: Vec<(&str, Child<'a>)>, active: usize) -> Option<Self> {
        if active >= items.len() || items.iter().any(|(label, _)| label.trim().is_empty()) {
            return None;
        }
        Some(Self {
            items: items
                .into_iter()
                .map(|(label, view)| (label.to_owned(), Panel::Content(view)))
                .collect(),
            active,
        })
    }
}

impl From<Tabs> for Tabs<Panel<'_>> {
    fn from(data: Tabs) -> Self {
        Self {
            items: data
                .items
                .into_iter()
                .map(|(label, text)| (label, Panel::Text(text)))
                .collect(),
            active: data.active,
        }
    }
}

#[component]
pub async fn tab_group(cx: &Cx, #[into] data: Tabs<Panel<'_>>) -> Result<impl View> {
    let (labels, panels): (Vec<_>, Vec<_>) = data.items.into_iter().unzip();
    Ok(view! {
        <section class="tb-tabs">
            <div class="tools" role="tablist" aria-label="Details">
                for (i, label) in labels.into_iter().enumerate() {
                    <button type="button"
                        role="tab"
                        aria-selected=((i == data.active).to_string())
                    >
                        (label)
                    </button>
                }
            </div>
            for (i, panel) in panels.into_iter().enumerate() {
                <article tabindex="0" role="tabpanel" hidden=(i != data.active)>
                    match panel {
                        Panel::Text(text) => { (text) }
                        Panel::Content(content) => { (content) }
                    }
                </article>
            }
        </section>
    })
}
