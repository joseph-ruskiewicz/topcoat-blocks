use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};
use crate::components::chart::{
    ChartSeries, Curve, PieSlice, area_chart, bar_chart, chart_legend, labels, line_chart,
    pie_chart, series_color,
};

// A sample season. Both time series use the same weekly results.
const WINS: [f64; 12] = [6., 9., 7., 11., 14., 10., 13., 17., 12., 15., 18., 21.];
const LOSSES: [f64; 12] = [7., 8., 9., 7., 10., 9., 8., 12., 9., 8., 11., 9.];
const DECKS: [(&str, f64); 4] = [
    ("Aggro", 102.),
    ("Control", 72.),
    ("Midrange", 48.),
    ("Combo", 38.),
];

#[component]
pub async fn example(cx: &Cx) -> Result<impl View> {
    let weeks = || labels((1..=WINS.len()).map(|week| week.to_string()));
    let total: f64 = DECKS.iter().map(|(_, games)| games).sum();
    let rates: Vec<_> = WINS
        .iter()
        .zip(LOSSES)
        .map(|(won, lost)| (100.0 * won / (won + lost)).round())
        .collect();

    Ok(view! {
        <div
            data-slot="season"
            class="@container w-full rounded-xl border border-border bg-card text-card-foreground [--chart-1:#5260df] [--chart-2:#098578] [--chart-3:#ee9650] [--chart-4:#cd6396] dark:[--chart-1:#939aff] dark:[--chart-2:#41c7b1] dark:[--chart-3:#ffc079] dark:[--chart-4:#f58fbe]"
        >
            <div
                class="flex flex-wrap items-baseline justify-between gap-2 border-b border-border px-6 py-4"
            >
                <h3 class="text-xl font-semibold tracking-tight">"Season overview"</h3>
                <span class="text-sm text-muted-foreground">"Weeks 1–12"</span>
            </div>
            <div
                class="grid grid-cols-1 gap-px bg-border @2xl:grid-cols-[3fr_2fr] rounded-b-xl"
            >
                <div class="min-w-0 bg-card p-5">
                    <h4 class="mb-3 font-semibold">"Weekly results"</h4>
                    area_chart(
                        label: "Weekly wins and losses",
                        category_header: "Week",
                        categories: weeks(),
                        series: vec![
                            ChartSeries::new("Wins", WINS),
                            ChartSeries::new("Losses", LOSSES),
                        ],
                        stacked: true,
                        curve: Curve::Smooth,
                        legend: true,
                        attrs: attributes! { class="aspect-auto h-48" }
                    )
                </div>
                <div class="min-w-0 bg-card p-5">
                    <h4 class="mb-3 font-semibold">"Games by deck"</h4>
                    pie_chart(
                        label: "Games played by deck archetype",
                        category_header: "Deck",
                        value_header: "Games",
                        slices: DECKS
                            .iter()
                            .map(|(name, games)| PieSlice::new(*name, *games))
                            .collect(),
                        donut: true,
                        attrs: attributes! { class="max-w-36" },
                        <span
                            class="text-2xl font-semibold tracking-tight text-foreground"
                        >
                            (total)
                        </span>
                        <span>"games"</span>
                    )
                    <div class="mt-3 text-xs text-muted-foreground">
                        chart_legend(
                            items: DECKS
                                .iter()
                                .enumerate()
                                .map(
                                    |(i, (name, _))| (name.to_string(), series_color(i, None)),
                                )
                                .collect()
                        )
                    </div>
                </div>
                <div class="min-w-0 bg-card p-5 @2xl:rounded-bl-xl">
                    <h4 class="mb-3 font-semibold">"Win rate (%)"</h4>
                    line_chart(
                        label: "Percentage of games won each week",
                        category_header: "Week",
                        categories: weeks(),
                        series: vec![
                            ChartSeries::new("Win rate (%)", rates).color(
                                "var(--chart-2)",
                            ),
                        ],
                        dots: true,
                        curve: Curve::Smooth,
                        attrs: attributes! { class="aspect-auto h-36" }
                    )
                </div>
                <div class="min-w-0 rounded-b-xl bg-card p-5 @2xl:rounded-bl-none">
                    <h4 class="mb-3 font-semibold">"Aggro mana curve"</h4>
                    bar_chart(
                        label: "Aggro cards by mana cost",
                        category_header: "Cost",
                        categories: labels(["0", "1", "2", "3", "4", "5", "6+"]),
                        series: vec![
                            ChartSeries::new("Cards", [3., 9., 13., 8., 4., 2., 1.]),
                        ],
                        integer_ticks: true,
                        attrs: attributes! { class="aspect-auto h-36" }
                    )
                </div>
            </div>
        </div>
    })
}
