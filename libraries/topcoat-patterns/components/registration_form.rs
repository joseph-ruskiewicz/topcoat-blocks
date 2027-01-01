use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::label::label;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// Collect account details and check matching passwords before registration.
#[component]
pub async fn registration_form(
    cx: &Cx,
    /// Heading above the fields.
    title: &str,
    /// Require an invitation code.
    #[default]
    invite: bool,
    /// Ask for an organization name.
    #[default]
    organization: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="registration-form">
            <form class="tp-stack tp-narrow" method="dialog">
                <small>"New account"</small>
                <h2>(title)</h2>
                label(
                    "Display name"
                    input(name: "display_name", autocomplete: "name", required: true)
                )
                if organization {
                    label(
                        "Organization"
                        input(
                            name: "organization",
                            required: true,
                            autocomplete: "organization"
                        )
                    )
                }
                if invite {
                    label(
                        "Invitation code"
                        input(
                            name: "invite",
                            required: true,
                            placeholder: "Enter your code"
                        )
                    )
                }
                label(
                    "Email"
                    input(
                        input_type: InputType::Email,
                        name: "email",
                        autocomplete: "email",
                        required: true,
                        placeholder: "you@example.com"
                    )
                )
                label(
                    "Password"
                    input(
                        input_type: InputType::Password,
                        name: "password",
                        required: true,
                        autocomplete: "new-password"
                    )
                )
                label(
                    "Confirm password"
                    input(
                        input_type: InputType::Password,
                        name: "confirmation",
                        required: true,
                        autocomplete: "new-password"
                    )
                )
                button(
                    button_type: ButtonType::Submit,
                    variant: ButtonVariant::Primary,
                    attrs: attributes! { class="tp-primary" },
                    "Create account"
                )
                <output aria-live="polite"></output>
            </form>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    const form = get("form");
                    form.oninput = () => get("output").textContent = "";
                    form.onsubmit = e => {
                        e.preventDefault();
                        const fields = form.elements;
                        if (fields.password.value !== fields.confirmation.value) {
                            get("output").textContent = "Passwords must match.";
                            fields.confirmation.focus();
                            return;
                        }
                        if (form.dispatchEvent(new CustomEvent("registerrequest",{bubbles:true,cancelable:true}))) {
                            get("output").textContent = "Fields validated locally. No information was sent.";
                            form.querySelectorAll('input[type="password"]').forEach(input => input.value = "");
                        }
                    };
                })();
            "#,
                ))
            </script>
        </section>
    })
}
