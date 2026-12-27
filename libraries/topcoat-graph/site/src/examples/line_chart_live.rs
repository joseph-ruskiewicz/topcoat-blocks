use crate::components::{
    chart::{ChartSeries, labels},
    line_chart::line_chart,
};
use topcoat::runtime::{Event, shard, signal};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[shard]
async fn readings(cx: &Cx) -> Result<impl View> {
    let step = signal(cx, || 0usize);
    let start = step.get() % 8;
    let samples = [13., 18., 15., 21., 16., 20., 25., 19.];
    let window: Vec<_> = samples.into_iter().cycle().skip(start).take(6).collect();
    Ok(view! {
        <div class="grid w-full gap-3">
            <button
                type="button"
                class="justify-self-start rounded-md border px-3 py-1"
                @click=$(|_e: Event| step.set((start + 1) % 8))
            >
                "Next reading"
            </button>
            line_chart(
                label: "Recent sensor readings",
                category_header: "Sample",
                categories: labels(["−5", "−4", "−3", "−2", "−1", "Now"]),
                series: vec![ChartSeries::new("Reading", window)],
                dots: true,
                animated: true,
                height: 220
            )
        </div>
    })
}

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { readings() })
}
