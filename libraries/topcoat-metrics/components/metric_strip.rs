use super::label::label;
use super::select::select;
use super::topcoat_metrics::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn metric_strip(
    cx: &Cx,
    data: Metrics,
    /// Heading for this instance.
    #[default("Performance")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-metrics">
            <div class="tools">
                <strong>(title)</strong>
                label(
                    "Compare "
                    select(attrs: attributes! { aria-label="Period" })
                )
            </div>
            <div class="strip" aria-live="polite">
                for m in data.0 {
                    <div
                        data-name=(m.name)
                        data-target=(m.target.to_string())
                        data-history=(m
                            .values
                            .iter()
                            .map(i64::to_string)
                            .collect::<Vec<_>>()
                            .join(","))
                    ></div>
                }
            </div>
        </section>
        (child)
    })
}
