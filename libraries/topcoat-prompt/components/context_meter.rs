use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// A meter showing used and remaining tokens in the context window.
#[component]
pub async fn context_meter(
    cx: &Cx,
    /// Tokens already in the conversation.
    used: u64,
    /// Maximum tokens for this model. Zero means unknown.
    limit: u64,
    /// Display a circular indicator with a focusable breakdown.
    #[default]
    compact: bool,
    /// Warning threshold in percent. Zero disables warnings.
    #[default(90)]
    warn_at: u8,
    /// Optional labels and token counts supplied by the application.
    #[default]
    breakdown: &[(&str, u64)],
    /// Extra attributes for the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    let percent = (u128::from(used) * 100)
        .checked_div(u128::from(limit))
        .unwrap_or(0)
        .min(100);
    let warning = limit > 0 && warn_at > 0 && percent >= u128::from(warn_at.min(100));
    let summary = if limit == 0 {
        format!("{used} tokens used")
    } else {
        format!(
            "{used} of {limit} tokens used · {} left",
            limit.saturating_sub(used)
        )
    };
    Ok(view! {
        <div
            data-slot="context-meter"
            class=(class!(
                "grid w-full gap-1 text-xs tabular-nums text-muted-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            if compact {
                super::hover_card::hover_card(
                    <button
                        type="button"
                        aria-label=(&summary)
                        class="flex w-fit items-center gap-2"
                    >
                        <span
                            class="grid size-8 place-items-center rounded-full"
                            style=(format!(
                                "background:conic-gradient(currentColor {percent}%,var(--muted) 0)",
                            ))
                        >
                            <span class="size-6 rounded-full bg-background"></span>
                        </span>
                        (if limit == 0 {
                            format!("{used} tokens")
                        } else {
                            format!("{percent}%")
                        })
                    </button>
                    super::hover_card::hover_card_content(
                        <p>(&summary)</p>
                        for &(label, count) in breakdown {
                            <p>
                                (label)
                                " · "
                                (count)
                            </p>
                        }
                    )
                )
            } else {
                <label class="grid gap-1">
                    (&summary)
                    if limit > 0 {
                        <meter
                            class="w-full"
                            min="0"
                            max=(limit)
                            value=(used.min(limit))
                        ></meter>
                    }
                </label>
                for &(label, count) in breakdown {
                    <p>
                        (label)
                        " · "
                        (count)
                    </p>
                }
            }
            if warning {
                <span role="status" class="text-destructive">
                    (if used >= limit {
                        "Context limit reached"
                    } else {
                        "Approaching context limit"
                    })
                </span>
            }
        </div>
    })
}
