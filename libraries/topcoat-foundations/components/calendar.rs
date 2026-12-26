use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, Child, View, class, component, view},
};

/// How a calendar interprets consecutive date selections.
#[derive(Clone, Copy, Default)]
#[allow(dead_code)]
pub enum CalendarMode {
    #[default]
    Single,
    Multiple,
    Range,
}

/// An inline calendar for a single date, several dates or an inclusive range.
/// Pass ISO dates, separated by commas for lists. The displayed month defaults
/// to the first selected date or today. Weekdays start at Sunday (0).
#[component]
pub async fn calendar(
    cx: &Cx,
    #[default("Calendar")] label: &str,
    #[default] name: &str,
    #[default] month: &str,
    #[default] selected: &str,
    #[default] mode: CalendarMode,
    #[default] min: &str,
    #[default] max: &str,
    #[default] disabled_dates: &str,
    #[default] disable_weekends: bool,
    #[default] disabled: bool,
    #[default] locale: &str,
    #[default] week_start: u8,
    #[default(1)] months: u8,
    #[default] dropdown: bool,
    #[default] show_today: bool,
    #[default] time_zone: &str,
    #[default] mut attrs: Attributes,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    let mode = match mode {
        CalendarMode::Single => "single",
        CalendarMode::Multiple => "multiple",
        CalendarMode::Range => "range",
    };
    Ok(view! {
        <fieldset
            class=(class!("tf-calendar", attrs.remove("class")))
            aria-label=(label) disabled=(disabled)
            data-zone=(time_zone) data-name=(name) data-month=(month) data-selected=(selected)
            data-mode=(mode) data-min=(min) data-max=(max)
            data-excluded=(disabled_dates) data-weekends=(disable_weekends.to_string())
            data-locale=(locale) data-start=(week_start % 7) data-months=(months.clamp(1, 2))
            data-dropdown=(dropdown.to_string()) data-today=(show_today.to_string())
            (attrs)
        >
            <div hidden=(true) data-markers="">(child)</div>
            <div data-presets=""></div>
            <div data-header="">
                <button type="button" data-shift="-1" aria-label="Previous month">"‹"</button>
                <div data-caption="" aria-live="polite"></div>
                <button type="button" data-shift="1" aria-label="Next month">"›"</button>
            </div>
            <div data-months-view=""></div>
            <div data-footer="">
                if show_today { <button type="button" data-current="">"Today"</button> }
                <output aria-live="polite"></output>
                <button type="button" data-clear="">"Clear"</button>
            </div>
            <div data-values="" hidden=(true)></div>
        </fieldset>
    })
}

/// Annotate a date with non-interactive content such as a price or availability dot.
#[component]
pub async fn calendar_day(
    cx: &Cx,
    date: &str,
    label: &str,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! { <span data-day=(date) data-label=(label)>(child)</span> })
}

/// Offsets from today in the calendar time zone. Range mode includes both endpoints.
#[component]
pub async fn calendar_preset(
    cx: &Cx,
    label: &str,
    start: i32,
    #[default] end: Option<i32>,
) -> Result<impl View> {
    Ok(
        view! { <button type="button" data-preset=(start) data-end=(end.unwrap_or(start))>(label)</button> },
    )
}
