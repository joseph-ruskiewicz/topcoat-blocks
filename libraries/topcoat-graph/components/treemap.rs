use super::{
    chart::{ChartFormat, chart, series_color},
    chart_legend::chart_legend,
    chart_tooltip::{Glyph, vector_plot},
    topcoat_graph::{TreeNode, hierarchy::measured},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Partition a rectangle into weighted groups and leaves.
#[component]
pub async fn treemap(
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
    /// Alternate split direction by depth instead of splitting the longest edge.
    #[default]
    alternate: bool,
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

    let mut work = vec![(nodes.as_slice(), 0., 0., 500., 320., 0, 0, String::new())];
    while let Some((siblings, x, y, w, h, level, parent, prefix)) = work.pop() {
        let mut remaining = siblings.iter().map(|n| n.value).sum::<f64>();
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        for (j, node) in siblings.iter().enumerate() {
            let ratio = if j + 1 == siblings.len() {
                1.
            } else {
                (node.value / remaining).clamp(0., 1.)
            };
            let vertical = if alternate { level % 2 == 0 } else { w >= h };
            let (a, b) = if vertical {
                (w * ratio, h)
            } else {
                (w, h * ratio)
            };
            let i = if level == 0 { j } else { parent };
            let title = format!("{prefix}{}", node.name);
            if level + 1 < depth && !node.children.is_empty() {
                work.push((
                    &node.children,
                    x,
                    y,
                    a,
                    b,
                    level + 1,
                    i,
                    format!("{title} / "),
                ));
            } else {
                let detail = value_format.display(node.value);
                let label = format!("{} · {detail}", node.name);
                let caption = if !show_labels || b < 22. {
                    String::new()
                } else if a > label.chars().count() as f64 * 9. {
                    label
                } else if a > node.name.chars().count() as f64 * 9. {
                    node.name.clone()
                } else {
                    String::new()
                };
                glyphs.push(Glyph {
                    path: format!("M{x},{y}h{a}v{b}h-{}Z", a),
                    fill: node.color.clone().unwrap_or_else(|| items[i].1.clone()),
                    stroke: "var(--background)".into(),
                    width: 3.,
                    index: i,
                    x: x + a / 2.,
                    y: y + b / 2.,
                    title,
                    caption,
                    detail,
                    opacity: Some(1. - (j % 3) as f64 * 0.15),
                });
            }
            if vertical {
                x += a;
                w -= a;
            } else {
                y += b;
                h -= b;
            }
            remaining -= node.value;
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
