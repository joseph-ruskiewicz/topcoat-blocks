use crate::components::{
    file_tree::file_tree,
    topcoat_tree::{Node, Tree},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let tree = Tree::new(vec![
        Node::folder(1, None, "src"),
        Node::file(2, Some(1), "main.rs"),
        Node::file(3, Some(1), "config.rs"),
        Node::file(4, None, "old.txt"),
    ])
    .unwrap();
    Ok(view! {
        file_tree(
            label: String::from("Review changes"),
            tree: tree,
            changes: &[
                (2, "Modified", "-let limit = 1;\n+let limit = 3;"),
                (3, "Added", "+pub const PORT: u16 = 4000;"),
                (4, "Deleted", "-Draft"),
            ]
        )
    })
}
