# topcoat-graph

[Topcoat Blocks on GitHub](https://github.com/joseph-ruskiewicz/topcoat-blocks)

Build nineteen chart types in Rust. [Topcoat](https://github.com/tokio-rs/topcoat)
renders the SVG, HTML labels and accessible data tables on the server. Add its browser
runtime for tooltips on hover and keyboard focus.

[Website](https://topcoat-blocks.dev/graph) · [Documentation](https://topcoat-blocks.dev/graph/docs/introduction) · [Try the playground](https://topcoat-blocks.dev/graph/docs/bar_chart) · [Browse dashboard examples](https://topcoat-blocks.dev/graph/blocks)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/joseph-ruskiewicz/topcoat-blocks/main/libraries/topcoat-graph/docs/images/season-dark.png">
  <img src="https://raw.githubusercontent.com/joseph-ruskiewicz/topcoat-blocks/main/libraries/topcoat-graph/docs/images/season-light.png" width="920" alt="A 260-game season shown as weekly wins and losses, a donut of deck choices, a win rate line and a bar chart of card costs.">
</picture>

[Copy the dashboard source](https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-graph/site/src/examples/block_season.rs)

**Using Topcoat?** Install the components as Rust source in your app. You can edit the
markup, change the colors and style the charts with your existing theme.

**Drawing your own charts?** The [standalone geometry module](#using-the-geometry-on-its-own)
has zero dependencies. It calculates scales, ticks, stacks, SVG paths and pie slices
without Topcoat or a browser.

[![Topcoat Graph demo](../../docs/screenshots/graph.jpg)](https://topcoat-blocks.dev/graph)

## Install

The CLI groups installed charts under `src/components/chart/`. Import functions, types and layout helpers from `crate::components::chart`. Adding another chart updates the generated `mod.rs` and keeps the existing chart files. Edit individual component files instead of the generated module list.

For an existing project, run `topcoat-blocks update topcoat-graph`. The CLI moves unmodified files and keeps compatibility imports in `src/components.rs`. Save local changes before migrating.

Install [topcoat-blocks-cli](https://crates.io/crates/topcoat-blocks-cli) and run the component command in a themed Topcoat UI app.

```sh
cargo install topcoat-blocks-cli --locked
topcoat-blocks add bar_chart
```

### Distribution, progress and time series

Use `histogram` for frequencies, `box_plot` for quartiles, `bullet_chart` for targets and `waterfall_chart` for signed changes. Pass daily counts to `calendar_heatmap` or trading periods to `candlestick_chart`.

### Interactive charts

Install `chart_controls` for a range brush, drag zoom and synchronized tooltips on category charts. Wrap a single figure in `chart_export` for SVG, PNG and CSV downloads. Use `live_chart` for a rolling series and call `TopcoatGraph.append(element, label, value)` on its wrapper as readings arrive.

For these three components, serve `crate::components::chart::JS` once as a deferred script alongside the Topcoat runtime. Call `TopcoatGraph.mount(document)` after dynamically adding charts.

### A bar chart

In a Topcoat view, plot the number of cards at each mana cost.

```rust
use topcoat::view::view;

use crate::components::chart::{ChartSeries, bar_chart, labels};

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

`label` is the chart's accessible name. `category_header` heads the category column of the
chart's data table. Each `ChartSeries` has a name and one value per category.

### Install or update components

For an existing app without a theme, run `cargo add topcoat --features ui,tailwind` and
`topcoat ui init --theme neutral`. The CLI copies chart geometry into your app.
Install the full chart library with `topcoat-blocks add topcoat-graph`.

Commit your edits before updating. Run `cargo install topcoat-blocks-cli --locked`
to get the latest CLI, then `topcoat-blocks update bar_chart` to refresh the chart.

As with any `topcoat ui` app, the installed `styles.css` is your Tailwind input. Render it
in `build.rs`, with `topcoat` also in `[build-dependencies]` with the `tailwind` feature:

```rust
fn main() {
    topcoat::tailwind::BuildConfig::new()
        .input("styles.css")
        .render()
        .unwrap();
}
```

### Runtime setup for tooltips

Tooltips need the runtime's browser script in the document head and a `RuntimeLayer` on
the router, with the asset bundle that serves the script:

```rust
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDiscoverExt, module_router},
    runtime::RuntimeLayer,
};

fn router() -> Router {
    module_router!()
        .assets(AssetBundle::load().unwrap())
        .discover()
        .layer(RuntimeLayer::new())
        .build()
}
```

```rust
view! {
    <head>
        topcoat::runtime::script()
        <link rel="stylesheet" href=(tailwind::stylesheet!())>
    </head>
}
```

Without the runtime, charts still render in full: marks, axes, labels and the data table.
Only the tooltips and hover highlight are missing.

## Components

| Name | What it is |
| --- | --- |
| `chart` | The frame every chart sits in: a named figure, the `ChartSeries` type, the `labels` helper, color defaults, the hidden data table and the hover targets. Every chart depends on it. |
| `composed_chart` | Pair each series with one Mark in the same order. Show actual sales as bars and targets as a line. Use measures with the same units because all marks share one axis. |
| `scatter_chart` | Use Point::new(x, y) for each observation. Group related points into a ScatterSeries. Enable bubbles and set Point::size to compare a third quantity by area. |
| `radar_chart` | Choose at least three spokes and supply one value per category in clockwise order. Compare profiles using a consistent scale and category order. |
| `radial_bar_chart` | Pass one named value per ring, starting with the outer ring. Set maximum to a shared goal, such as 100 for progress percentages. |
| `funnel_chart` | List the stages in process order. Use conversion to show the share of initial visitors who reached each stage. Choose stepped for constant-width bars. |
| `treemap` | Build groups with TreeNode::branch and terminal values with TreeNode::leaf. Compare rectangle areas for individual values or limit the depth to compare group totals. |
| `sankey` | Supply one source, destination and positive amount per link. Reuse the same name to join flows at a node. Use distinct names for different stages and keep the graph acyclic. |
| `sunburst_chart` | Pass the same TreeNode hierarchy as Treemap. Read from the center outward. Each sector divides its angle among its children according to their totals. |
| `box_plot` | Compare the median and spread of each group. Values beyond the whiskers appear as dots. |
| `bullet_chart` | Compare actual values with targets using bars and target markers. |
| `calendar_heatmap` | Shade one month of daily observations. Pass values starting on day one. |
| `candlestick_chart` | Plot open, high, low and close for each period with `Candle::new`. |
| `histogram` | Bin numeric samples and show counts, percentages or cumulative totals. |
| `waterfall_chart` | Add signed changes to a running balance. Use `None` for a subtotal. |
| `live_chart` | Append readings to a bounded line or area chart. Pause and resume the display. |
| `chart_controls` | Select a category range, zoom or link tooltips across charts. |
| `chart_export` | Download a figure as SVG or PNG, or its selected table rows as CSV. |
| `chart_plot` | Pair each series with `Mark::Bar`, `Mark::Line` or `Mark::Area` on a shared axis. |
| `chart_label` | Position text at a point in the plot’s 0–100 coordinate space. |
| `chart_reference` | Add a target line, shaded interval, event dot or error bar in data units. |
| `chart_axis` | Value axis labels, category axis labels and grid lines. A long category label is cut off with an ellipsis. |
| `chart_legend` | A color swatch and name per series or slice, wrapping onto more lines as needed. |
| `chart_tooltip` | The panel shown for a hovered or focused category: its label, then a swatch, name and value per series. |
| `bar_chart` | Bars, vertical or horizontal, with several series grouped side by side or stacked. Negative values grow down from the zero line. |
| `line_chart` | One or more lines, straight or smooth (`curve`), with optional dots (`dots`). `include_zero` starts the value axis at zero, and `legend` shows a legend. |
| `area_chart` | One or more filled areas, straight or smooth (`curve`), optionally stacked (`stacked`), with `legend`. The value axis always starts at zero. |
| `pie_chart` | A pie from `slices: Vec<PieSlice>`, each made with `PieSlice::new(name, value)`, or a donut with `donut: true` and its center content passed as children. `value_header` names the values in the tooltip and data table. Each slice has its own tooltip. `legend` shows a legend. |

### Charts in a loop

Each chart keeps its hover state in a signal, and Topcoat needs to tell one chart's
state from another's. When a `view!` loop renders a chart per item, key the loop, or the
page fails with an "ambiguous identity" error:

```rust
view! {
    #[key(deck.id)]
    for deck in decks {
        bar_chart(
            label: deck.name.clone(),
            category_header: "Cost",
            categories: labels(["0", "1", "2", "3", "4", "5", "6+"]),
            series: vec![ChartSeries::new("Cards", deck.curve.clone())]
        )
    }
}
```

### Props worth knowing

- `integer_ticks: true` keeps the value axis on whole numbers, for charts that count things.
- `label_every: 5` shows one category label in five, for charts with many categories.
- `orientation: Orientation::Horizontal` draws bars from the left, with categories down the
  side. It suits long labels.
- `mode: BarMode::Stacked` stacks several series on each other instead of grouping them.
- `attrs` sets attributes on the chart's root element. A chart is as wide as its container
  with a 16:9 shape by default. For a fixed height, pass `height: 256`.
  Use `aspect_ratio: 2.0` for a responsive 2:1 frame. A pie chart is square, centered and at
  most 18rem wide. To change its width, pass a different limit, such as `max-w-96`.
- A missing value is `f64::NAN` (any non-finite number). A bar chart leaves a gap, a line
  breaks around it, and the tooltip leaves it out.

`Orientation` and `BarMode` come from `crate::components::chart`.

## Accessibility

Each chart is a figure named by its `label` prop, and its data is in a visually hidden
table, so the numbers are there without sight or hover. Bars, lines and axis labels are
hidden from screen readers. The hover targets, one per category or pie slice, are named
and keyboard-focusable, so Tab moves through them and shows each tooltip. A chart with 30
categories adds 30 tab stops.

Set `value_format` to `ChartFormat::Currency("USD")`, `Decimal(2)`, `Compact`,
`Percent` or `Custom(fn)` to format values across ticks, labels, tooltips and tables.
Percent takes percentage points. For dates, format the category labels before rendering.

## Combining marks

Install `chart_plot` and follow the [mixed chart example](site/src/examples/chart_plot_mixed.rs).
Supply one mark per series. Mixed plots use one vertical value axis. Use series in the
same units. For independent drawings, use the [SVG layer example](site/src/examples/chart_plot_custom.rs).

- `interactive_legend: true` lets readers hide individual series. The axis, stacks and table retain the full dataset.
- `animated: true` fades the plot in and transitions compatible SVG geometry changes. Reduced motion disables those effects.
- `percentage: true` converts nonnegative bar or area values to shares within each category. Negative inputs are skipped.
- `range: true` fills between two area series. Missing values break the band.
- `references` uses the existing value domain. See the [custom scale example](site/src/examples/chart_reference_custom.rs).

## Colors

Series take the colors `--chart-1` to `--chart-5` in turn, and more than five series cycle.
The neutral theme doesn't define these tokens, so the components carry built-in defaults
for light and dark mode. To set your own, add them to `styles.css` under `:root` and
`.dark`. These are the defaults:

```css
:root {
  --chart-1: oklch(0.646 0.222 41.116);
  --chart-2: oklch(0.6 0.118 184.704);
  --chart-3: oklch(0.398 0.07 227.392);
  --chart-4: oklch(0.828 0.189 84.429);
  --chart-5: oklch(0.769 0.188 70.08);
}

.dark {
  --chart-1: oklch(0.488 0.243 264.376);
  --chart-2: oklch(0.696 0.17 162.48);
  --chart-3: oklch(0.769 0.188 70.08);
  --chart-4: oklch(0.627 0.265 303.9);
  --chart-5: oklch(0.645 0.246 16.439);
}
```

To give one series a color of its own, pass any CSS color:

```rust
ChartSeries::new("Cards", [2.0, 5.0, 12.0]).color("var(--primary)")
```

The color goes into a `style` attribute as written. Pass colors your app defines, and
check a color that a user chose before passing it on.

Text, grid lines and the tooltip surface use the theme's existing tokens, such as
`text-muted-foreground`, `border` and `bg-popover`.

## Using the geometry on its own

The geometry layouts work without the components, for drawing charts your own way:

```rust
use crate::components::chart::{BarOptions, bar_layout};

let counts = [2.0, 5.0, 12.0, 9.0, 4.0, 1.0, 0.0];
let options = BarOptions { integer_ticks: true, ..Default::default() };
let layout = bar_layout(counts.len(), &[&counts], &options);

for bar in &layout.bars {
    // bar.series, bar.category, bar.value, and bar.rect.{x, y, width, height}
}
for tick in &layout.ticks {
    // tick.position and tick.label: "0" to "12"
}
```

Every layout is computed in a `0 0 100 100` box, x running right and y running down, so
positions double as percentages. Draw the plot as an SVG with that `viewBox` and
`preserveAspectRatio="none"`, and place labels over it in HTML. A non-finite value means
"no value here". The layouts don't panic or write `NaN` into their output, and an empty
chart still gets an axis. `xy_layout` does the same for line and area charts and
`pie_layout` for pies.

## Development

- [helpers/](helpers/) contains the chart geometry.
- [components/](components/) contains the charts listed in [registry.toml](registry.toml).
- [site/](site/) compiles the shared source files and runs the documentation examples.

Start the demo with `cd site && topcoat dev`. Run `cargo test --locked -p graph-demo`
from the library directory to check the charts, geometry and examples.

### Hosting the docs

[Topcoat Blocks](https://topcoat-blocks.dev/graph) serves the interactive documentation
as a Vercel Rust Function. The [Topcoat Blocks build script](https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/build-vercel.sh)
runs `scripts/build-vercel.sh` in this directory and
packages the Linux binary, asset manifest and static files together.
The Dockerfile and Fly.io configuration serve only redirects for old links.

## License

topcoat-graph is an independent community project. The Topcoat and tokio-rs teams don’t maintain it.

MIT

[Topcoat Blocks skill](../../skills/topcoat-blocks/SKILL.md) · [Library reference](../../skills/topcoat-blocks/references/graph.md) · [Download skill ZIP](https://topcoat-blocks.dev/skills/topcoat-blocks.zip)
