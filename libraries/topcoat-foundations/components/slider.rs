use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, class, component, element_id, view},
};

/// A range input with a live value and optional numeric labels.
#[component]
pub async fn slider(
    cx: &Cx,
    label: &str,
    name: &str,
    value: i32,
    #[default] vertical: bool,
    #[default] disabled: bool,
    #[default(0)] min: i32,
    #[default(100)] max: i32,
    #[default(1)] step: u32,
    /// Display a numeric scale below the track.
    #[default]
    show_labels: bool,
    /// Distance between labels. Omit or pass zero to use the input step.
    #[into]
    #[default]
    label_step: Option<u32>,
    #[default] mut attrs: Attributes,
) -> Result<impl View> {
    let max = max.max(min);
    let step = step.max(1);
    let interval = label_step.filter(|&n| n > 0).unwrap_or(step);
    if attrs.get("id").is_none() {
        attrs.insert(cx, "id", element_id(cx));
    }
    let id = attrs.get("id").cloned();
    Ok(view! {
        <div class="tf-slider" data-vertical=(vertical.to_string())>
            <label for=(id.clone())>(label)</label>
            <output for=(id)>(value.clamp(min, max))</output>
            <input
                type="range"
                disabled=(disabled.then_some(true)) name=(name)
                min=(min)
                max=(max)
                step=(step)
                value=(value)
                class=(class!("tf-range", attrs.remove("class")))
                (attrs)
            >
            if show_labels {
                <span class="tf-slider-labels" aria-hidden="true">
                    for (tick, percent) in scale_labels(min, max, interval) {
                        <span style=(format!("inset-inline-start:{percent}%"))>(tick)</span>
                    }
                </span>
            }
        </div>
    })
}

// Use the real track position even when the last interval is incomplete.
// Widen before subtracting and bound the work for very large integer ranges.
fn scale_labels(min: i32, max: i32, interval: u32) -> impl Iterator<Item = (i64, f64)> {
    let span = i64::from(max) - i64::from(min);
    let interval = i64::from(interval);
    let count = span / interval;
    let stride = ((count + 99) / 100).max(1);
    (0..=count / stride).map(move |i| {
        let offset = i * stride * interval;
        let percent = if span == 0 {
            50.0
        } else {
            100.0 * offset as f64 / span as f64
        };
        (i64::from(min) + offset, percent)
    })
}

/// Two ordered native inputs on a single track. Each endpoint submits independently.
#[component]
pub async fn range_slider(
    cx: &Cx,
    label: &str,
    names: (&str, &str),
    values: (i32, i32),
    #[default(0)] min: i32,
    #[default(100)] max: i32,
    #[default(1)] step: u32,
    #[default] vertical: bool,
    #[default] disabled: bool,
    #[default] attrs: Attributes,
) -> Result<impl View> {
    let max = max.max(min);
    let lo = values.0.min(values.1).clamp(min, max);
    let hi = values.0.max(values.1).clamp(min, max);
    Ok(view! {
        <fieldset class="tf-slider tf-range-pair" data-vertical=(vertical.to_string()) disabled=(disabled) (attrs)>
            <legend>(label)</legend>
            <output>(format!("{lo} – {hi}"))</output>
            <div data-track="">
                <input type="range" aria-label=(format!("{label} minimum")) name=(names.0) min=(min) max=(max) step=(step.max(1)) value=(lo)>
                <input type="range" aria-label=(format!("{label} maximum")) name=(names.1) min=(min) max=(max) step=(step.max(1)) value=(hi)>
            </div>
        </fieldset>
    })
}
