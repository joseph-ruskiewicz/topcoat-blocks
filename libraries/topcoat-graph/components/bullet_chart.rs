use super::{
    chart::{ChartFormat, chart, series_color},
    chart_tooltip::{Glyph, vector_plot},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Compare a measure with its target and performance bands.
#[component]
pub async fn bullet_chart(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Label, actual value and target for each metric.
    items: Vec<(String, f64, f64)>,
    /// Minimum upper limit shared by all rows.
    #[default(100.)]
    maximum: f64,
    /// Shade the intervals below 50%, 50–80% and above 80% of the scale.
    #[default(true)]
    bands: bool,
    /// Change the bar color when the target is met.
    #[default]
    highlight: bool,
    /// Show actual values next to the tracks.
    #[default(true)]
    show_labels: bool,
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
    /// Attributes on the figure.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let mut glyphs = Vec::new();
    let empty = String::from("No data");

    let items: Vec<_> = items
        .into_iter()
        .filter(|(_, value, target)| {
            value.is_finite() && target.is_finite() && *value >= 0. && *target >= 0.
        })
        .collect();
    let max = items.iter().map(|(_, v, t)| v.max(*t)).fold(
        if maximum.is_finite() {
            maximum.max(0.)
        } else {
            0.
        },
        f64::max,
    );
    let max = if max == 0. { 1. } else { max };
    let step = 300. / items.len().max(1) as f64;
    for (i, (name, v, t)) in items.into_iter().enumerate() {
        let y = 10. + step * (i as f64 + 0.5);
        let h = (step * 0.55).min(48.);
        let width = 330.;
        let x = 112.;
        let bar = v / max * width;
        let goal = t / max * width + x;
        let fmt = value_format.display(v);
        let bg = |start: f64, end: f64, opacity: f64| Glyph {
            path: format!(
                "M{},{}h{}v{h}h-{}Z",
                x + start * width,
                y - h / 2.,
                (end - start) * width,
                (end - start) * width
            ),
            fill: "currentColor".into(),
            opacity: Some(opacity),
            ..Glyph::default()
        };
        if bands {
            glyphs.push(bg(0., 0.5, 0.10));
            glyphs.push(bg(0.5, 0.8, 0.21));
            glyphs.push(bg(0.8, 1., 0.34));
        } else {
            glyphs.push(bg(0., 1., 0.12));
        }
        let bar = bar.max(1.);
        glyphs.push(Glyph {
            path: format!("M{x},{}h{bar}v{}h-{bar}Z", y - h / 4., h / 2.),
            x: x + bar / 2.,
            y,
            fill: series_color(if highlight && v >= t { 1 } else { 0 }, None),
            title: name.clone(),
            detail: format!("Actual {fmt} · Target {}", value_format.display(t)),
            ..Glyph::default()
        });
        glyphs.push(Glyph::line(
            format!("M{goal},{}v{}", y - h * 0.6, h * 1.2),
            "var(--foreground)",
            3.,
        ));
        glyphs.push(Glyph::text(53., y, name));
        if show_labels {
            glyphs.push(Glyph::text(471., y, fmt));
        }
    }

    Ok(view! {
        chart(
            label: label.clone(),
            height: height,
            aspect_ratio: aspect_ratio,
            animated: animated,
            attrs: attrs,
            vector_plot(label: label, glyphs: glyphs, tooltip: tooltip, empty: empty)
        )
    })
}
