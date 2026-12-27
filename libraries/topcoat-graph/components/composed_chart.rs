pub use super::chart_plot::Mark;
use super::{
    chart::{ChartFormat, ChartSeries},
    chart_plot::chart_plot,
    chart_reference::Reference,
    topcoat_graph::Curve,
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Combine different marks on a single category and value scale.
#[component]
pub async fn composed_chart(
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
    /// One mark per series, in order. Unspecified marks use lines.
    marks: Vec<Mark>,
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
    /// Corner radius in SVG plot units.
    #[default]
    radius: f64,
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
    /// Extra attributes for the figure.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        chart_plot(
            label: label,
            category_header: category_header,
            categories: categories,
            series: series,
            marks: marks,
            curve: curve,
            dots: dots,
            include_zero: include_zero,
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
            radius: radius,
            background: background,
            dashed: dashed,
            gradient: gradient,
            dot_size: dot_size,
            attrs: attrs
        )
    })
}
