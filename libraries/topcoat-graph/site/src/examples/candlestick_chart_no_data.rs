use crate::components::candlestick_chart::candlestick_chart;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! { candlestick_chart(label: "Daily prices", candles: vec![]) })
}
