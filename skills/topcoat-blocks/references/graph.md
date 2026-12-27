---
description: Build or debug nineteen chart types with accessible data tables in Rust apps using topcoat-graph and Topcoat.
---

# topcoat-graph

Use bars for categories, lines for trends, areas for magnitude over time and pie slices for parts of a whole. Match each series to category order. Install a chart by its registry name. Use `composed_chart` for mixed marks, `scatter_chart` for numeric pairs or bubbles, `radar_chart` for profiles, `radial_bar_chart` for independent goals and `funnel_chart` for ordered stages. Share `topcoat_graph::TreeNode` between `treemap` and `sunburst_chart`. Pass directed acyclic links to `sankey`. Use the Topcoat runtime for focus and hover tooltips.

## Add the component

```sh
topcoat-blocks add bar_chart
```

### Distribution, progress and time series

Use `histogram` for frequencies, `box_plot` for quartiles, `bullet_chart` for targets and `waterfall_chart` for signed changes. Pass daily counts to `calendar_heatmap` or trading periods to `candlestick_chart`.

### Interactive charts

Install `chart_controls` for a range brush, drag zoom and synchronized tooltips on category charts. Wrap a single figure in `chart_export` for SVG, PNG and CSV downloads. Use `live_chart` for a rolling series and call `TopcoatGraph.append(element, label, value)` on its wrapper as readings arrive.

For these three components, serve `crate::components::topcoat_graph::JS` once as a deferred script alongside the Topcoat runtime. Call `TopcoatGraph.mount(document)` after dynamically adding charts.

## Page example

```rust
use topcoat::view::view;

use crate::components::{
    bar_chart::bar_chart,
    chart::{ChartSeries, labels},
};

view! {
    bar_chart(
        label: "Mana cost distribution",
        category_header: "Cost",
        categories: labels(["0", "1", "2", "3", "4", "5", "6+"]),
        series: vec![ChartSeries::new("Cards", [2.0, 5.0, 12.0, 9.0, 4.0, 1.0, 0.0])],
        integer_ticks: true
    )
}
```

## Check the integration

Compare plotted values with the accessible table. Check label, category_header, keyboard tooltips and theme contrast. For custom SVG, use the installed geometry helpers in `crate::components::topcoat_graph`.

[Documentation and demo](https://topcoat-blocks.dev/graph) · [Source](https://github.com/joseph-ruskiewicz/topcoat-blocks/tree/main/libraries/topcoat-graph)
