use super::select::select;
use super::topcoat_tree::{Node, Tree};
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, component, view},
};
pub type Renderer = for<'a> fn(&'a Cx, &'a Node) -> Child<'a>;
#[component]
pub async fn file_tree(
    cx: &Cx,
    label: String,
    tree: Tree,
    /// Associate node IDs with a change label and optional unified diff.
    #[default]
    changes: &[(u32, &str, &str)],
    #[default] render_icon: Option<Renderer>,
) -> Result<impl View> {
    Ok(view! {
        <section class="ttr">
            <div class="ttr-top">
                <strong>(&label)</strong>
                <button type="button" data-fold="">"Collapse all"</button>
            </div>
            <input
                type="search"
                placeholder="Find files and folders"
                aria-label="Find files and folders"
            >
            <div role="tree" aria-label=(&label) aria-multiselectable="true">
                for n in tree.nodes() {
                    <div
                        role="treeitem"
                        tabindex="-1"
                        draggable="true"
                        data-id=(n.id)
                        data-parent=(n
                            .parent
                            .map(|id| id.to_string())
                            .unwrap_or_default())
                        data-folder=(n.folder.to_string())
                        aria-selected="false"
                    >
                        <span class="ttr-toggle" aria-hidden="true"></span>
                        <input
                            type="checkbox"
                            tabindex="-1"
                            aria-label=(format!("Select {}", n.name))
                        >
                        <span class="ttr-icon" aria-hidden="true">
                            if let Some(render) = render_icon {
                                (render(cx, n))
                            } else {
                                <svg
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="1.7"
                                    stroke-linejoin="round"
                                >
                                    <path
                                        d=(if n.folder {
                                            "M2 6V4h8l3 3h9v13H2z M2 10h20"
                                        } else {
                                            "M5 3h9l5 5v13H5z M14 3v6h5 M8 13h8 M8 17h6"
                                        })
                                    ></path>
                                </svg>
                            }
                        </span>
                        <span class="ttr-name">(&n.name)</span>
                        if let Some(&(_, status, patch)) = changes
                            .iter()
                            .find(|item| item.0 == n.id) {
                            if patch.is_empty() {
                                <span class="ttr-change">(status)</span>
                            } else {
                                <details class="ttr-change">
                                    <summary
                                        aria-label=(format!("{status} · {} · View diff", n.name))
                                    >
                                        (status)
                                    </summary>
                                    <pre tabindex="0">(patch)</pre>
                                </details>
                            }
                        }
                    </div>
                }
            </div>
            <div class="ttr-actions">
                <button type="button" data-rename="">"Rename"</button>
                <button type="button" data-move="">"Move…"</button>
                <span role="status">"Ready"</span>
            </div>
            <dialog aria-label="Move item">
                <form method="dialog">
                    <label>
                        "Move into"
                        select()
                    </label>
                    <button type="button" data-cancel="">"Cancel"</button>
                    <button type="submit">"Move"</button>
                </form>
            </dialog>
        </section>
    })
}
