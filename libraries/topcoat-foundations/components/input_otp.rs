use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, view},
};

/// Allowed ASCII characters for a verification code.
#[derive(Clone, Copy, Default)]
pub enum OtpPattern {
    #[default]
    Digits,
    Letters,
    Alphanumeric,
}

/// One verification field with a box per character and optional visual separators.
#[component]
pub async fn input_otp(
    cx: &Cx,
    label: &str,
    name: &str,
    #[default(6)] digits: u8,
    #[default] group_size: u8,
    #[default("–")] separator: &str,
    #[default] pattern: OtpPattern,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    let digits = digits.clamp(1, 12);
    let (chars, keyboard) = match pattern {
        OtpPattern::Digits => ("0-9", "numeric"),
        OtpPattern::Letters => ("A-Za-z", "text"),
        OtpPattern::Alphanumeric => ("A-Za-z0-9", "text"),
    };
    Ok(view! {
        <span class="tf-otp" dir="ltr">
            <input
                class=(class!("tf-input_otp", attrs.remove("class")))
                type="text"
                inputmode=(keyboard)
                data-otp-chars=(chars)
                autocapitalize="off"
                spellcheck="false"
                dir="ltr"
                autocomplete="one-time-code"
                name=(name)
                aria-label=(label)
                required=(true)
                maxlength=(digits)
                pattern=(format!("[{chars}]{{{digits}}}"))
                (attrs)
            >
            <span class="tf-otp-boxes" aria-hidden="true" hidden=(true)>
                for i in 0..digits {
                    if group_size > 0 && i > 0 && i % group_size == 0 {
                        <i>(separator)</i>
                    }
                    <span></span>
                }
            </span>
        </span>
    })
}
