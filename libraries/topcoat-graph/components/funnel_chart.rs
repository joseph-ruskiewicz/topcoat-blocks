use super::{
    chart::{ChartFormat, chart, series_color},
    chart_legend::chart_legend,
    chart_tooltip::{Glyph, vector_plot},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Compare stage widths in input order without sorting the funnel.
#[component]
pub async fn funnel_chart(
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
    /// Draw constant-width steps instead of tapering to the next value.
    #[default]
    stepped: bool,
    /// Report each stage as a percentage of the first positive starting value.
    #[default]
    conversion: bool,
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
    let peak = rows.iter().map(|(_, (_, v))| *v).fold(0., f64::max);
    let mut items = Vec::new();
    if peak > 0. {
        let first = rows[0].1.1;
        let step = 300. / rows.len() as f64;
        for (i, (source, (name, v))) in rows.iter().enumerate() {
            let next = rows.get(i + 1).map(|(_, (_, n))| *n).unwrap_or(*v);
            let a = v / peak * 224.;
            let b = if stepped { a } else { next / peak * 224. };
            let y = 10. + step * i as f64;
            let bottom = y + step * 0.96;
            let path = format!(
                "M{},{}H{}L{},{}H{}Z",
                250. - a,
                y,
                250. + a,
                250. + b,
                bottom,
                250. - b
            );
            let color = series_color(*source, colors.get(*source).map(String::as_str));
            items.push((name.clone(), color.clone()));
            let mut text = value_format.display(*v);
            if conversion && first > 0. {
                text.push_str(&format!(
                    " · {}",
                    ChartFormat::Percent.display(v / first * 100.)
                ));
            }
            glyphs.push(Glyph {
                path: if a == 0. && b == 0. {
                    format!("M190,{y}H310V{bottom}H190Z")
                } else {
                    path
                },
                fill: if a == 0. && b == 0. {
                    "transparent".into()
                } else {
                    color
                },
                index: i,
                x: 250.,
                y: (y + bottom) / 2.,
                title: name.clone(),
                detail: text.clone(),
                caption: if show_labels {
                    format!("{name} · {text}")
                } else {
                    String::new()
                },
                ..Glyph::default()
            });
        }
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
