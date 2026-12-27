use super::{
    chart::percent,
    topcoat_graph::{Band, Orientation, scale::Linear},
};
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

/// An annotation in data coordinates. Category indices start at zero.
#[derive(Clone, Debug)]
pub enum Reference {
    Line(f64, String),
    Area(f64, f64, String),
    Dot(usize, f64, String),
    /// Category, lower bound and upper bound.
    Error(usize, f64, f64),
}

/// Place an annotation on the chart scale without changing its domain.
#[component]
pub async fn chart_reference(
    cx: &Cx,
    /// Line, shaded band, point or error interval in data coordinates.
    reference: Reference,
    /// Value scale from the chart layout.
    scale: Linear,
    /// Category positions from the same layout.
    bands: &[Band],
    /// Match the direction of the chart.
    #[default]
    orientation: Orientation,
) -> Result<impl View> {
    let vertical = orientation == Orientation::Vertical;
    let (along, across, length, thickness, border) = if vertical {
        ("top", "left", "height", "width", "border-top")
    } else {
        ("left", "top", "width", "height", "border-left")
    };
    let pos = |v: f64| scale.map(v);
    let visible = |v: f64| v.is_finite() && (0.0..=100.).contains(&pos(v));
    let interval = |a: f64, b: f64| {
        let start = pos(a).min(pos(b)).clamp(0., 100.);
        let end = pos(a).max(pos(b)).clamp(0., 100.);
        format!(
            "{along}:{};{length}:{}",
            percent(start),
            percent(end - start)
        )
    };
    let mark = match reference {
        Reference::Line(v, label) if visible(v) => {
            let at = percent(pos(v));
            let style = format!(
                "{along}:{at};{across}:0;{thickness}:100%;{border}:1px dashed currentColor"
            );
            Some(("reference-line", label, style))
        }
        Reference::Area(a, b, label)
            if a.is_finite()
                && b.is_finite()
                && pos(a).min(pos(b)) <= 100.
                && pos(a).max(pos(b)) >= 0. =>
        {
            let span = interval(a, b);
            let fill = "color-mix(in srgb,currentColor 10%,transparent)";
            let style = format!("{span};{across}:0;{thickness}:100%;background:{fill}");
            Some(("reference-area", label, style))
        }
        Reference::Dot(i, v, label) if visible(v) => bands.get(i).map(|band| {
            let center = percent(band.center);
            let dot = "width:10px;height:10px;background:currentColor;border-radius:100%";
            let style = format!(
                "{along}:{};{across}:{center};{dot};transform:translate(-50%,-50%)",
                percent(pos(v))
            );
            ("reference-dot", label, style)
        }),
        Reference::Error(i, a, b) if visible(a) && visible(b) => bands.get(i).map(|band| {
            let span = interval(a, b);
            let center = percent(band.center);
            let (size, caps) = if vertical {
                ("2px 100%", "block")
            } else {
                ("100% 2px", "inline")
            };
            let stroke =
                format!("linear-gradient(currentColor,currentColor) center/{size} no-repeat");
            let placement = format!("{span};{across}:calc({center} - 5px);{thickness}:10px");
            let style = format!("{placement};background:{stroke};border-{caps}:1px solid");
            ("error-bar", String::new(), style)
        }),
        _ => None,
    };
    Ok(view! {
        if let Some((kind, label, style)) = mark {
            <div
                data-chart=(kind)
                style=(style)
                class="pointer-events-none absolute text-foreground"
            >
                if !label.is_empty() {
                    <span
                        class="absolute bottom-full left-0 rounded bg-background/90 px-1 text-xs whitespace-nowrap"
                    >
                        (label)
                    </span>
                }
            </div>
        }
    })
}
