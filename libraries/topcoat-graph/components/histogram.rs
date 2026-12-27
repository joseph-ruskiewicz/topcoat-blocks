use super::{
    bar_chart::bar_chart,
    chart::{ChartFormat, ChartSeries},
};
use topcoat::{
    Result,
    context::Cx,
    view::{Attributes, View, component, view},
};

/// Return the lower edges and observation counts for equal-width bins.
/// The final bin includes the maximum. Equal observations form one bin.
pub fn frequencies(samples: &[f64], bins: usize) -> Vec<(f64, usize)> {
    let finite = || samples.iter().copied().filter(|n| n.is_finite());
    let Some(min) = finite().reduce(f64::min) else {
        return Vec::new();
    };
    let max = finite().reduce(f64::max).unwrap();
    if min == max {
        return vec![(min, finite().count())];
    }
    let count = bins.clamp(1, 100);
    let mut result: Vec<_> = (0..count)
        .map(|i| {
            let fraction = i as f64 / count as f64;
            (min * (1. - fraction) + max * fraction, 0)
        })
        .collect();
    for v in finite() {
        let i = result
            .partition_point(|(lower, _)| *lower <= v)
            .saturating_sub(1);
        result[i].1 += 1;
    }
    result
}

/// Group numeric observations into contiguous intervals.
#[component]
pub async fn histogram(
    cx: &Cx,
    /// Accessible name of the distribution.
    #[into]
    label: String,
    /// Raw numeric observations. Nonfinite samples are ignored.
    samples: Vec<f64>,
    /// Number of equal-width intervals from one through one hundred.
    #[default(8)]
    bins: usize,
    /// Report the percentage of observations per interval.
    #[default]
    percentage: bool,
    /// Accumulate counts from left to right.
    #[default]
    cumulative: bool,
    /// Format the endpoints of each interval.
    #[default]
    bin_format: ChartFormat,
    /// Print each frequency on its bar.
    #[default]
    show_labels: bool,
    /// Display one interval label in this many.
    #[default(1)]
    label_every: usize,
    /// Height in pixels. Zero uses the default aspect ratio.
    #[default]
    height: u32,
    /// Fade in when reduced motion is off.
    #[default]
    animated: bool,
    /// Attributes on the chart.
    #[default]
    attrs: Attributes,
) -> Result<impl View> {
    let freq = frequencies(&samples, bins);
    let total = freq.iter().map(|(_, n)| *n).sum::<usize>();
    let max = samples
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .reduce(f64::max)
        .unwrap_or(0.);
    let mut categories = Vec::new();
    let mut values = Vec::new();
    let mut running = 0;
    for (i, &(lo, n)) in freq.iter().enumerate() {
        let hi = freq.get(i + 1).map_or(max, |p| p.0);
        categories.push(format!(
            "{}–{}",
            bin_format.display(lo),
            bin_format.display(hi)
        ));
        running += n;
        let value = if cumulative { running } else { n } as f64;
        values.push(if percentage {
            100. * value / total as f64
        } else {
            value
        });
    }
    Ok(view! {
        bar_chart(
            label: label,
            category_header: "Interval",
            categories: categories,
            series: vec![
                ChartSeries::new(if percentage { "Share" } else { "Count" }, values),
            ],
            value_format: if percentage {
                ChartFormat::Percent
            } else {
                ChartFormat::Number
            },
            integer_ticks: !percentage,
            show_labels: show_labels,
            label_every: label_every,
            height: height,
            animated: animated,
            attrs: attrs,
            band_padding: 0.
        )
    })
}

#[test]
fn bins_include_final_edge_and_ignore_missing_values() {
    assert_eq!(frequencies(&[0., 1., 2., 3., 4., f64::NAN], 2), [(0., 2), (2., 3)]);
    assert_eq!(frequencies(&[1., 1.], 8), [(1., 2)]);
}
