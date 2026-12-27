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

/// Show how signed changes contribute to a cumulative balance.
#[component]
pub async fn waterfall_chart(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Ordered changes. Use None to draw a subtotal from zero without changing the running balance.
    steps: Vec<(String, Option<f64>)>,
    /// Connect consecutive bars at the previous balance.
    #[default(true)]
    connectors: bool,
    /// Display each change or subtotal on its bar.
    #[default]
    show_labels: bool,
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

    let mut total = 0.;
    let mut bounds = vec![];
    let (mut lo, mut hi) = (0_f64, 0_f64);
    for (name, amount) in steps {
        let (a, b, index) = match amount {
            Some(delta) if (total + delta).is_finite() => {
                (total, total + delta, usize::from(delta < 0.))
            }
            None => (0., total, 2),
            _ => continue,
        };
        total = b;
        lo = lo.min(b);
        hi = hi.max(b);
        bounds.push((name, a, b, index));
    }
    let items = vec![
        ("Increase".to_owned(), series_color(1, None)),
        ("Decrease".to_owned(), series_color(0, None)),
        ("Total".to_owned(), series_color(2, None)),
    ];
    let scale = numeric_axis(&mut glyphs, lo, hi, value_format, grid);
    let step = 420. / bounds.len().max(1) as f64;
    for (i, (name, a, b, index)) in bounds.iter().enumerate() {
        let (y0, y1) = (scale.map(*a), scale.map(*b));
        let x = 76. + (i as f64 + 0.5) * step;
        let w = step * 0.66;
        if connectors && i + 1 < bounds.len() {
            glyphs.push(Glyph::line(
                format!("M{},{y1}h{}", x + w / 2., step - w),
                "currentColor",
                1.,
            ));
        }
        let text = value_format.display(b - a);
        let detail = if *index == 2 {
            text.clone()
        } else {
            format!("Change {text} · Balance {}", value_format.display(*b))
        };
        let mut category = Glyph::text(x, 300., name.clone());
        category.index = *index;
        glyphs.push(category);
        glyphs.push(Glyph {
            path: format!(
                "M{},{}h{w}v{}h-{w}Z",
                x - w / 2.,
                y0.min(y1),
                (y1 - y0).abs().max(1.)
            ),
            x,
            y: (y0 + y1) / 2.,
            title: name.clone(),
            detail,
            caption: if show_labels { text } else { String::new() },
            index: *index,
            fill: items[*index].1.clone(),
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
