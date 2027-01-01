use super::button::{ButtonType, ButtonVariant, button};
use super::topcoat_auth::*;
use topcoat::{
    Result,
    context::Cx,
    view::{Child, View, attributes, component, view},
};
#[component]
pub async fn auth_panel(
    cx: &Cx,
    data: Providers,
    /// Heading for this instance.
    #[default("Account")]
    title: &str,
    /// Optional content below the block, outside its interactive region.
    #[default]
    child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="tb-auth">
            <div class="tools" data-preview=(data.preview.to_string())>
                <strong>(title)</strong>
                if data.preview {
                    <span>"Local preview · No real sign-in"</span>
                }
            </div>
            <div class="account">
                <h2>"Welcome back"</h2>
                <div class="providers">
                    for n in data.names {
                        button(
                            button_type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            attrs: attributes! { data-provider=(&n) },
                            "Continue with "
                            (&n)
                        )
                    }
                </div>
                button(
                    button_type: ButtonType::Button,
                    variant: ButtonVariant::Outline,
                    attrs: attributes! { data-logout="" hidden=(true) },
                    "Sign out"
                )
                <output aria-live="polite"></output>
            </div>
        </section>
        (child)
    })
}
