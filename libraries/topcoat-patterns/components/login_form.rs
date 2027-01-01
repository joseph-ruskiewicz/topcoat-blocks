use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::label::label;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// Collect an email and password or request a sign-in link.
#[component]
pub async fn login_form(
    cx: &Cx,
    /// Heading above the fields.
    title: &str,
    /// Ask for email only.
    #[default]
    email_link: bool,
    /// Show a remember-me checkbox.
    #[default]
    remember: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="login-form">
            <form class="tp-stack tp-narrow" method="dialog">
                <small>"Account access"</small>
                <h2>(title)</h2>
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
                if !email_link {
                    label(
                        "Password"
                        input(
                            input_type: InputType::Password,
                            name: "password",
                            required: true,
                            autocomplete: "current-password"
                        )
                    )
                    if remember {
                        <label class="tp-row">
                            <input type="checkbox" name="remember">
                            "Remember me"
                        </label>
                    }
                }
                button(
                    button_type: ButtonType::Submit,
                    variant: ButtonVariant::Primary,
                    attrs: attributes! { class="tp-primary" },
                    (if email_link { "Send sign-in link" } else { "Sign in" })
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
                        if (form.dispatchEvent(new CustomEvent("loginrequest",{bubbles:true,cancelable:true}))) {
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
