use crate::components::pie_chart::{PieSlice, pie_chart};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        pie_chart(
            label: "Sessions by device",
            category_header: "Device",
            value_header: "Sessions",
            slices: vec![
                PieSlice::new("Web", 52.),
                PieSlice::new("iOS", 30.),
                PieSlice::new("TV", 18.),
            ],
            donut: true,
            padding: 3.,
            radius: 4.
        )
    })
}
