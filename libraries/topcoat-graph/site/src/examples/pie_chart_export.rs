use crate::components::{chart_export::chart_export, pie_chart::PieSlice, pie_chart::pie_chart};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            chart_export(
                filename: "visits",
                pie_chart(
                    label: "Visits",
                    category_header: "Device",
                    value_header: "Visits",
                    slices: vec![PieSlice::new("Web", 52.), PieSlice::new("App", 38.)]
                )
            )
        },
    )
}
