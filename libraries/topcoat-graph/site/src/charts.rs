//! Mirror the CLI chart module with paths into the editable registry.
#![allow(unused_imports)]

#[path = "../../components/area_chart.rs"]
pub mod area_chart;

#[path = "../../components/bar_chart.rs"]
pub mod bar_chart;

#[path = "../../components/chart.rs"]
pub mod chart;

#[path = "../../components/chart_axis.rs"]
pub mod chart_axis;

#[path = "../../components/chart_legend.rs"]
pub mod chart_legend;

#[path = "../../components/chart_tooltip.rs"]
pub mod chart_tooltip;

#[path = "../../components/line_chart.rs"]
pub mod line_chart;

#[path = "../../components/pie_chart.rs"]
pub mod pie_chart;

#[allow(dead_code, unused_imports)]
#[path = "../../helpers/mod.rs"]
pub mod topcoat_graph;

#[path = "../../components/chart_label.rs"]
pub mod chart_label;

#[path = "../../components/chart_plot.rs"]
pub mod chart_plot;

#[path = "../../components/chart_reference.rs"]
pub mod chart_reference;

#[path = "../../components/composed_chart.rs"]
pub mod composed_chart;

#[path = "../../components/funnel_chart.rs"]
pub mod funnel_chart;

#[path = "../../components/radar_chart.rs"]
pub mod radar_chart;

#[path = "../../components/radial_bar_chart.rs"]
pub mod radial_bar_chart;

#[path = "../../components/sankey.rs"]
pub mod sankey;

#[path = "../../components/scatter_chart.rs"]
pub mod scatter_chart;

#[path = "../../components/sunburst_chart.rs"]
pub mod sunburst_chart;

#[path = "../../components/treemap.rs"]
pub mod treemap;

#[path = "../../components/box_plot.rs"]
pub mod box_plot;

#[path = "../../components/bullet_chart.rs"]
pub mod bullet_chart;

#[path = "../../components/calendar_heatmap.rs"]
pub mod calendar_heatmap;

#[path = "../../components/candlestick_chart.rs"]
pub mod candlestick_chart;

#[path = "../../components/histogram.rs"]
pub mod histogram;

#[path = "../../components/live_chart.rs"]
pub mod live_chart;

#[path = "../../components/waterfall_chart.rs"]
pub mod waterfall_chart;

#[path = "../../components/chart_controls.rs"]
pub mod chart_controls;

#[path = "../../components/chart_export.rs"]
pub mod chart_export;
