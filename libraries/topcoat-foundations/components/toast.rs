use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

#[derive(Default, Copy, Clone)]
pub enum ToastKind {
    #[default]
    Info,
    Success,
    Error,
    Loading,
}

/// Show a message from an optional built-in trigger or dispatch a toastshow event.
#[component]
pub async fn toast(
    cx: &Cx,
    #[default] trigger: &str,
    #[default] message: &str,
    #[default] kind: ToastKind,
    #[default] action: &str,
    #[default(5000)] duration_ms: u32,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    let kind = match kind {
        ToastKind::Info => "info",
        ToastKind::Success => "success",
        ToastKind::Error => "error",
        ToastKind::Loading => "loading",
    };
    Ok(view! {
        <div class=(class!("tf-toast", attrs.remove("class")))
            data-duration=(duration_ms) data-kind=(kind) (attrs)>
            if !trigger.is_empty() {
                <button type="button" data-show-toast="">(trigger)</button>
            }
            <div role="status" aria-atomic="true">
                <div hidden=(true)>
                    <span>(message)</span>
                    <button type="button" data-toast-action="" hidden=(action.is_empty())>(action)</button>
                    <button type="button" data-dismiss="" aria-label="Dismiss">"×"</button>
                </div>
            </div>
        </div>
    })
}

/// A normal button targeting a separate toast by ID.
#[component]
pub async fn toast_trigger(cx: &Cx, target: &str, label: &str) -> Result<impl View> {
    Ok(
        view! { <button type="button" data-toast-target=(target) aria-controls=(target)>(label)</button> },
    )
}
