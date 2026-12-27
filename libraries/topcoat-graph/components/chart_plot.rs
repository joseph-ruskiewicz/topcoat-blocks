use super::topcoat_graph::{
    BarMode, BarOptions, Curve, Orientation, XyOptions, bar_layout, fmt::num, path, xy_layout,
};
use topcoat::{
    Result,
    context::Cx,
    runtime::signal,
    view::{Attributes, StaticClass, View, class, component, element_id, view},
};

use super::{
    chart::{ChartFormat, ChartSeries, chart, chart_hit_bands, chart_table, series_color},
    chart_axis::{chart_category_axis, chart_grid, chart_value_axis},
    chart_label::chart_label,
    chart_legend::chart_legend,
    chart_reference::{Reference, chart_reference},
    chart_tooltip::{category_tooltips, chart_tooltip},
};

/// The plot and its two axes: labels in a gutter on the left and a row underneath,
/// each sized by its content, with the plot taking the rest.
const FRAME: StaticClass = class!(
    "grid min-h-0 flex-1 grid-cols-[auto_minmax(0,1fr)] grid-rows-[minmax(0,1fr)_auto]",
    "gap-x-2 gap-y-1.5 py-1.5",
);

/// The mark used to draw one series on the shared value axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bar,
    Line,
    Area,
}

/// Render a shared plot. Bars, lines and areas use the same scale and categories.
#[component]
pub async fn chart_plot(
    cx: &Cx,
    /// The chart's accessible name: what it shows.
    #[into]
    label: String,
    /// The heading for the categories in the chart's data table, such as "Cost".
    #[into]
    category_header: String,
    /// The category labels, in order.
    categories: Vec<String>,
    /// The series to draw. Each has one value per category.
    series: Vec<ChartSeries>,
    /// Mark type for each series. Omitted entries use lines.
    #[default]
    marks: Vec<Mark>,
    /// Direction for bar-only plots.
    #[default]
    orientation: Orientation,
    /// Stack like marks.
    #[default]
    stacked: bool,
    /// Interpolation between points.
    #[default]
    curve: Curve,
    /// Draw point markers.
    #[default]
    dots: bool,
    /// Extend a line domain to zero.
    #[default]
    include_zero: bool,
    /// Keep the value axis on whole numbers, for charts that count things.
    #[default]
    integer_ticks: bool,
    /// Show one category label in this many. See [`chart_category_axis`].
    #[default(1)]
    label_every: usize,
    /// Show each series' name and color under the plot.
    #[default]
    legend: bool,
    /// Fixed height in pixels. Zero uses the responsive shape.
    #[default]
    height: u32,
    /// Width divided by height. Zero keeps the default shape.
    #[default]
    aspect_ratio: f64,
    /// Fade in and transition compatible SVG updates unless reduced motion is requested.
    #[default]
    animated: bool,
    /// Enable hover and keyboard tooltips.
    #[default(true)]
    tooltip: bool,
    /// Provide checkboxes to hide and restore individual series or slices.
    #[default]
    interactive_legend: bool,
    /// Display format for the axis, tooltip, labels and table.
    #[default]
    value_format: ChartFormat,
    /// Show values on the marks.
    #[default]
    show_labels: bool,
    /// Draw grid lines at each value tick.
    #[default(true)]
    grid: bool,
    /// Render dashed grid lines.
    #[default]
    dashed_grid: bool,
    /// Display the numeric axis.
    #[default(true)]
    value_axis: bool,
    /// Display category names.
    #[default(true)]
    category_axis: bool,
    /// Annotations in data coordinates, clipped to the plot.
    #[default]
    references: Vec<Reference>,
    /// Draw a guide through the hovered category.
    #[default]
    crosshair: bool,
    /// Stack positive values as shares of each category total.
    #[default]
    percentage: bool,
    /// Corner radius in SVG plot units.
    #[default]
    radius: f64,
    /// Fraction of the category band left empty between bars.
    #[default(0.2)]
    band_padding: f64,
    /// Draw a muted track behind each bar.
    #[default]
    background: bool,
    /// Use a dashed stroke.
    #[default]
    dashed: bool,
    /// Use a gradient for the line or area.
    #[default]
    gradient: bool,
    /// Dot diameter in pixels.
    #[default(6)]
    dot_size: u32,
    /// Fill between two series instead of down to zero.
    #[default]
    range: bool,
    /// Extra attributes for the figure.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let mut marks = marks;
    marks.resize(series.len(), Mark::Line);
    let only_bars = marks.iter().all(|m| *m == Mark::Bar);
    let orientation = if only_bars {
        orientation
    } else {
        Orientation::Vertical
    };
    let vertical = orientation == Orientation::Vertical;
    let range = range && marks == [Mark::Area, Mark::Area];
    let stacked = !range && (percentage || stacked) && marks.windows(2).all(|m| m[0] == m[1]);
    let mut series = series;
    let mut value_format = value_format;
    if percentage && stacked {
        normalize(&mut series, categories.len());
        value_format = ChartFormat::Percent;
    }
    let values: Vec<_> = series.iter().map(|s| s.values.as_slice()).collect();
    let n = categories.len();
    let bar_indices: Vec<_> = marks
        .iter()
        .enumerate()
        .filter_map(|(i, m)| (*m == Mark::Bar).then_some(i))
        .collect();
    let mut bars = Vec::new();
    let mut shapes = Vec::new();
    let (mut ticks, bands, scale) = if only_bars {
        let layout = bar_layout(
            n,
            &values,
            &BarOptions {
                orientation,
                mode: if stacked {
                    BarMode::Stacked
                } else {
                    BarMode::Grouped
                },
                integer_ticks,
                band_padding,
                ..Default::default()
            },
        );
        bars = layout.bars;
        (layout.ticks, layout.bands, layout.scale)
    } else {
        let layout = xy_layout(
            n,
            &values,
            &XyOptions {
                curve,
                stacked,
                integer_ticks,
                include_zero: include_zero || (!range && marks.iter().any(|m| *m != Mark::Line)),
                ..Default::default()
            },
        );
        shapes = layout.series;
        if range {
            shapes[0].area = path::area(&shapes[0].points, &shapes[1].points, curve);
            shapes[1].area.clear();
        }
        // Mixed plots position bars on the same category centers and numeric scale as lines.
        for (slot, &i) in bar_indices.iter().enumerate() {
            for (j, point) in shapes[i].points.iter().enumerate() {
                if let Some((x, y)) = *point {
                    let w = layout.bands[j].size * 0.8 / bar_indices.len() as f64;
                    bars.push(super::topcoat_graph::Bar {
                        series: i,
                        category: j,
                        value: values[i][j],
                        rect: super::topcoat_graph::Rect {
                            x: x - layout.bands[j].size * 0.4 + w * slot as f64,
                            y: y.min(layout.zero),
                            width: w * 0.95,
                            height: (layout.zero - y).abs(),
                        },
                    });
                }
            }
        }
        (layout.ticks, layout.bands, layout.scale)
    };
    if !matches!(value_format, ChartFormat::Number) {
        for tick in &mut ticks {
            tick.label = value_format.display(tick.value);
        }
    }
    let colors: Vec<_> = series
        .iter()
        .enumerate()
        .map(|(i, s)| series_color(i, s.color.as_deref()))
        .collect();
    let items = series
        .iter()
        .zip(&colors)
        .map(|(s, c)| (s.name.clone(), c.clone()))
        .collect::<Vec<_>>();
    let hovered = signal(cx, || None::<usize>);
    let base = element_id(cx);
    let ids: Vec<_> = (0..n).map(|i| format!("{base}-{i}")).collect();
    let mut tips = if tooltip {
        category_tooltips(&categories, &series, &colors, &bands, orientation)
    } else {
        Vec::new()
    };
    let mut row_indices = Vec::new();
    for (j, tip) in tips.iter_mut().enumerate() {
        let indices: Vec<_> = values
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.get(j).filter(|v| v.is_finite()).map(|_| i))
            .collect();
        for (row, &i) in tip.rows.iter_mut().zip(&indices) {
            row.value = value_format.display(values[i][j]);
        }
        row_indices.push(indices);
    }
    let mut labels = Vec::new();
    if show_labels {
        for b in &bars {
            let r = b.rect;
            labels.push((
                b.series,
                r.x + r.width / 2.,
                r.y + r.height / 2.,
                value_format.display(b.value),
            ));
        }
        for (i, s) in shapes.iter().enumerate() {
            if marks[i] == Mark::Bar {
                continue;
            }
            for (j, p) in s.points.iter().enumerate() {
                if let Some((x, y)) = *p {
                    labels.push((
                        i,
                        x,
                        if y < 9. { y + 7. } else { y - 7. },
                        value_format.display(values[i][j]),
                    ));
                }
            }
        }
    }
    let empty = !values
        .iter()
        .any(|s| s.iter().take(n).any(|v| v.is_finite()));
    Ok(view! {
        chart(
            label: label.clone(),
            height: height,
            aspect_ratio: aspect_ratio,
            animated: animated,
            attrs: attrs,
            <div class=(FRAME)>
                if vertical && value_axis {
                    chart_value_axis(ticks: ticks.clone(), orientation: orientation)
                } else if !vertical && category_axis {
                    chart_category_axis(
                        labels: categories.clone(),
                        bands: bands.clone(),
                        orientation: orientation,
                        label_every: label_every
                    )
                } else {
                    <div></div>
                }
                <div
                    data-chart="plot"
                    class="relative min-h-0"
                    @mouseleave=$(|_e| hovered.set(None))
                >
                    if grid {
                        chart_grid(
                            ticks: ticks.clone(),
                            orientation: orientation,
                            dashed: dashed_grid
                        )
                    }
                    for r in references
                        .iter()
                        .filter(|r| matches!(r, Reference::Area(..))) {
                        chart_reference(
                            reference: r.clone(),
                            scale: scale,
                            bands: &bands,
                            orientation: orientation
                        )
                    }
                    <svg
                        viewBox="0 0 100 100"
                        preserveAspectRatio="none"
                        aria-hidden="true"
                        class="absolute inset-0 size-full overflow-visible"
                    >
                        for (i, shape) in shapes.iter().enumerate() {
                            if gradient {
                                <defs>
                                    <linearGradient
                                        id=(format!("{base}-paint-{i}"))
                                        x1="0%"
                                        x2="0%"
                                        y1="0%"
                                        y2="100%"
                                    >
                                        <stop
                                            offset="0%"
                                            style=(format!("stop-color:{}", colors[i]))
                                        ></stop>
                                        <stop
                                            offset="100%"
                                            style=(format!(
                                                "stop-color:{}",
                                                if marks[i] == Mark::Area {
                                                    colors[i].clone()
                                                } else {
                                                    series_color(i + 1, None)
                                                },
                                            ))
                                            stop-opacity=(if marks[i] == Mark::Area {
                                                "0.06"
                                            } else {
                                                "1"
                                            })
                                        ></stop>
                                    </linearGradient>
                                </defs>
                            }
                            if marks[i] == Mark::Area && !shape.area.is_empty() {
                                chart_area(
                                    d: shape.area.clone(),
                                    color: if gradient {
                                        format!("url(#{base}-paint-{i})")
                                    } else {
                                        colors[i].clone()
                                    },
                                    series: i
                                )
                            }
                        }
                        for b in bars {
                            chart_bar(
                                rect: b.rect,
                                series: b.series,
                                color: colors[b.series].clone(),
                                radius: radius,
                                background: background && (!stacked || b.series == 0),
                                orientation: orientation
                            )
                        }
                        for (i, shape) in shapes.iter().enumerate() {
                            if marks[i] != Mark::Bar && !shape.line.is_empty() {
                                chart_line(
                                    d: shape.line.clone(),
                                    color: if gradient && marks[i] == Mark::Line {
                                        format!("url(#{base}-paint-{i})")
                                    } else {
                                        colors[i].clone()
                                    },
                                    series: i,
                                    dashed: dashed
                                )
                                if dots {
                                    for (x, y) in shape.points.iter().flatten() {
                                        <path
                                            data-chart="dot"
                                            data-series=(format!("s{i}"))
                                            d=(format!("M{x},{y}L{x},{y}"))
                                            fill="none"
                                            stroke-width=(dot_size.to_string())
                                            stroke-linecap="round"
                                            vector-effect="non-scaling-stroke"
                                            style=(format!("stroke:{}", colors[i]))
                                        ></path>
                                    }
                                }
                            }
                        }
                    </svg>
                    for r in references
                        .iter()
                        .filter(|r| !matches!(r, Reference::Area(..))) {
                        chart_reference(
                            reference: r.clone(),
                            scale: scale,
                            bands: &bands,
                            orientation: orientation
                        )
                    }
                    for (i, x, y, text) in labels {
                        chart_label(series: i, x: x, y: y, text: text)
                    }
                    if empty {
                        <span
                            data-chart="empty"
                            class="absolute inset-0 grid place-items-center"
                        >
                            "No data"
                        </span>
                    }
                    if tooltip || crosshair {
                        chart_hit_bands(
                            hovered: hovered.clone(),
                            labels: categories.clone(),
                            tooltip_ids: ids.clone(),
                            orientation: orientation,
                            crosshair: crosshair,
                            tooltip: tooltip
                        )
                    }
                    for (index, (tip, indices)) in tips
                        .into_iter()
                        .zip(row_indices)
                        .enumerate() {
                        chart_tooltip(
                            hovered: hovered.clone(),
                            index: index,
                            id: ids[index].clone(),
                            title: tip.title,
                            rows: tip.rows,
                            series_indices: indices,
                            x: tip.x,
                            y: tip.y,
                            opens_left: tip.opens_left
                        )
                    }
                </div>
                <div></div>
                if vertical && category_axis {
                    chart_category_axis(
                        labels: categories.clone(),
                        bands: bands.clone(),
                        orientation: orientation,
                        label_every: label_every
                    )
                } else if !vertical && value_axis {
                    chart_value_axis(ticks: ticks, orientation: orientation)
                }
            </div>
            if legend || interactive_legend {
                chart_legend(items: items, interactive: interactive_legend)
            }
            chart_table(
                label: label,
                category_header: category_header,
                categories: categories,
                series: series,
                value_format: value_format
            )
        )
    })
}

fn normalize(series: &mut [ChartSeries], count: usize) {
    for j in 0..count {
        let max = series
            .iter()
            .filter_map(|s| s.values.get(j))
            .copied()
            .filter(|n| n.is_finite())
            .fold(0., f64::max);
        let sum = series
            .iter()
            .filter_map(|s| s.values.get(j))
            .filter(|n| n.is_finite() && **n > 0.)
            .map(|n| n / max)
            .sum::<f64>();
        for s in series.iter_mut() {
            if let Some(n) = s.values.get_mut(j) {
                *n = if !n.is_finite() || *n < 0. {
                    f64::NAN
                } else if sum > 0. {
                    *n / max / sum * 100.
                } else {
                    0.
                };
            }
        }
    }
}

/// Draw one rectangle in a plot SVG.
#[component]
pub async fn chart_bar(
    cx: &Cx,
    /// Rectangle returned by bar_layout.
    rect: super::topcoat_graph::Rect,
    /// CSS fill color.
    color: String,
    /// Legend index.
    #[default]
    series: usize,
    /// Corner radius in plot units.
    #[default]
    radius: f64,
    /// Show a track behind the bar.
    #[default]
    background: bool,
    /// Direction of the track.
    #[default]
    orientation: Orientation,
) -> Result<impl View> {
    let vertical = orientation == Orientation::Vertical;
    let r = num(radius.max(0.));
    Ok(view! {
        if background {
            <rect
                x=(num(if vertical { rect.x } else { 0. }))
                y=(num(if vertical { 0. } else { rect.y }))
                width=(num(if vertical { rect.width } else { 100. }))
                height=(num(if vertical { 100. } else { rect.height }))
                rx=(&r)
                class="fill-muted"
            ></rect>
        }
        <rect
            x=(num(rect.x))
            y=(num(rect.y))
            width=(num(rect.width))
            height=(num(rect.height))
            rx=(r)
            data-series=(format!("s{series}"))
            style=(format!("fill:{color}"))
        ></rect>
    })
}

/// Draw a stroke from an SVG path.
#[component]
pub async fn chart_line(
    cx: &Cx,
    /// Path from the shared layout.
    d: String,
    /// CSS stroke color.
    color: String,
    /// Legend index.
    #[default]
    series: usize,
    /// Draw dashes instead of a continuous stroke.
    #[default]
    dashed: bool,
) -> Result<impl View> {
    Ok(
        view! {
            <path
                data-chart="line"
                d=(d)
                data-series=(format!("s{series}"))
                fill="none"
                stroke-width="2"
                stroke-linejoin="round"
                stroke-linecap="round"
                vector-effect="non-scaling-stroke"
                style=(format!(
                    "stroke:{color};stroke-dasharray:{}",
                    if dashed { "6 4" } else { "none" },
                ))
            ></path>
        },
    )
}

/// Draw the filled region of a series in an SVG.
#[component]
pub async fn chart_area(
    cx: &Cx,
    /// Closed area path from the layout.
    d: String,
    /// CSS fill color.
    color: String,
    /// Legend index.
    #[default]
    series: usize,
) -> Result<impl View> {
    Ok(
        view! {
            <path
                data-chart="area"
                d=(d)
                data-series=(format!("s{series}"))
                fill-opacity="0.25"
                style=(format!("fill:{color}"))
            ></path>
        },
    )
}
