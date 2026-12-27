use crate::components::{
    area_chart::area_chart,
    chart::{ChartSeries, labels},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        area_chart(
            label: "Daily temperature range",
            category_header: "Month",
            categories: labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"]),
            series: vec![
                ChartSeries::new("High", [42., 58., 51., 73., 55., 68.]),
                ChartSeries::new("Low", [18., 25., 21., 34., 20., 26.]),
            ],
            range: true,
            legend: true
        )
    })
}
