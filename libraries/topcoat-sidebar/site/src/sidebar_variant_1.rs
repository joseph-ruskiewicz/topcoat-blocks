use crate::components::side_nav::side_nav;
use crate::components::topcoat_sidebar::Sidebar;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Sidebar::new(&[("Today", "Three meetings"), ("Saved", "Two articles")], 0).unwrap();
    Ok(view! { side_nav(data: data, title: "Personal workspace") })
}
