use super::{
    chart::{ChartFormat, chart, series_color},
    chart_tooltip::{Glyph, vector_plot},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

fn calendar(year: u32, month: u32, sunday: bool) -> Option<(usize, usize)> {
    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let months = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let prior = (year - 1) as usize;
    let first = prior * 365 + prior / 4 - prior / 100
        + prior / 400
        + months[..month as usize - 1].iter().sum::<usize>();
    Some((
        (first + usize::from(sunday)) % 7,
        months[month as usize - 1],
    ))
}

/// Display one calendar month of daily activity.
#[component]
pub async fn calendar_heatmap(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Gregorian year between 1 and 9999.
    year: u32,
    /// Calendar month from 1 through 12.
    month: u32,
    /// Daily counts beginning with day one. Missing entries remain blank.
    values: Vec<f64>,
    /// Start each row with Sunday instead of Monday.
    #[default]
    sunday_first: bool,
    /// Show the day number in each cell.
    #[default(true)]
    show_days: bool,
    /// Minimum high end of the intensity scale.
    #[default]
    maximum: f64,
    /// CSS color used for recorded days.
    #[into]
    #[default]
    color: String,
    /// Numeric formatting for captions, tooltips and the accessible table.
    #[default]
    value_format: ChartFormat,
    /// Chart height in pixels. Zero uses the aspect ratio.
    #[default]
    height: u32,
    /// Responsive width divided by height.
    #[default(1.5625)]
    aspect_ratio: f64,
    /// Animate the plot when motion is allowed.
    #[default]
    animated: bool,
    /// Reveal details on hover, tap or keyboard focus.
    #[default(true)]
    tooltip: bool,
    /// Attributes on the figure.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let mut glyphs = Vec::new();
    let empty = String::from("No data");

    let mut empty = empty;
    if let Some((offset, days)) = calendar(year, month, sunday_first) {
        let limit = values
            .iter()
            .take(days)
            .copied()
            .filter(|v| v.is_finite())
            .fold(
                if maximum.is_finite() {
                    maximum.max(0.)
                } else {
                    0.
                },
                f64::max,
            );
        let names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        for i in 0..7 {
            glyphs.push(Glyph::text(
                40. + i as f64 * 70.,
                16.,
                names[(i + if sunday_first { 6 } else { 0 }) % 7].into(),
            ));
        }
        let h = 280. / (offset + days).div_ceil(7) as f64;
        for day in 0..days {
            let slot = day + offset;
            let x = 40. + (slot % 7) as f64 * 70.;
            let y = 34. + ((slot / 7) as f64 + 0.5) * h;
            let v = values
                .get(day)
                .copied()
                .filter(|n| n.is_finite() && *n >= 0.);
            let fill = if v.is_some() {
                series_color(0, (!color.is_empty()).then_some(&color))
            } else {
                "currentColor".into()
            };
            let shade = match v {
                Some(n) if limit > 0. => 0.14 + 0.86 * n / limit,
                Some(_) => 0.14,
                None => 0.06,
            };
            let mut cell = Glyph {
                path: format!("M{},{}h64v{}h-64Z", x - 32., y - h / 2. + 3., h - 6.),
                fill,
                x,
                y,
                opacity: Some(shade),
                ..Glyph::default()
            };
            if let Some(n) = v {
                cell.title = format!("{year:04}-{month:02}-{:02}", day + 1);
                cell.detail = value_format.display(n);
            }
            glyphs.push(cell);
            if show_days {
                glyphs.push(Glyph::text(x, y, (day + 1).to_string()));
            }
        }
    } else {
        empty = "Invalid year or month".into();
    }

    Ok(view! {
        chart(
            label: label.clone(),
            height: height,
            aspect_ratio: aspect_ratio,
            animated: animated,
            attrs: attrs,
            vector_plot(label: label, glyphs: glyphs, tooltip: tooltip, empty: empty)
        )
    })
}

#[test]
fn calendar_respects_week_start_and_century_leap_years() {
    assert_eq!(calendar(2024, 2, false), Some((3, 29)));
    assert_eq!(calendar(2024, 2, true), Some((4, 29)));
    assert_eq!(calendar(1900, 2, false).unwrap().1, 28);
    assert_eq!(calendar(2000, 2, false).unwrap().1, 29);
    assert_eq!(calendar(2026, 13, true), None);
}
