use super::{
    chart::{ChartFormat, chart, series_color},
    chart_legend::chart_legend,
    chart_tooltip::numeric_axis,
    chart_tooltip::{Glyph, vector_plot},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// The low and high must enclose both the open and the close.
#[derive(Clone, Debug)]
pub struct Candle {
    pub label: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}
impl Candle {
    pub fn new(label: impl Into<String>, open: f64, high: f64, low: f64, close: f64) -> Self {
        Self {
            label: label.into(),
            open,
            high,
            low,
            close,
        }
    }
    fn valid(&self) -> bool {
        [self.open, self.high, self.low, self.close]
            .iter()
            .all(|n| n.is_finite())
            && self.low <= self.open.min(self.close)
            && self.high >= self.open.max(self.close)
    }
}

/// Render open, high, low and close prices for each period.
#[component]
pub async fn candlestick_chart(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Observations in chronological order.
    candles: Vec<Candle>,
    /// Leave the body of rising candles unfilled.
    #[default]
    hollow: bool,
    /// Show one period label in this many.
    #[default(1)]
    label_every: usize,
    /// Draw horizontal lines at value ticks.
    #[default(true)]
    grid: bool,
    /// Numeric formatting for captions, tooltips and the accessible table.
    #[default]
    value_format: ChartFormat,
    /// Chart height in pixels. Zero uses the aspect ratio.
    #[default]
    height: u32,
    /// Responsive width divided by height.
    #[default(1.5625)]
    aspect_ratio: f64,
    /// Animate the plot when motion is allowed.
    #[default]
    animated: bool,
    /// Reveal details on hover, tap or keyboard focus.
    #[default(true)]
    tooltip: bool,
    /// Display the color key.
    #[default]
    legend: bool,
    /// Make the legend a set of visibility controls.
    #[default]
    interactive_legend: bool,
    /// Attributes on the figure.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let mut glyphs = Vec::new();
    let empty = String::from("No data");

    let candles: Vec<_> = candles.into_iter().filter(Candle::valid).collect();
    let lo = candles.iter().map(|c| c.low).reduce(f64::min).unwrap_or(0.);
    let hi = candles
        .iter()
        .map(|c| c.high)
        .reduce(f64::max)
        .unwrap_or(1.);
    let scale = numeric_axis(&mut glyphs, lo, hi, value_format, grid);
    let step = 420. / candles.len().max(1) as f64;
    let items = vec![
        ("Up".to_owned(), series_color(1, None)),
        ("Down".to_owned(), series_color(0, None)),
    ];
    for (i, c) in candles.iter().enumerate() {
        let x = 76. + step * (i as f64 + 0.5);
        let (a, b) = (scale.map(c.open), scale.map(c.close));
        let w = (step * 0.62).min(40.);
        let index = usize::from(c.close < c.open);
        let color = items[index].1.clone();
        let mut wick = Glyph::line(
            format!("M{x},{}V{}", scale.map(c.low), scale.map(c.high)),
            &color,
            2.,
        );
        wick.index = index;
        glyphs.push(wick);
        if i % label_every.max(1) == 0 {
            glyphs.push(Glyph::text(x, 300., c.label.clone()));
        }
        let [o, h, l, close] = [c.open, c.high, c.low, c.close].map(|v| value_format.display(v));
        glyphs.push(Glyph {
            path: format!(
                "M{},{}h{w}v{}h-{w}Z",
                x - w / 2.,
                a.min(b),
                (a - b).abs().max(1.)
            ),
            x,
            y: (a + b) / 2.,
            index,
            stroke: color.clone(),
            width: 2.,
            fill: if hollow && index == 0 {
                "var(--background)".into()
            } else {
                color
            },
            title: c.label.clone(),
            detail: format!("Open {o} · High {h} · Low {l} · Close {close}"),
            ..Glyph::default()
        });
    }

    Ok(view! {
        chart(
            label: label.clone(),
            height: height,
            aspect_ratio: aspect_ratio,
            animated: animated,
            attrs: attrs,
            vector_plot(
                label: label,
                glyphs: glyphs,
                tooltip: tooltip,
                empty: empty,
                if legend || interactive_legend {
                    chart_legend(items: items, interactive: interactive_legend)
                }
            )
        )
    })
}
