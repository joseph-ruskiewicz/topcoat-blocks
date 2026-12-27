use super::{
    chart::{ChartFormat, ChartSeries},
    chart_plot::{Mark, chart_plot},
    chart_reference::Reference,
    topcoat_graph::{BarMode, Orientation},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// A bar chart: one bar per category, or several for several series.
///
/// The chart is drawn on the server and reads fine with no script. With the Topcoat
/// runtime on the page, pointing at a category or tabbing to it shows its values in a
/// tooltip. It fills its container's width; see [`chart`] for changing its shape.
///
/// ```ignore
/// view! {
///     bar_chart(
///         label: "Mana cost distribution",
///         category_header: "Cost",
///         categories: labels(["0", "1", "2", "3", "4", "5", "6+"]),
///         series: vec![ChartSeries::new("Cards", [2.0, 5.0, 12.0, 9.0, 4.0, 1.0, 0.0])],
///         integer_ticks: true,
///     )
/// }
/// ```
///
/// In a `view!` loop that renders one chart per item, put `#[key(...)]` on the loop:
/// each chart keeps its hover state in a signal and needs its own identity.
///
/// `attrs` are forwarded to the chart's root `<div>`. Extra classes are added to its
/// classes.
#[component]
pub async fn bar_chart(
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
    /// Bars growing up from the bottom, or rightward from the left.
    #[default]
    orientation: Orientation,
    /// Several series side by side, or stacked on each other.
    #[default]
    mode: BarMode,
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
    /// Extra attributes for the chart's root `<div>` element.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        chart_plot(
            marks: vec![Mark::Bar; series.len()],
            label: label,
            category_header: category_header,
            categories: categories,
            series: series,
            orientation: orientation,
            integer_ticks: integer_ticks,
            label_every: label_every,
            legend: legend,
            height: height,
            aspect_ratio: aspect_ratio,
            animated: animated,
            tooltip: tooltip,
            interactive_legend: interactive_legend,
            value_format: value_format,
            show_labels: show_labels,
            grid: grid,
            dashed_grid: dashed_grid,
            value_axis: value_axis,
            category_axis: category_axis,
            references: references,
            crosshair: crosshair,
            percentage: percentage,
            radius: radius,
            band_padding: band_padding,
            background: background,
            attrs: attrs,
            stacked: mode == BarMode::Stacked
        )
    })
}
