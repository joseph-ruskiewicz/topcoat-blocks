use super::topcoat_graph::{
    Orientation,
    fmt::{num, value},
};
use topcoat::{
    Result,
    context::Cx,
    runtime::Signal,
    view::{Attributes, Child, StaticClass, View, class, component, view},
};

/// Numeric display shared by ticks, labels, tooltips and accessible tables.
#[derive(Default, Clone, Copy, Debug)]
pub enum ChartFormat {
    #[default]
    Number,
    Decimal(u8),
    /// Use percentage points, for example 42 means 42%.
    Percent,
    Currency(&'static str),
    Compact,
    Custom(fn(f64) -> String),
}
impl ChartFormat {
    pub fn display(self, n: f64) -> String {
        if !n.is_finite() {
            return String::new();
        }
        match self {
            Self::Number => value(n),
            Self::Decimal(d) => format!("{:.*}", d.min(12) as usize, n),
            Self::Percent => format!("{}%", num(n)),
            Self::Currency(code) => {
                let prefix = match code {
                    "USD" => "$",
                    "EUR" => "€",
                    "GBP" => "£",
                    _ => code,
                };
                format!("{prefix}{n:.2}")
            }
            Self::Compact => {
                for (limit, suffix) in [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")] {
                    if n.abs() >= limit {
                        return format!("{}{suffix}", num(n / limit));
                    }
                }
                value(n)
            }
            Self::Custom(f) => f(n),
        }
    }
}

/// One series of a chart: a name and a value per category.
#[derive(Clone, Debug)]
pub struct ChartSeries {
    /// The series' name, shown in the legend, the tooltip and the data table.
    pub name: String,
    /// One value per category, in category order. A non-finite value such as
    /// `f64::NAN` means there is no value for that category.
    pub values: Vec<f64>,
    /// A CSS color for the series. Without one it takes the next chart color.
    pub color: Option<String>,
}

impl ChartSeries {
    /// A series in the next chart color.
    ///
    /// ```ignore
    /// ChartSeries::new("Cards", [2.0, 5.0, 12.0])
    /// ```
    pub fn new(name: impl Into<String>, values: impl Into<Vec<f64>>) -> Self {
        Self {
            name: name.into(),
            values: values.into(),
            color: None,
        }
    }

    /// Sets the series' color to any CSS color, such as `"var(--primary)"`.
    ///
    /// The text goes into a `style` attribute as written. Pass colors your app
    /// defines; check a color that a user chose before passing it on.
    pub fn color(mut self, css: impl Into<String>) -> Self {
        self.color = Some(css.into());
        self
    }
}

/// Category labels from anything string-like: `labels(["Q1", "Q2"])`.
pub fn labels<T: Into<String>>(items: impl IntoIterator<Item = T>) -> Vec<String> {
    items.into_iter().map(Into::into).collect()
}

/// The CSS color of the series at `index`: `explicit` when given, otherwise one of the
/// five chart colors in turn.
///
/// The chart colors are the theme's `--chart-1` to `--chart-5`. A theme without them
/// gets the defaults in [`CHART_VARS`].
pub fn series_color(index: usize, explicit: Option<&str>) -> String {
    match explicit {
        Some(color) => color.to_owned(),
        None => {
            let n = index % 5 + 1;
            format!("var(--chart-{n}, var(--chart-default-{n}))")
        }
    }
}

/// Default chart colors for light and dark mode, used when the theme does not define
/// `--chart-1` to `--chart-5`. To change a chart's colors, define those tokens in
/// `styles.css` rather than editing these.
pub const CHART_VARS: StaticClass = class!(
    "[--chart-default-1:oklch(0.646_0.222_41.116)] dark:[--chart-default-1:oklch(0.488_0.243_264.376)]",
    "[--chart-default-2:oklch(0.6_0.118_184.704)] dark:[--chart-default-2:oklch(0.696_0.17_162.48)]",
    "[--chart-default-3:oklch(0.398_0.07_227.392)] dark:[--chart-default-3:oklch(0.769_0.188_70.08)]",
    "[--chart-default-4:oklch(0.828_0.189_84.429)] dark:[--chart-default-4:oklch(0.627_0.265_303.9)]",
    "[--chart-default-5:oklch(0.769_0.188_70.08)] dark:[--chart-default-5:oklch(0.645_0.246_16.439)]",
);

/// A percentage for an inline style, from a position in the plot's 0 to 100 box.
pub fn percent(value: f64) -> String {
    format!("{}%", num(value))
}

/// The frame every chart sits in: a figure with an accessible name.
///
/// The chart is as wide as its container and has a 16:9 shape by default. Set a
/// different shape with `aspect_ratio: 1.0` or a fixed height with `height: 256`.
///
/// `attrs` are forwarded to the `<div>`. Extra classes are added to its classes.
#[component]
pub async fn chart(
    cx: &Cx,
    /// The chart's accessible name: what it shows, such as "Mana cost distribution".
    #[into]
    label: String,
    /// Heading for the first table column. Defaults to "Category".
    #[into]
    #[default("Category".to_owned())]
    category_header: String,
    /// Row labels for the accessible table, in display order.
    #[default]
    categories: Vec<String>,
    /// Supply one series per column to generate a table for a custom plot.
    #[default]
    series: Vec<ChartSeries>,
    /// Format the numeric cells in the accessible table.
    #[default]
    value_format: ChartFormat,
    /// Set to false when the child supplies its own accessible table.
    #[default(true)]
    accessible_table: bool,
    /// Fixed height in pixels. Zero uses the responsive shape.
    #[default]
    height: u32,
    /// Width divided by height. Zero keeps the default shape.
    #[default]
    aspect_ratio: f64,
    /// Fade in on mount and transition compatible SVG updates unless reduced motion is requested.
    #[default]
    animated: bool,
    /// Extra attributes for the root `<div>` element.
    #[default]
    mut attrs: Attributes,
    /// The plot, axes and legend.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    if height > 0 {
        attrs.insert(cx, "style", format!("height:{height}px;aspect-ratio:auto"));
    } else if aspect_ratio.is_finite() && aspect_ratio > 0. {
        attrs.insert(cx, "style", format!("aspect-ratio:{aspect_ratio}"));
    }
    // Erase the nested view type so deeply composed pages stay within Rust's
    // default trait recursion limit. A live chart may start with zero rows.
    let table = if accessible_table && !series.is_empty() {
        let caption = label.clone();
        Child::new(view! {
            chart_table(
                label: caption,
                category_header: category_header,
                categories: categories,
                series: series,
                value_format: value_format
            )
        })
    } else {
        Child::default()
    };
    Ok(view! {
        <div
            role="figure"
            data-animated=(animated.to_string())
            aria-label=(label)
            class=(class!(
                "relative flex w-full flex-col gap-2 text-xs text-muted-foreground",
                // The default shape has no specificity, so any class in `attrs` beats it.
                "[:where(&)]:aspect-video",
                CHART_VARS,
                attrs.remove("class"),
            ))
            (attrs)
        >
            if animated {
                <style>
                    "@media(prefers-reduced-motion:no-preference){@keyframes tc-plot-in{from{opacity:0}to{opacity:1}}[data-animated=true] [data-chart=plot]{animation:tc-plot-in .45s ease-out both}[data-animated=true] [data-chart=plot] :is(path,rect){transition:d .35s ease,x .35s ease,y .35s ease,width .35s ease,height .35s ease,opacity .2s ease}}"
                </style>
            }
            (child)
            (table)
        </div>
    })
}

/// A chart's data as a table that only assistive technology reads.
///
/// The drawn chart is hidden from screen readers; this is what they get instead. Rows
/// are categories and columns are series. A missing value is an empty cell.
#[component]
pub async fn chart_table(
    cx: &Cx,
    /// The chart's accessible name, repeated as the table's caption.
    #[into]
    label: String,
    /// The heading of the category column, such as "Cost".
    #[into]
    category_header: String,
    /// The category labels, one per row.
    categories: Vec<String>,
    /// Display format for data cells.
    #[default]
    value_format: ChartFormat,
    /// The series, one per column.
    series: Vec<ChartSeries>,
) -> Result<impl View> {
    Ok(view! {
        <table class="sr-only">
            <caption>(label)</caption>
            <thead>
                <tr>
                    <th scope="col">(category_header)</th>
                    for one in &series {
                        <th scope="col">(&one.name)</th>
                    }
                </tr>
            </thead>
            <tbody>
                for (index, category) in categories.iter().enumerate() {
                    <tr>
                        <th scope="row">(category)</th>
                        for one in &series {
                            <td>
                                (one
                                    .values
                                    .get(index)
                                    .filter(|v| v.is_finite())
                                    .map(|v| value_format.display(*v)))
                            </td>
                        }
                    </tr>
                }
            </tbody>
        </table>
    })
}

/// The hover and focus targets of a bar, line or area chart: one strip per category,
/// covering the plot from edge to edge.
///
/// Pointing at a strip, or moving keyboard focus to it, sets `hovered` to its
/// category's index, which shows that category's tooltip. The hovered strip is tinted.
/// Place this inside the plot's positioned box, after the marks. The plot itself should
/// clear `hovered` when the pointer leaves it.
///
/// `hovered` holds whatever the browser last sent, so it is only ever compared with a
/// category's index and never used as one.
#[component]
pub async fn chart_hit_bands(
    cx: &Cx,
    /// The chart's hover state: the index of the hovered category, if any.
    hovered: Signal<Option<usize>>,
    /// The category labels, in order. Each names its strip for assistive technology.
    labels: Vec<String>,
    /// The id of each category's tooltip, which describes its strip.
    tooltip_ids: Vec<String>,
    /// Draw a guide at the selected category.
    #[default]
    crosshair: bool,
    /// Link the focus target to a tooltip.
    #[default(true)]
    tooltip: bool,
    /// Which way the chart's values run.
    #[default]
    orientation: Orientation,
) -> Result<impl View> {
    let vertical = orientation == Orientation::Vertical;
    let step = 100.0 / labels.len().max(1) as f64;

    Ok(view! {
        if crosshair {
            <style>
                "[data-active=true][data-guide=vertical]::after,[data-active=true][data-guide=horizontal]::after{content:attr(data-empty);position:absolute;inset:0;pointer-events:none}[data-guide=vertical]::after{margin-left:50%;border-left:1px dashed currentColor}[data-guide=horizontal]::after{margin-top:50%;border-top:1px dashed currentColor}"
            </style>
        }
        for (index, (label, tip_id)) in labels.into_iter().zip(tooltip_ids).enumerate() {
            let hovered = hovered.clone();
            <div
                data-chart="hit-band"
                data-empty=""
                data-guide=(if !crosshair {
                    "none"
                } else if vertical {
                    "vertical"
                } else {
                    "horizontal"
                })
                role="img"
                tabindex="0"
                aria-label=(label)
                aria-describedby=(tooltip.then_some(tip_id))
                class=(class!(
                    "absolute outline-none data-[active=true]:bg-foreground/5",
                    "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
                    if vertical { "inset-y-0" } else { "inset-x-0" },
                ))
                style=(if vertical {
                    format!(
                        "left:{};width:{}",
                        percent(step * index as f64),
                        percent(step),
                    )
                } else {
                    format!(
                        "top:{};height:{}",
                        percent(step * index as f64),
                        percent(step),
                    )
                })
                :data-active=$(if hovered.get().is_some() {
                    if hovered.get().unwrap() == index { "true" } else { "false" }
                } else {
                    "false"
                })
                @mouseenter=$(|_e| hovered.set(Some(index)))
                @focus=$(|_e| hovered.set(Some(index)))
                @blur=$(|_e| hovered.set(None))
            ></div>
        }
    })
}
