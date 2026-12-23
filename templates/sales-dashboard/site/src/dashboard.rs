use crate::components::{
    chart::ChartSeries, data_grid::data_grid, date_range_picker::date_range_picker,
    line_chart::line_chart,
};
use std::collections::HashMap;
use time::{Date, Duration, OffsetDateTime};
use topcoat::{
    Result,
    context::Cx,
    router::{page, parse_query_params},
    tailwind,
    view::{View, attributes, view},
};
use crate::components::topcoat_calendar::Picker;
use crate::components::topcoat_grid::{Column, Grid};

struct Sample {
    date: Date,
    sales: i32,
    orders: i32,
}
fn sample(date: Date) -> Sample {
    let seed = date.to_julian_day();
    let orders = (seed * 43).rem_euclid(127)
        + [246, 304, 266, 330, 255, 142, 120][date.weekday().number_days_from_monday() as usize];
    Sample {
        date,
        orders,
        sales: orders * 38 + seed.rem_euclid(179),
    }
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let params = parse_query_params::<HashMap<String, String>>(cx).unwrap_or_default();
    let picker = Picker::from_query(OffsetDateTime::now_utc().date(), &params, 90);
    let range = picker.range;
    let previous = range.previous().filter(|_| picker.compare);
    let rows: Vec<_> = (0..range.days())
        .map(|i| sample(range.start() + Duration::days(i)))
        .collect();
    let columns: [Column<Sample>; 3] = [
        Column::new(
            "date",
            "Date",
            |r| r.date.to_string(),
            |a, b| a.date.cmp(&b.date),
        ),
        Column::new(
            "orders",
            "Orders",
            |r| r.orders.to_string(),
            |a, b| a.orders.cmp(&b.orders),
        ),
        Column::new(
            "sales",
            "Sales · USD",
            |r| r.sales.to_string(),
            |a, b| a.sales.cmp(&b.sales),
        ),
    ];
    let grid = Grid::from_query(&rows, &columns, &params, 5, None);
    let total: i32 = rows.iter().map(|r| r.orders).sum();
    let mut series = vec![ChartSeries::new(
        "Selected dates",
        rows.iter().map(|r| r.orders as f64).collect::<Vec<_>>(),
    )];
    let mut comparison = String::new();
    if let Some(prior) = previous {
        let points: Vec<_> = (0..prior.days())
            .map(|i| sample(prior.start() + Duration::days(i)).orders as f64)
            .collect();
        let change = 100.0 * (total as f64 / points.iter().sum::<f64>() - 1.0);
        comparison = format!("{change:+.1}% vs {} – {}", prior.start(), prior.end());
        series.push(ChartSeries::new("Previous period", points));
    }
    let labels = rows
        .iter()
        .map(|r| format!("{}/{}", r.date.month() as u8, r.date.day()))
        .collect::<Vec<_>>();
    let query = (
        range.start().to_string(),
        range.end().to_string(),
        if picker.compare { "1" } else { "0" }.to_owned(),
    );
    let channels = ["Retail", "Online", "Wholesale"];
    let channel = |r: &Sample| channels[r.date.to_julian_day().rem_euclid(3) as usize];
    let region = |r: &Sample| {
        ["North", "South", "West"][(r.date.to_julian_day() / 3).rem_euclid(3) as usize]
    };
    let ledger: Vec<Vec<String>> = rows
        .iter()
        .map(|r| {
            vec![
                r.date.to_string(),
                channel(r).into(),
                region(r).into(),
                r.sales.to_string(),
            ]
        })
        .collect();
    let pivot = Pivot::new(
        "Region",
        "Channel",
        rows.iter()
            .map(|r| Record::new(region(r), channel(r), i64::from(r.sales)))
            .collect(),
    );
    let mut report = Report::new(
        "Sales by day",
        &format!("Fieldwork · USD · {} to {}", range.start(), range.end()),
    );
    for r in &rows {
        report = report.line(&r.date.to_string(), &format!("${}", r.sales))
    }
    report = report.line(
        "Total",
        &format!("${}", rows.iter().map(|r| r.sales).sum::<i32>()),
    );
    let metrics = Metrics(vec![
        Metric::new(
            "Sales · USD",
            rows.iter().map(|r| i64::from(r.sales)).collect(),
            12000,
        ),
        Metric::new(
            "Orders",
            rows.iter().map(|r| i64::from(r.orders)).collect(),
            350,
        ),
        Metric::new(
            "Items sold",
            rows.iter()
                .map(|r| i64::from(r.orders) * 2 + i64::from(r.sales % 30))
                .collect(),
            730,
        ),
    ]);
    let mut budget = vec![vec![
        "Channel".into(),
        "Sales".into(),
        "Target".into(),
        "Gap".into(),
    ]];
    for (i, ch) in channels.iter().enumerate() {
        let n = i + 2;
        let sales = rows
            .iter()
            .filter(|r| channel(r) == *ch)
            .map(|r| r.sales)
            .sum::<i32>();
        budget.push(vec![
            ch.to_string(),
            sales.to_string(),
            (range.days() * 4000).to_string(),
            format!("=B{n}-C{n}"),
        ])
    }
    let sheet = Sheet::new(budget).unwrap();
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width,initial-scale=1">
                <title>"Fieldwork sales · Topcoat Blocks"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                <link rel="stylesheet" href="/dashboard/widgets.css">
                topcoat::runtime::script()
                <script defer=(true) src="/dashboard/widgets.js"></script>
                if std::env::var_os("VERCEL_IPC_PATH").is_some()
                    || std::env::var_os("VERCEL_DEV_PORT").is_some()
                    || cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head>
            <body>
                <nav>
                    <a href="https://topcoat-blocks.dev/templates">"← Topcoat Blocks"</a>
                    <a href="#statement">"Print report"</a>
                    <a href="https://topcoat-blocks.dev/sales-dashboard.zip">
                        "Download ZIP"
                    </a>
                </nav>
                <main id="fieldwork">
                    <div class="mast">
                        <div>
                            <p>"Fieldwork / Sample store"</p>
                            <h1>"Sales dashboard"</h1>
                        </div>
                        <a href="#dates">
                            (format!("{} to {}", range.start(), range.end()))
                        </a>
                    </div>
                    <details id="dates">
                        <summary>"Change dates or compare periods"</summary>
                        date_range_picker(state: picker)
                    </details>
                    <div class="trend">
                        <div>
                            <p>"Orders in range"</p>
                            <strong>(total)</strong>
                            <p>(comparison)</p>
                        </div>
                        line_chart(
                            label: "Daily orders",
                            category_header: "Date",
                            categories: labels,
                            series: series,
                            dots: rows.len() <= 10,
                            integer_ticks: true,
                            legend: previous.is_some(),
                            label_every: rows.len().div_ceil(5),
                            attrs: attributes! { class="aspect-auto h-56 min-w-0" }
                        )
                    </div>
                    <p class="hint">
                        "Each interval is one day. Compare the most recent days with the preceding days in this range."
                    </p>
                    metric_strip(data: metrics)
                    <h2>"Channel analysis"</h2>
                    pivot_table(data: pivot)
                    <details>
                        <summary>"Explore segments"</summary>
                        filter_builder(
                            title: String::from("Daily sales"),
                            columns: vec![
                                "Date".into(),
                                "Channel".into(),
                                "Region".into(),
                                "Sales".into(),
                            ],
                            rows: ledger,
                            query: Filter::all(vec![Filter::rule(3, Op::Above, "10000")])
                        )
                    </details>
                    <details>
                        <summary>"Search daily totals"</summary>
                        data_grid(
                            label: String::from("Daily totals"),
                            grid: grid,
                            range: query
                        )
                    </details>
                    <details>
                        <summary>"Model targets"</summary>
                        <p>
                            "Edit column C to try a target. Changes stay in this sheet until reload."
                        </p>
                        spreadsheet(
                            title: String::from("Sales plan · USD"),
                            sheet: sheet
                        )
                    </details>
                    <h2 id="statement">"Sales statement"</h2>
                    print_report(data: report)
                </main>
            </body>
        </html>
    })
}
use crate::components::{
    filter_builder::filter_builder, metric_strip::metric_strip, pivot_table::pivot_table,
    print_report::print_report, spreadsheet::spreadsheet,
};
use topcoat::router::{Body, response::Response, route};
use crate::components::topcoat_filters::{Filter, Op};
use crate::components::topcoat_metrics::{Metric, Metrics};
use crate::components::topcoat_pivot::{Pivot, Record};
use crate::components::topcoat_report::Report;
use crate::components::topcoat_sheet::Sheet;
#[route(GET "./widgets.css")]
async fn css(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(
            [
                crate::components::topcoat_pivot::CSS,
                crate::components::topcoat_metrics::CSS,
                crate::components::topcoat_report::CSS,
                crate::components::topcoat_select::CSS,
                crate::components::topcoat_sheet::CSS,
                crate::components::topcoat_filters::CSS,
            ]
            .join("\n"),
        ))?)
}
#[route(GET "./widgets.js")]
async fn js(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(
            [
                crate::components::topcoat_pivot::JS,
                crate::components::topcoat_metrics::JS,
                crate::components::topcoat_report::JS,
                crate::components::topcoat_select::JS,
                crate::components::topcoat_sheet::JS,
                crate::components::topcoat_filters::JS,
            ]
            .join("\n;\n"),
        ))?)
}
