use crate::components::{candlestick_chart::Candle, candlestick_chart::candlestick_chart};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(
        view! {
            candlestick_chart(
                label: "Daily prices",
                candles: vec![
                    Candle::new("Mon", 31., 36., 29., 34.),
                    Candle::new("Tue", 34., 35., 30., 32.),
                    Candle::new("Wed", 32., 40., 31., 38.),
                    Candle::new("Thu", 38., 42., 33., 35.),
                    Candle::new("Fri", 35., 43., 34., 41.),
                ],
                legend: true,
                interactive_legend: true
            )
        },
    )
}
