use super::{
    chart::{ChartFormat, chart, series_color},
    chart_legend::chart_legend,
    chart_tooltip::circle,
    chart_tooltip::{Glyph, vector_plot},
    topcoat_graph::{scale::Linear, ticks::nice},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// One observation. Size is used only in bubble mode.
#[derive(Clone, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub name: String,
}
impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            size: 1.,
            name: String::new(),
        }
    }
    pub fn size(mut self, v: f64) -> Self {
        self.size = v;
        self
    }
    pub fn name(mut self, text: impl Into<String>) -> Self {
        self.name = text.into();
        self
    }
}
/// Observations sharing one name and color.
#[derive(Clone, Debug)]
pub struct ScatterSeries {
    pub name: String,
    pub points: Vec<Point>,
    pub color: Option<String>,
}
impl ScatterSeries {
    pub fn new(name: impl Into<String>, points: Vec<Point>) -> Self {
        Self {
            name: name.into(),
            points,
            color: None,
        }
    }
    pub fn color(mut self, css: impl Into<String>) -> Self {
        self.color = Some(css.into());
        self
    }
}

/// Plot numeric pairs on independent axes with optional area encoding.
#[component]
pub async fn scatter_chart(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Named groups of numeric samples.
    series: Vec<ScatterSeries>,
    /// Horizontal axis caption.
    #[into]
    #[default("X".to_owned())]
    x_label: String,
    /// Vertical axis caption.
    #[into]
    #[default("Y".to_owned())]
    y_label: String,
    /// Format horizontal positions independently.
    #[default]
    x_format: ChartFormat,
    /// Map positive size values to circle area.
    #[default]
    bubbles: bool,
    /// Tooltip name for the third dimension.
    #[into]
    #[default("Size".to_owned())]
    size_label: String,
    /// Join samples in input order.
    #[default]
    connect: bool,
    /// Label points by name.
    #[default]
    show_labels: bool,
    /// Include zero on both axes.
    #[default]
    include_zero: bool,
    /// Draw grid lines at the ticks.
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

    let items: Vec<_> = series
        .iter()
        .enumerate()
        .map(|(i, s)| (s.name.clone(), series_color(i, s.color.as_deref())))
        .collect();
    let valid = |p: &Point| {
        p.x.is_finite() && p.y.is_finite() && (!bubbles || (p.size.is_finite() && p.size > 0.))
    };
    let points: Vec<_> = series
        .iter()
        .flat_map(|s| s.points.iter())
        .filter(|p| valid(p))
        .collect();
    if !points.is_empty() {
        let bounds = |axis: fn(&Point) -> f64| {
            let first = if include_zero { 0. } else { axis(points[0]) };
            let (lo, hi) = points
                .iter()
                .map(|p| axis(p))
                .fold((first, first), |(a, b), v| (a.min(v), b.max(v)));
            nice(lo, hi, 4, false)
        };
        let xt = bounds(|p| p.x);
        let yt = bounds(|p| p.y);
        let xs = Linear::new(xt.domain(), (85., 465.));
        let ys = Linear::new(yt.domain(), (235., 36.));
        for &v in &xt.values {
            let x = xs.map(v);
            if grid {
                glyphs.push(Glyph::line(format!("M{x},25V255"), "var(--border)", 1.));
            }
            glyphs.push(Glyph::text(x, 276., x_format.display(v)));
        }
        for &v in &yt.values {
            let y = ys.map(v);
            if grid {
                glyphs.push(Glyph::line(format!("M65,{y}H490"), "var(--border)", 1.));
            }
            glyphs.push(Glyph::text(34., y, value_format.display(v)));
        }
        glyphs.push(Glyph::text(270., 304., x_label.clone()));
        glyphs.push(Glyph::text(85., 10., y_label.clone()));
        let max_size = points.iter().map(|p| p.size).fold(0., f64::max);
        for (i, s) in series.iter().enumerate() {
            let color = &items[i].1;
            if connect {
                let d = s
                    .points
                    .iter()
                    .filter(|p| valid(p))
                    .enumerate()
                    .map(|(j, p)| {
                        format!(
                            "{}{},{}",
                            if j == 0 { "M" } else { "L" },
                            xs.map(p.x),
                            ys.map(p.y)
                        )
                    })
                    .collect();
                let mut line = Glyph::line(d, color, 2.);
                line.index = i;
                glyphs.push(line);
            }
            for p in s.points.iter().filter(|p| valid(p)) {
                let (x, y) = (xs.map(p.x), ys.map(p.y));
                let r = if bubbles {
                    (p.size / max_size).sqrt() * 21.
                } else {
                    6.
                };
                let mut detail = format!(
                    "{x_label} {} · {y_label} {}",
                    x_format.display(p.x),
                    value_format.display(p.y)
                );
                if bubbles {
                    detail.push_str(&format!(
                        " · {size_label} {}",
                        ChartFormat::Number.display(p.size)
                    ));
                }
                glyphs.push(Glyph {
                    path: circle(x, y, r),
                    x,
                    y,
                    fill: color.clone(),
                    stroke: color.clone(),
                    width: 1.5,
                    opacity: Some(0.78),
                    index: i,
                    title: if p.name.is_empty() {
                        s.name.clone()
                    } else {
                        format!("{} · {}", s.name, p.name)
                    },
                    detail,
                    caption: if show_labels {
                        p.name.clone()
                    } else {
                        String::new()
                    },
                });
            }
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
