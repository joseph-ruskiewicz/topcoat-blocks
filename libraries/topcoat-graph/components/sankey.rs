use super::{
    chart::{ChartFormat, chart, series_color},
    chart_tooltip::{Glyph, vector_plot},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Size ribbons by amount across a directed acyclic network.
#[component]
pub async fn sankey(
    cx: &Cx,
    /// Accessible name of this figure.
    #[into]
    label: String,
    /// Source name, destination name and amount for each directed flow.
    links: Vec<(String, String, f64)>,
    /// Move terminal nodes to the last column.
    #[default(true)]
    align_sinks: bool,
    /// Color ribbons by destination instead of source.
    #[default]
    by_target: bool,
    /// Show node names over the ribbons.
    #[default(true)]
    show_labels: bool,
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

    let mut names = Vec::new();
    let mut edges = Vec::new();
    for (from, to, amount) in links {
        if !amount.is_finite() || amount <= 0. {
            continue;
        }
        let mut id = |name: String| {
            names.iter().position(|n| n == &name).unwrap_or_else(|| {
                names.push(name);
                names.len() - 1
            })
        };
        edges.push((id(from), id(to), amount));
    }
    let count = names.len();
    let mut incoming = vec![0.; count];
    let mut outgoing = vec![0.; count];
    let mut children = vec![Vec::new(); count];
    let mut pending = vec![0; count];
    let peak = edges.iter().map(|e| e.2).fold(0., f64::max);
    for &(a, b, v) in &edges {
        incoming[b] += v / peak;
        outgoing[a] += v / peak;
        pending[b] += 1;
        children[a].push(b);
    }
    // Topological levels keep every ribbon moving left to right.
    let mut levels = vec![0; count];
    let mut ready: Vec<_> = (0..count).filter(|&i| pending[i] == 0).collect();
    while let Some(i) = ready.pop() {
        for &j in &children[i] {
            levels[j] = levels[j].max(levels[i] + 1);
            pending[j] -= 1;
            if pending[j] == 0 {
                ready.push(j);
            }
        }
    }
    let mut empty = empty;
    if pending.iter().any(|v| *v > 0) {
        empty = "Flows must be acyclic".into();
    } else if count > 0 {
        let last = levels.iter().copied().max().unwrap();
        let mut columns = vec![Vec::new(); last + 1];
        let weights: Vec<_> = (0..count).map(|i| incoming[i].max(outgoing[i])).collect();
        for i in 0..count {
            if align_sinks && children[i].is_empty() {
                levels[i] = last;
            }
            columns[levels[i]].push(i);
        }
        let gap = (120. / columns.iter().map(Vec::len).max().unwrap() as f64).min(20.);
        let span = |column: &Vec<usize>| column.iter().map(|&i| weights[i]).sum::<f64>();
        let gaps = |column: &Vec<usize>| gap * column.len().saturating_sub(1) as f64;
        let scale = columns
            .iter()
            .map(|c| (290. - gaps(c)) / span(c))
            .fold(f64::INFINITY, f64::min);
        let mut positions = vec![(0., 0.); count];
        let step = 412. / last as f64;
        let width = (step * 0.35).min(13.);
        for (j, col) in columns.iter().enumerate() {
            let mut y = (320. - span(col) * scale - gaps(col)) / 2.;
            for &i in col {
                positions[i] = (38. + step * j as f64, y);
                y += weights[i] * scale + gap;
            }
        }
        let mut from = vec![0.; count];
        let mut to = vec![0.; count];
        for (a, b, v) in edges {
            let (x, y) = (positions[a].0 + width, positions[a].1 + from[a]);
            let (u, w) = (positions[b].0, positions[b].1 + to[b]);
            let mid = (x + u) / 2.;
            let h = v / peak * scale;
            from[a] += h;
            to[b] += h;
            let path = format!(
                "M{x},{y}C{mid},{y} {mid},{w} {u},{w}v{h}C{mid},{} {mid},{} {x},{}Z",
                w + h,
                y + h,
                y + h
            );
            glyphs.push(Glyph {
                path,
                x: mid,
                y: (y + w + h) / 2.,
                fill: series_color(if by_target { b } else { a }, None),
                opacity: Some(0.45),
                title: format!("{} → {}", names[a], names[b]),
                detail: value_format.display(v),
                ..Glyph::default()
            });
        }
        for (i, (x, y)) in positions.into_iter().enumerate() {
            let h = weights[i] * scale;
            let label = if show_labels {
                names[i].clone()
            } else {
                String::new()
            };
            glyphs.push(Glyph {
                path: format!("M{x},{y}h{width}v{h}h-{width}Z"),
                fill: series_color(i, None),
                x: x + width / 2.,
                y: y + h / 2.,
                title: names[i].clone(),
                detail: value_format.display(weights[i] * peak),
                caption: label,
                ..Glyph::default()
            });
        }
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
