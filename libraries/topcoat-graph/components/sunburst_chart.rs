use super::{
    chart::{ChartFormat, chart, series_color},
    chart_legend::chart_legend,
    chart_tooltip::{Glyph, vector_plot},
    topcoat_graph::{TreeNode, hierarchy::measured, pie::sector},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Partition concentric rings by the contribution of each branch.
#[component]
pub async fn sunburst_chart(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Top-level nodes. Parent values are calculated from positive leaves.
    nodes: Vec<TreeNode>,
    /// Show captions where space allows.
    #[default(true)]
    show_labels: bool,
    /// Stop drawing after this many levels. Zero uses all levels.
    #[default]
    max_depth: usize,
    /// Leave a central hole.
    #[default]
    donut: bool,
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

    let nodes = measured(nodes);
    let items: Vec<_> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.name.clone(), series_color(i, n.color.as_deref())))
        .collect();
    let depth = nodes.iter().map(TreeNode::depth).max().unwrap_or(0);
    let depth = if max_depth == 0 {
        depth
    } else {
        max_depth.min(depth)
    };

    let hole = if donut { 42. } else { 0. };
    let width = (152. - hole) / depth.max(1) as f64;
    let mut work = vec![(
        nodes.as_slice(),
        0.,
        std::f64::consts::TAU,
        0,
        0,
        String::new(),
    )];
    while let Some((siblings, mut start, end, level, parent, prefix)) = work.pop() {
        let total = siblings.iter().map(|n| n.value).sum::<f64>();
        let span = end - start;
        for (j, node) in siblings.iter().enumerate() {
            let next = start + span * (node.value / total);
            let i = if level == 0 { j } else { parent };
            let inner = hole + width * level as f64;
            let mid = (start + next) / 2.;
            let r = inner + width / 2.;
            let title = format!("{prefix}{}", node.name);
            glyphs.push(Glyph {
                path: sector(inner, inner + width, start, next),
                fill: node.color.clone().unwrap_or_else(|| items[i].1.clone()),
                stroke: "var(--background)".into(),
                width: 2.,
                opacity: Some((1. - level as f64 * 0.17).max(0.44)),
                index: i,
                x: 250. + r * mid.sin(),
                y: 160. - r * mid.cos(),
                title: title.clone(),
                detail: value_format.display(node.value),
                caption: if show_labels
                    && (next - start) * r > node.name.chars().count() as f64 * 9.
                    && width > 22.
                {
                    node.name.clone()
                } else {
                    String::new()
                },
            });
            if level + 1 < depth && !node.children.is_empty() {
                work.push((
                    &node.children,
                    start,
                    next,
                    level + 1,
                    i,
                    format!("{title} / "),
                ));
            }
            start = next;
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
