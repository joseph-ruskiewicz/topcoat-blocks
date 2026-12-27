use topcoat::{
    Result,
    context::Cx,
    runtime::Signal,
    view::{Child, View, class, component, view},
};

use super::topcoat_graph::{Band, Orientation, fmt::value};

use super::chart::{ChartSeries, percent};

/// One line of a tooltip: a series' color, name and value.
#[derive(Clone, Debug)]
pub struct TooltipRow {
    /// The series' name.
    pub name: String,
    /// The value, already formatted for display.
    pub value: String,
    /// The series' CSS color, for the swatch.
    pub color: String,
}

/// One category's tooltip: what it says and where it goes.
#[derive(Clone, Debug)]
pub struct CategoryTooltip {
    /// The heading: the category's label.
    pub title: String,
    /// One row per series that has a value in the category.
    pub rows: Vec<TooltipRow>,
    /// The anchor's horizontal position in the plot, from 0 to 100.
    pub x: f64,
    /// The anchor's vertical position in the plot, from 0 to 100.
    pub y: f64,
    /// Whether the panel opens to the left of its anchor.
    pub opens_left: bool,
}

/// Builds the tooltip for each category of a bar, line or area chart.
///
/// A tooltip lists every series that has a value in its category, under the category's
/// label. In a vertical chart it is anchored to the edge of the category's band and
/// opens toward whichever side has more room. A lone category uses the plot center
/// because its band can span the entire plot.
pub fn category_tooltips(
    categories: &[String],
    series: &[ChartSeries],
    colors: &[String],
    bands: &[Band],
    orientation: Orientation,
) -> Vec<CategoryTooltip> {
    categories
        .iter()
        .zip(bands)
        .enumerate()
        .map(|(category, (title, band))| {
            let rows = series
                .iter()
                .zip(colors)
                .filter_map(|(one, color)| {
                    let number = one.values.get(category).filter(|v| v.is_finite())?;
                    Some(TooltipRow {
                        name: one.name.clone(),
                        value: value(*number),
                        color: color.clone(),
                    })
                })
                .collect();
            let opens_left = orientation == Orientation::Vertical && band.center > 50.0;
            let (x, y) = match orientation {
                Orientation::Vertical if bands.len() == 1 => (50.0, 50.0),
                Orientation::Vertical if opens_left => (band.start, 50.0),
                Orientation::Vertical => (band.start + band.size, 50.0),
                Orientation::Horizontal => (50.0, band.center),
            };
            CategoryTooltip {
                title: title.clone(),
                rows,
                x,
                y,
                opens_left,
            }
        })
        .collect()
}

/// The panel that shows one category's values while it is hovered or focused.
///
/// A chart renders one of these per category, all hidden. The browser shows the one
/// whose `index` matches `hovered`. Place it inside the plot's positioned box: `x` and
/// `y` are percentages of that box. The panel opens to the right of its anchor, or to
/// the left with `opens_left`; pick the side with more room so it stays inside.
#[component]
pub async fn chart_tooltip(
    cx: &Cx,
    /// The chart's hover state: the index of the hovered category, if any.
    hovered: Signal<Option<usize>>,
    /// The index of the category this tooltip describes.
    index: usize,
    /// The element id, which the category's hover target points to with
    /// `aria-describedby`.
    #[into]
    id: String,
    /// The tooltip's heading: the category's label.
    #[into]
    title: String,
    /// One row per series that has a value in this category.
    rows: Vec<TooltipRow>,
    /// Original series indices when some rows are missing.
    #[default]
    series_indices: Vec<usize>,
    /// The anchor's horizontal position in the plot, from 0 to 100.
    x: f64,
    /// The anchor's vertical position in the plot, from 0 to 100.
    y: f64,
    /// Open to the left of the anchor instead of the right.
    #[default]
    opens_left: bool,
    /// Optional content below the values.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    // Reserve the half-rem gap and wrap long text within the remaining plot width.
    let room = if opens_left { x } else { 100.0 - x };
    Ok(view! {
        <div
            role="tooltip"
            data-chart="tooltip"
            id=(id)
            class=(class!(
                "pointer-events-none absolute z-10 flex -translate-y-1/2 flex-col gap-1",
                "rounded-md border border-border bg-popover px-2.5 py-1.5 w-max whitespace-normal [overflow-wrap:anywhere]",
                "text-popover-foreground shadow-sm",
                if opens_left { "mr-2 -translate-x-full -ml-2" } else { "ml-2" },
            ))
            style=(format!(
                "left:{};top:{};max-width:calc({} - 0.5rem)",
                percent(x),
                percent(y),
                percent(room),
            ))
            :hidden=$(if hovered.get().is_some() {
                hovered.get().unwrap() != index
            } else {
                true
            })
        >
            <div class="font-medium">(title)</div>
            for (i, row) in rows.into_iter().enumerate() {
                <div
                    data-chart="tooltip-row"
                    data-series=(format!("s{}", series_indices.get(i).unwrap_or(&i)))
                    class="flex flex-wrap items-center gap-2"
                >
                    <span
                        class="size-2 shrink-0 rounded-[2px]"
                        style=(format!("background:{}", row.color))
                    ></span>
                    <span class="min-w-0 text-muted-foreground">(row.name)</span>
                    <span class="ml-auto min-w-0 font-medium tabular-nums">
                        (row.value)
                    </span>
                </div>
            }
            (child)
        </div>
    })
}

// Vector plots share one coordinate system, focus model, tooltip and data table.
// Static paths (grid, tracks and connectors) have no title and skip tab order.
#[derive(Default)]
pub(crate) struct Glyph {
    pub path: String,
    pub fill: String,
    pub stroke: String,
    pub width: f64,
    pub opacity: Option<f64>,
    pub index: usize,
    pub title: String,
    pub detail: String,
    pub x: f64,
    pub y: f64,
    pub caption: String,
}

impl Glyph {
    pub fn line(path: String, color: &str, width: f64) -> Self {
        Self {
            index: usize::MAX,
            path,
            stroke: color.into(),
            width,
            ..Self::default()
        }
    }
    pub fn text(x: f64, y: f64, caption: String) -> Self {
        Self {
            index: usize::MAX,
            x,
            y,
            caption,
            ..Self::default()
        }
    }
}

pub(crate) fn circle(x: f64, y: f64, r: f64) -> String {
    format!(
        "M{},{}a{r},{r} 0 1 0 {},0a{r},{r} 0 1 0 {},0Z",
        x - r,
        y,
        2. * r,
        -2. * r
    )
}

#[component]
pub(crate) async fn vector_plot(
    cx: &Cx,
    label: String,
    glyphs: Vec<Glyph>,
    tooltip: bool,
    empty: String,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    let hovered = topcoat::runtime::signal(cx, || None::<usize>);
    let id = topcoat::view::element_id(cx);
    let has_data = glyphs.iter().any(|g| !g.title.is_empty());
    Ok(view! {
        <div
            data-chart="plot"
            class="relative min-h-0 flex-1"
            @mouseleave=$(|_e| hovered.set(None))
        >
            if has_data {
                <svg
                    viewBox="0 0 500 320"
                    class="absolute inset-0 size-full"
                    aria-label=(&label)
                >
                    for (i, g) in glyphs.iter().enumerate() {
                        if !g.path.is_empty() {
                            if g.title.is_empty() {
                                <path
                                    aria-hidden="true"
                                    data-series=(format!("s{}", g.index))
                                    d=(&g.path)
                                    fill=(if g.fill.is_empty() { "none" } else { &g.fill })
                                    stroke=(if g.stroke.is_empty() {
                                        "none"
                                    } else {
                                        &g.stroke
                                    })
                                    stroke-width=(g.width.to_string())
                                    stroke-linejoin="round"
                                    opacity=(g.opacity.unwrap_or(1.).to_string())
                                ></path>
                            } else {
                                let hovered = hovered.clone();
                                <path
                                    data-chart="mark"
                                    data-series=(format!("s{}", g.index))
                                    d=(&g.path)
                                    fill=(if g.fill.is_empty() { "none" } else { &g.fill })
                                    stroke=(if g.stroke.is_empty() {
                                        "none"
                                    } else {
                                        &g.stroke
                                    })
                                    stroke-width=(g.width.to_string())
                                    stroke-linejoin="round"
                                    fill-rule="evenodd"
                                    opacity=(g.opacity.unwrap_or(1.).to_string())
                                    role="img"
                                    tabindex="0"
                                    aria-label=(format!("{}, {}", g.title, g.detail))
                                    aria-describedby=(tooltip.then(|| format!("{id}-{i}")))
                                    class="outline-none hover:brightness-90 focus-visible:stroke-foreground focus-visible:stroke-[3]"
                                    @mouseenter=$(|_e| hovered.set(Some(i)))
                                    @focus=$(|_e| hovered.set(Some(i)))
                                    @blur=$(|_e| hovered.set(None))
                                    @click=$(|_e| hovered.set(Some(i)))
                                ></path>
                            }
                        }
                    }
                    for g in &glyphs {
                        if !g.caption.is_empty() {
                            // Keep small labels readable across the boundaries of adjacent fills.
                            if !g.title.is_empty() {
                                let width = (g.caption.chars().count() as f64 * 8.1 + 13.).min(
                                    490.,
                                );
                                <rect
                                    aria-hidden="true"
                                    class="pointer-events-none"
                                    data-series=(format!("s{}", g.index))
                                    x=((g.x - width / 2.).to_string())
                                    y=((g.y - 11.).to_string())
                                    width=(width.to_string())
                                    height="22"
                                    rx="5"
                                    fill="var(--background, white)"
                                    opacity="0.92"
                                ></rect>
                            }
                            <text
                                x=(g.x.to_string())
                                y=(g.y.to_string())
                                aria-hidden="true"
                                data-series=(format!("s{}", g.index))
                                class="pointer-events-none"
                                fill="var(--foreground)"
                                font-weight="500"
                                font-size="15"
                                text-anchor="middle"
                                dominant-baseline="middle"
                            >
                                (&g.caption)
                            </text>
                        }
                    }
                </svg>
                if tooltip {
                    for (i, g) in glyphs
                        .iter()
                        .enumerate()
                        .filter(|(_, g)| !g.title.is_empty()) {
                        chart_tooltip(
                            hovered: hovered.clone(),
                            index: i,
                            id: format!("{id}-{i}"),
                            title: g.title.clone(),
                            rows: vec![],
                            x: g.x / 5.,
                            y: (g.y / 3.2).clamp(18., 82.),
                            opens_left: g.x > 250.,
                            <span class="tabular-nums">(&g.detail)</span>
                        )
                    }
                }
            } else {
                <p data-chart="empty" class="absolute inset-0 grid place-items-center">
                    (empty)
                </p>
            }
        </div>
        if has_data {
            (child)
            <table class="sr-only">
                <caption>(&label)</caption>
                <thead>
                    <tr>
                        <th scope="col">"Item"</th>
                        <th scope="col">"Value"</th>
                    </tr>
                </thead>
                <tbody>
                    for g in glyphs.iter().filter(|g| !g.title.is_empty()) {
                        <tr>
                            <th scope="row">(&g.title)</th>
                            <td>(&g.detail)</td>
                        </tr>
                    }
                </tbody>
            </table>
        }
    })
}

/// A shared numeric axis for vertical plots in the 500 by 320 drawing area.
pub(crate) fn numeric_axis(
    glyphs: &mut Vec<Glyph>,
    lo: f64,
    hi: f64,
    format: super::chart::ChartFormat,
    grid: bool,
) -> super::topcoat_graph::scale::Linear {
    let ticks = super::topcoat_graph::ticks::nice(lo, hi, 5, false);
    let scale = super::topcoat_graph::scale::Linear::new(ticks.domain(), (275., 25.));
    for n in ticks.values {
        let y = scale.map(n);
        if grid || n == 0. {
            glyphs.push(Glyph::line(
                format!("M76,{y}H496"),
                "var(--border)",
                if n == 0. { 2. } else { 1. },
            ));
        }
        glyphs.push(Glyph::text(37., y, format.display(n)));
    }
    scale
}
