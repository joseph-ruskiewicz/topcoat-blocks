use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// An isolated preview of an HTTPS page or static HTML.
#[component]
pub async fn web_preview(
    cx: &Cx,
    title: &str,
    /// Trusted HTTPS page. Only used when html is empty.
    #[default]
    url: &str,
    /// Static markup. Remote resources are blocked in this mode.
    #[default]
    html: &str,
    /// Width in pixels. Zero fills the container.
    #[default]
    width: u32,
    /// Frame height in pixels.
    #[default(240)]
    height: u32,
    /// Extra attributes on the outer element.
    #[default]
    mut attrs: Attributes,
) -> Result<impl View> {
    let inline = !html.is_empty();
    let remote = url.starts_with("https://") && !url.chars().any(char::is_whitespace);
    let doc = format!(
        r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'"><style>body{{font:16px system-ui;margin:20px}}</style>{html}"#
    );
    Ok(view! {
        <section
            data-slot="web-preview"
            class=(class!(
                "grid w-full min-w-0 gap-3 rounded-xl border border-border bg-background p-4 text-sm text-foreground",
                attrs.remove("class"),
            ))
            (attrs)
        >
            <div class="flex flex-wrap justify-between gap-2">
                <strong>(title)</strong>
                if !inline && remote {
                    <a
                        class="underline"
                        target="_blank"
                        rel="noopener noreferrer"
                        href=(url)
                    >
                        "Open page"
                    </a>
                }
            </div>
            if inline || remote {
                <iframe
                    title=(title)
                    sandbox=""
                    referrerpolicy="no-referrer"
                    class="mx-auto max-w-full rounded-lg border border-border bg-white"
                    width=(if width == 0 {
                        "100%".to_owned()
                    } else {
                        width.to_string()
                    })
                    height=(height)
                    if inline {
                        srcdoc=(doc)
                    } else {
                        src=(url)
                    }
                ></iframe>
            } else {
                <p role="status">"Supply HTML or an HTTPS address."</p>
            }
        </section>
    })
}
