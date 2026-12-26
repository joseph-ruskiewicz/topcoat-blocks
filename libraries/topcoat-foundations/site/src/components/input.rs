use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, StaticClass, View, class, component, view},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputType {
    Text,
    Email,
    Password,
    Search,
    Tel,
    Url,
    Number,
    Date,
    Time,
    DatetimeLocal,
    Month,
    Week,
    Color,
    File,
    Range,
    Hidden,
    Checkbox,
    Radio,
    Submit,
    Reset,
    Button,
    Image,
}

impl InputType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Password => "password",
            Self::Search => "search",
            Self::Tel => "tel",
            Self::Url => "url",
            Self::Number => "number",
            Self::Date => "date",
            Self::Time => "time",
            Self::DatetimeLocal => "datetime-local",
            Self::Month => "month",
            Self::Week => "week",
            Self::Color => "color",
            Self::File => "file",
            Self::Range => "range",
            Self::Hidden => "hidden",
            Self::Checkbox => "checkbox",
            Self::Radio => "radio",
            Self::Submit => "submit",
            Self::Reset => "reset",
            Self::Button => "button",
            Self::Image => "image",
        }
    }
}

/// Classes for the input's dimensions, border, and interaction states.
const INPUT: StaticClass = class!(
    "h-9 w-full min-w-0 rounded-lg border border-border bg-transparent px-3",
    "text-sm motion-safe:transition-colors outline-hidden",
    "placeholder:text-muted-foreground",
    "file:me-3 file:h-full file:border-0 file:bg-transparent file:text-sm file:font-medium",
    "focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/15",
    "aria-invalid:border-destructive aria-invalid:focus-visible:border-destructive aria-invalid:focus-visible:ring-destructive/15",
    "disabled:pointer-events-none disabled:opacity-50",
);

/// A styled input.
///
/// Use named options for input state and `attrs` for event handlers. Extra classes are added to
/// the input's classes. It fills its container by default. Set `invalid: true` to
/// show the error border and focus ring.
///
/// Use type="password" for a masked input. Put optional actions in an Input Group.
///
/// ```ignore
/// view! {
///     input(input_type: InputType::Email, placeholder: "you@example.com")
/// }
/// ```
#[component]
pub async fn input(
    cx: &Cx,
    #[into]
    #[default]
    input_type: Option<InputType>,
    #[into]
    #[default]
    name: String,
    #[into]
    #[default]
    value: String,
    #[into]
    #[default]
    placeholder: String,
    #[default] disabled: bool,
    #[default] readonly: bool,
    #[default] required: bool,
    #[default] invalid: bool,
    #[into]
    #[default]
    autocomplete: String,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    if let Some(kind) = input_type {
        attrs.insert(cx, "type", kind.as_str());
    }
    if !name.is_empty() {
        attrs.insert(cx, "name", name);
    }
    if !value.is_empty() {
        attrs.insert(cx, "value", value);
    }
    if !placeholder.is_empty() {
        attrs.insert(cx, "placeholder", placeholder);
    }
    if disabled {
        attrs.insert(cx, "disabled", true);
    }
    if readonly {
        attrs.insert(cx, "readonly", true);
    }
    if required {
        attrs.insert(cx, "required", true);
    }
    if invalid {
        attrs.insert(cx, "aria-invalid", "true");
    }
    if !autocomplete.is_empty() {
        attrs.insert(cx, "autocomplete", autocomplete);
    }
    Ok(view! {
        <input class=(class!(INPUT, attrs.remove("class"))) (attrs)>
    })
}
