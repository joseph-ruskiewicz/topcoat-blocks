use super::{
    chart::{ChartSeries, chart, chart_table, series_color},
    topcoat_graph::{XyOptions, xy_layout},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// A bounded stream of labeled readings. Send a chartappend CustomEvent
/// with detail {label, value} to the wrapper. Load topcoat_graph::JS once.
#[component]
pub async fn live_chart(
    cx: &Cx,
    /// Accessible chart and series name.
    #[into]
    label: String,
    /// Initial labels and finite values from oldest to newest.
    samples: Vec<(String, f64)>,
    /// Number of readings retained, between 2 and 1000.
    #[default(30)]
    capacity: usize,
    /// Start paused and buffer incoming data.
    #[default]
    paused: bool,
    /// Fill below the line.
    #[default]
    area: bool,
    /// CSS series color.
    #[into]
    #[default]
    color: String,
    /// Fixed plot height in pixels.
    #[default(220)]
    height: u32,
    /// Attributes and application hooks for dispatching chartappend.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let capacity = capacity.clamp(2, 1000);
    let mut samples: Vec<_> = samples.into_iter().filter(|(_, v)| v.is_finite()).collect();
    samples.drain(..samples.len().saturating_sub(capacity));
    let (categories, values): (Vec<_>, Vec<_>) = samples.iter().cloned().unzip();
    let layout = xy_layout(values.len(), &[&values], &XyOptions::default());
    let color = series_color(0, (!color.is_empty()).then_some(&color));
    Ok(view! {
        <div
            class="grid min-w-0 w-full gap-3"
            data-live-chart=""
            data-capacity=(capacity.to_string())
            data-paused=(paused.to_string())
            (attrs)
        >
            <div class="flex items-center gap-2 text-sm">
                <span class="mr-auto font-medium">(&label)</span>
                <span data-latest="" class="tabular-nums"></span>
                <button
                    type="button"
                    data-pause=""
                    class="rounded-md border px-3 py-1 text-xs"
                >
                    (if paused { "Resume" } else { "Pause" })
                </button>
            </div>
            chart(
                label: label.clone(),
                height: height,
                animated: true,
                <div data-chart="plot" class="relative min-h-0 flex-1">
                    <svg
                        viewBox="0 0 100 100"
                        preserveAspectRatio="none"
                        class="absolute inset-0 size-full overflow-visible"
                        aria-hidden="true"
                    >
                        if area {
                            <path
                                data-chart="area"
                                d=(&layout.series[0].area)
                                fill=(&color)
                                fill-opacity="0.14"
                            ></path>
                        }
                        <path
                            data-chart="line"
                            d=(&layout.series[0].line)
                            fill="none"
                            stroke=(&color)
                            stroke-width="2.5"
                            vector-effect="non-scaling-stroke"
                        ></path>
                    </svg>
                    <div data-live-points="" class="absolute inset-0"></div>
                </div>
                <div data-live-axis="" class="flex justify-between"></div>
                chart_table(
                    label: label.clone(),
                    category_header: "Time",
                    categories: categories,
                    series: vec![ChartSeries::new(label.clone(), values)]
                )
            )
            <template>
                for (time, n) in samples {
                    <span data-value=(n.to_string())>(time)</span>
                }
            </template>
        </div>
    })
}
