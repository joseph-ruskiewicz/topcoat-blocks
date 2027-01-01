use crate::components::side_nav::side_nav;
use crate::components::topcoat_sidebar::Sidebar;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let data = Sidebar::new(
        &[
            ("Projects", "Six projects"),
            ("Team", "Four members"),
            ("Files", "Eight uploads"),
        ],
        1,
    )
    .unwrap();
    Ok(view! { side_nav(data: data, title: "Team workspace") })
}
