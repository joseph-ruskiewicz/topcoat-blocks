use super::button::{ButtonType, ButtonVariant, button};
use super::input::{InputType, input};
use super::label::label;
use super::select::select;
use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

/// Edit profile details, choose a notification schedule and undo unsaved changes.
#[component]
pub async fn account_settings(
    cx: &Cx,
    /// Display name.
    name: &str,
    /// Account email.
    email: &str,
    /// Notification options, current choice first.
    #[default]
    schedules: &[&str],
    /// Keep the account email fixed.
    #[default]
    email_locked: bool,
) -> Result<impl View> {
    Ok(view! {
        <section class="tp-pattern" data-slot="account-settings">
            <form method="dialog" class="tp-stack">
                <h2>"Account settings"</h2>
                label(
                    "Display name"
                    input(name: "name", value: name, required: true)
                )
                label(
                    "Email"
                    input(
                        input_type: InputType::Email,
                        name: "email",
                        value: email,
                        required: true,
                        attrs: attributes! { readonly=(email_locked) }
                    )
                )
                if !schedules.is_empty() {
                    label(
                        "Notifications"
                        select(
                            name: "schedule".into(),
                            for choice in schedules {
                                <option>(*choice)</option>
                            }
                        )
                    )
                }
                <div class="tp-row">
                    button(
                        button_type: ButtonType::Button,
                        variant: ButtonVariant::Outline,
                        attrs: attributes! { class="tp-btn" },
                        "Reset"
                    )
                    button(
                        button_type: ButtonType::Submit,
                        variant: ButtonVariant::Primary,
                        attrs: attributes! { class="tp-primary" },
                        "Save changes"
                    )
                </div>
                <output aria-live="polite"></output>
            </form>
            <script>
                (topcoat::view::Unescaped::new_unchecked(
                    r#"
                (() => {
                    const root = document.currentScript.parentElement;
                    const get = selector => root.querySelector(selector);
                    const emit = (name,detail) => root.dispatchEvent(new CustomEvent(name,{detail,bubbles:true,cancelable:true}));
                    const form=get("form");
                    let saved=new FormData(form);
                    get("button").onclick=()=>{
                        saved.forEach((v,k)=>form.elements.namedItem(k).value=v);
                        get("output").textContent="Changes discarded.";
                    };
                    form.oninput=()=>get("output").textContent="Unsaved changes";
                    form.onsubmit=e=>{
                        e.preventDefault();
                        const next=new FormData(form);
                        if(emit("settingsrequest",Object.fromEntries(next))){
                            saved=next;
                            get("output").textContent="Saved in this preview.";
                        }
                    };
                })();
            "#,
                ))
            </script>
        </section>
    })
}
