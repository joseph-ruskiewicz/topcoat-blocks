use super::{
    chart::{ChartFormat, chart, series_color},
    chart_legend::chart_legend,
    chart_tooltip::{Glyph, vector_plot},
    topcoat_graph::pie::sector_at,
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Display independent values as concentric progress arcs.
#[component]
pub async fn radial_bar_chart(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Names and nonnegative amounts in display order.
    items: Vec<(String, f64)>,
    /// Optional CSS colors by input index.
    #[default]
    colors: Vec<String>,
    /// Display names and formatted values.
    #[default(true)]
    show_labels: bool,
    /// Minimum full-track value. Larger observations expand this limit.
    #[default(100.)]
    maximum: f64,
    /// Draw semicircles from left to right.
    #[default]
    half: bool,
    /// Show the unfilled part of each ring.
    #[default(true)]
    track: bool,
    /// Optional center caption.
    #[into]
    #[default]
    center: String,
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

    let rows: Vec<_> = items
        .into_iter()
        .enumerate()
        .filter(|(_, (_, v))| v.is_finite() && *v >= 0.)
        .collect();
    let limit = rows.iter().map(|(_, (_, v))| *v).fold(
        if maximum.is_finite() {
            maximum.max(0.)
        } else {
            0.
        },
        f64::max,
    );
    let limit = if limit > 0. { limit } else { 1. };
    let width = 105. / rows.len().max(1) as f64;
    let sweep = if half {
        std::f64::consts::PI
    } else {
        std::f64::consts::TAU
    };
    let center_y = if half { 228. } else { 160. };
    let start = if half { -sweep / 2. } else { 0. };
    let mut items = Vec::new();
    for (i, (source, (name, v))) in rows.into_iter().enumerate() {
        let outer = 143. - width * i as f64;
        let inner = outer - width * 0.79;
        let end = start + sweep * (v / limit);
        let color = series_color(source, colors.get(source).map(String::as_str));
        items.push((name.clone(), color.clone()));
        let text = value_format.display(v);
        if track || v == 0. {
            glyphs.push(Glyph {
                path: sector_at(center_y, inner, outer, start, start + sweep),
                fill: "currentColor".into(),
                opacity: Some(0.13),
                index: i,
                ..Glyph::default()
            });
        }
        let (x, y) = (250., center_y - (inner + outer) / 2.);
        glyphs.push(Glyph {
            path: sector_at(
                center_y,
                inner,
                outer,
                start,
                if v > 0. { end } else { start + sweep },
            ),
            fill: if v > 0. { color } else { "transparent".into() },
            title: name.clone(),
            detail: text.clone(),
            index: i,
            x,
            y,
            caption: if show_labels {
                format!("{name} {text}")
            } else {
                String::new()
            },
            ..Glyph::default()
        });
    }
    if !center.is_empty() {
        glyphs.push(Glyph::text(250., center_y, center));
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
