use crate::components::{
    chart::{ChartSeries, chart, chart_table, labels, series_color},
    chart_plot::{chart_area, chart_line},
    topcoat_graph::{XyOptions, xy_layout},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let days = labels(["Mon", "Tue", "Wed", "Thu", "Fri"]);
    let values = [24., 42., 35., 72., 58.];
    let layout = xy_layout(
        days.len(),
        &[&values],
        &XyOptions {
            include_zero: true,
            ..Default::default()
        },
    );
    let shape = layout.series[0].clone();
    Ok(view! {
        chart(
            label: "Daily orders",
            height: 180,
            <div data-chart="plot" class="relative flex-1">
                <svg
                    viewBox="0 0 100 100"
                    preserveAspectRatio="none"
                    aria-hidden="true"
                    class="absolute inset-0 size-full"
                    style=(format!("color:{}", series_color(0, None)))
                >
                    chart_area(d: shape.area.clone(), color: series_color(0, None))
                    chart_line(
                        d: shape.line.clone(),
                        color: series_color(0, None),
                        dashed: true
                    )
                </svg>
            </div>
            chart_table(
                label: "Daily orders",
                category_header: "Day",
                categories: days,
                series: vec![ChartSeries::new("Orders", values)]
            )
        )
    })
}
