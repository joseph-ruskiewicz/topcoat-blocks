use topcoat::view::Child;
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Expandable field names, types, requirements and descriptions.
#[component]
pub async fn schema_display(
    cx: &Cx,
    name: &str,
    /// (field name, data type, required, help text).
    fields: &[(&str, &str, bool, &str)],
    /// Expand the details initially.
    #[default]
    open: bool,
    /// Optional nested fields.
    #[default]
    child: Child<'_>,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    Ok(view! {
        <details
            data-slot="schema-display"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
            open=(open)
        >
            <summary class="cursor-pointer font-medium">
                (name)
                " · "
                (fields.len())
                " fields"
            </summary>
            <dl class="grid gap-3 py-3">
                for &(field, kind, required, help) in fields {
                    <div class="grid gap-1 border-t border-border pt-2">
                        <dt class="flex flex-wrap items-center gap-2 break-all">
                            <code>(field)</code>
                            <span class="text-muted-foreground">(kind)</span>
                            if required {
                                <strong class="text-xs">"Required"</strong>
                            }
                        </dt>
                        <dd class="text-xs text-muted-foreground">(help)</dd>
                    </div>
                }
            </dl>
            (child)
        </details>
    })
}
