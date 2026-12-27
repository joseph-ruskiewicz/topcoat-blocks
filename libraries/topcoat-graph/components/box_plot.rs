use super::{
    chart::{ChartFormat, chart, series_color},
    chart_tooltip::circle,
    chart_tooltip::numeric_axis,
    chart_tooltip::{Glyph, vector_plot},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

struct Summary {
    min: f64,
    low: f64,
    q1: f64,
    median: f64,
    q3: f64,
    high: f64,
    max: f64,
    outliers: Vec<f64>,
}
fn summary(mut data: Vec<f64>) -> Option<Summary> {
    data.retain(|n| n.is_finite());
    data.sort_by(f64::total_cmp);
    let min = *data.first()?;
    let max = *data.last()?;
    let quantile = |q: f64| {
        let at = q * (data.len() - 1) as f64;
        let frac = at.fract();
        data[at.floor() as usize] * (1. - frac) + data[at.ceil() as usize] * frac
    };
    let [q1, median, q3] = [0.25, 0.5, 0.75].map(quantile);
    let margin = 1.5 * (q3 - q1);
    let first = data.partition_point(|v| *v < q1 - margin);
    let last = data.partition_point(|v| *v <= q3 + margin);
    let outliers = data[..first].iter().chain(&data[last..]).copied().collect();
    Some(Summary {
        min,
        low: data[first],
        q1,
        median,
        q3,
        high: data[last - 1],
        max,
        outliers,
    })
}

/// Compare quartiles and outliers for several samples.
#[component]
pub async fn box_plot(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Group labels and raw samples. Empty groups and nonfinite readings are skipped.
    groups: Vec<(String, Vec<f64>)>,
    /// Draw points outside the whiskers.
    #[default(true)]
    show_outliers: bool,
    /// Print the median beside the box.
    #[default]
    show_median: bool,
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
    /// Attributes on the figure.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let mut glyphs = Vec::new();
    let empty = String::from("No data");

    let groups: Vec<_> = groups
        .into_iter()
        .filter_map(|(name, samples)| summary(samples).map(|stats| (name, stats)))
        .collect();
    let lo = groups
        .iter()
        .map(|(_, s)| s.min)
        .reduce(f64::min)
        .unwrap_or(0.);
    let hi = groups
        .iter()
        .map(|(_, s)| s.max)
        .reduce(f64::max)
        .unwrap_or(1.);
    let scale = numeric_axis(&mut glyphs, lo, hi, value_format, grid);
    let step = 420. / groups.len().max(1) as f64;
    for (i, (name, s)) in groups.iter().enumerate() {
        let x = 76. + step * (i as f64 + 0.5);
        let w = (step * 0.52).min(70.);
        let [low, q1, mid, q3, high] = [s.low, s.q1, s.median, s.q3, s.high].map(|v| scale.map(v));
        let color = series_color(i, None);
        let cap = x - w / 4.;
        let whisker = format!(
            "M{x},{low}V{high}M{cap},{low}h{}M{cap},{high}h{}",
            w / 2.,
            w / 2.
        );
        glyphs.push(Glyph::line(whisker, "currentColor", 2.));
        let values = [s.low, s.q1, s.median, s.q3, s.high].map(|v| value_format.display(v));
        let mut detail = format!(
            "Low {} · Q1 {} · Median {} · Q3 {} · High {}",
            values[0], values[1], values[2], values[3], values[4]
        );
        if !s.outliers.is_empty() {
            let extremes = s
                .outliers
                .iter()
                .map(|v| value_format.display(*v))
                .collect::<Vec<_>>()
                .join(", ");
            detail.push_str(&format!(" · Outliers {extremes}"));
        }
        glyphs.push(Glyph {
            path: format!("M{},{q3}h{w}v{}h-{w}Z", x - w / 2., (q1 - q3).max(2.)),
            x,
            y: mid,
            title: name.clone(),
            detail,
            fill: color.clone(),
            ..Glyph::default()
        });
        glyphs.push(Glyph::line(
            format!("M{},{mid}h{w}", x - w / 2.),
            "var(--foreground)",
            3.,
        ));
        if show_outliers {
            for v in &s.outliers {
                glyphs.push(Glyph {
                    path: circle(x, scale.map(*v), 4.),
                    fill: color.clone(),
                    ..Glyph::default()
                });
            }
        }
        glyphs.push(Glyph::text(x, 300., name.clone()));
        if show_median {
            glyphs.push(Glyph::text(x + w / 2. + 23., mid, values[2].clone()));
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

#[test]
fn quartiles_interpolate_and_whiskers_exclude_outliers() {
    let s = summary(vec![12., 10., 14., 16., 18., 90.]).unwrap();
    assert_eq!((s.q1, s.median, s.q3), (12.5, 15., 17.5));
    assert_eq!((s.low, s.high), (10., 18.));
    assert_eq!(s.outliers, [90.]);
}
