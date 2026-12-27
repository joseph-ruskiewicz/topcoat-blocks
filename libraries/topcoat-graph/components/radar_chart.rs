use super::{
    chart::ChartSeries,
    chart::{ChartFormat, chart, series_color},
    chart_legend::chart_legend,
    chart_tooltip::circle,
    chart_tooltip::{Glyph, vector_plot},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Compare profiles on three or more evenly spaced axes.
#[component]
pub async fn radar_chart(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Names around the perimeter in clockwise order.
    categories: Vec<String>,
    /// One nonnegative value per axis for each named series.
    series: Vec<ChartSeries>,
    /// Minimum outer scale limit. Larger observations expand the scale.
    #[default]
    maximum: f64,
    /// Number of grid rings from one through twelve.
    #[default(4)]
    rings: usize,
    /// Draw circular rings instead of polygons.
    #[default]
    circular: bool,
    /// Shade complete polygons.
    #[default(true)]
    filled: bool,
    /// Write values at each point.
    #[default]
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

    let n = categories.len();
    let items: Vec<_> = series
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.clone(), series_color(i, s.color.as_deref())))
        .collect();
    let max = series
        .iter()
        .flat_map(|s| s.values.iter().take(n))
        .copied()
        .filter(|v| v.is_finite())
        .fold(
            if maximum.is_finite() {
                maximum.max(0.)
            } else {
                0.
            },
            f64::max,
        );
    let max = if max == 0. { 1. } else { max };
    if n >= 3 {
        let xy = |j: usize, r: f64| {
            let a = std::f64::consts::TAU * j as f64 / n as f64;
            (250. + a.sin() * r, 160. - a.cos() * r)
        };
        let polygon = |r: f64| {
            (0..n)
                .map(|j| {
                    let (x, y) = xy(j, r);
                    format!("{}{},{}", if j == 0 { "M" } else { "L" }, x, y)
                })
                .collect::<String>()
                + "Z"
        };
        let count = rings.clamp(1, 12);
        for k in 1..=count {
            let r = 122. * k as f64 / count as f64;
            glyphs.push(Glyph::line(
                if circular {
                    circle(250., 160., r)
                } else {
                    polygon(r)
                },
                "var(--border)",
                1.5,
            ));
        }
        for (j, name) in categories.iter().enumerate() {
            let (x, y) = xy(j, 122.);
            glyphs.push(Glyph::line(
                format!("M250,160L{x},{y}"),
                "var(--border)",
                1.,
            ));
            let (x, y) = xy(j, 146.);
            glyphs.push(Glyph::text(x, y, name.clone()));
        }
        let mut samples = Vec::new();
        for (i, s) in series.iter().enumerate() {
            let color = &items[i].1;
            let mut outline = String::new();
            let mut complete = true;
            let mut pen = "M";
            for (j, name) in categories.iter().enumerate() {
                let Some(&v) = s.values.get(j).filter(|v| v.is_finite() && **v >= 0.) else {
                    complete = false;
                    pen = "M";
                    continue;
                };
                let (x, y) = xy(j, v / max * 122.);
                outline.push_str(&format!("{pen}{x},{y}"));
                pen = "L";
                let text = value_format.display(v);
                samples.push(Glyph {
                    path: circle(x, y, 5.),
                    fill: color.clone(),
                    stroke: "var(--background)".into(),
                    width: 1.5,
                    index: i,
                    title: format!("{} · {name}", s.name),
                    detail: text.clone(),
                    x,
                    y,
                    caption: if show_labels { text } else { String::new() },
                    ..Glyph::default()
                });
            }
            if complete {
                outline.push('Z');
            }
            if filled && complete {
                glyphs.push(Glyph {
                    path: outline.clone(),
                    fill: color.clone(),
                    opacity: Some(0.16),
                    index: i,
                    ..Glyph::default()
                });
            }
            let mut line = Glyph::line(outline, color, 2.5);
            line.index = i;
            glyphs.push(line);
        }
        glyphs.extend(samples);
    }
    let empty = if n < 3 && n > 0 {
        "Provide at least three categories".into()
    } else {
        empty
    };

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
