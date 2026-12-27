use crate::components::{sunburst_chart::sunburst_chart, topcoat_graph::TreeNode};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        sunburst_chart(
            label: "Sessions by channel",
            nodes: vec![
                TreeNode::branch(
                    "Web",
                    vec![TreeNode::leaf("Search", 42.), TreeNode::leaf("Direct", 24.)],
                ),
                TreeNode::branch(
                    "App",
                    vec![TreeNode::leaf("iOS", 21.), TreeNode::leaf("Android", 14.)],
                ),
                TreeNode::leaf("Other", 12.),
            ],
            interactive_legend: true,
            show_labels: false
        )
    })
}
