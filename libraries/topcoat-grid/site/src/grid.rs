use crate::components::data_grid::data_grid;
use std::collections::HashMap;
use topcoat::{
    Result,
    context::Cx,
    router::{Body, page, parse_query_params, response::Response, route},
    tailwind,
    view::{Child, View, view},
};
use crate::components::topcoat_grid::{Column, Grid};

type Team = (&'static str, &'static str, u32, u32);
const TEAMS: &[Team] = &[
    ("Atlas", "Pro", 24, 834),
    ("Birch", "Free", 3, 72),
    ("Cedar", "Pro", 12, 451),
    ("Delta", "Enterprise", 120, 4102),
    ("Ember", "Free", 2, 16),
    ("Fieldwork", "Pro", 18, 643),
    ("Grove", "Enterprise", 86, 3056),
    ("Harbor", "Pro", 9, 214),
    ("Index", "Free", 4, 92),
    ("Juniper", "Pro", 17, 516),
    ("Kite", "Enterprise", 210, 6852),
    ("Lumen", "Pro", 6, 192),
];

fn usage_cell<'a>(cx: &'a Cx, key: &'static str, value: &'a str) -> Child<'a> {
    Child::new(view! {
        if key=="plan" {
            <span data-plan=(value) class="inline-flex rounded-full bg-muted px-2.5 py-1 text-xs font-medium">(value)</span>
        } else if key=="builds" {
            <div class="flex items-center gap-3">
                <meter class="w-20" min="0" max="7000" value=(value) aria-label="Builds"></meter>
                (value)
            </div>
        } else {
            (value)
        }
    })
}

fn columns() -> [Column<Team>; 4] {
    [
        Column::new("team", "Team", |r| r.0.into(), |a, b| a.0.cmp(b.0)),
        Column::<Team>::new("plan", "Plan", |r| r.1.into(), |a, b| a.1.cmp(b.1)).faceted(),
        Column::new("seats", "Seats", |r| r.2.to_string(), |a, b| a.2.cmp(&b.2)),
        Column::new(
            "builds",
            "Builds",
            |r| r.3.to_string(),
            |a, b| a.3.cmp(&b.3),
        ),
    ]
}

#[route(GET "./teams.csv")]
async fn export(cx: &Cx) -> Result<Response> {
    let params = parse_query_params::<HashMap<String, String>>(cx).unwrap_or_default();
    let csv = Grid::export_csv(TEAMS, &columns(), &params);
    Ok(Response::builder()
        .header("Content-Type", "text/csv; charset=utf-8")
        .header("Content-Disposition", "attachment; filename=teams.csv")
        .body(Body::from(csv))?)
}

#[route(GET "./grid.js")]
async fn script(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(crate::components::topcoat_grid::GRID_JS))?)
}

#[route(GET "./docs.css")]
async fn stylesheet(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/css")
        .body(Body::from(include_str!("docs.css")))?)
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let params = parse_query_params::<HashMap<String, String>>(cx).unwrap_or_default();
    let embedded = params.get("embed").is_some_and(|value| value == "1");

    let cols = columns();
    let grid = Grid::from_query(TEAMS, &cols, &params, 5, Some(|team| team.0.into()));
    let seats: u32 = TEAMS
        .iter()
        .filter(|team| grid.selected.contains(team.0))
        .map(|team| team.2)
        .sum();
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en"><head>
            <meta charset="utf-8">
            <meta name="viewport" content="width=device-width,initial-scale=1">
            <link rel="canonical" href="https://topcoat-blocks.dev/grid">
            <title>"Topcoat Grid · Rust data tables"</title>
            <link rel="stylesheet" href=(tailwind::stylesheet!())>
            <link rel="stylesheet" href="/grid/docs.css">
            <script defer=(true) src="/grid/grid.js"></script>
            if !embedded && (cfg!(feature = "local-catalog") || std::env::var_os("RUST_BLOCKS_EXPORT").is_some() || std::env::var_os("VERCEL_IPC_PATH").is_some() || std::env::var_os("VERCEL_DEV_PORT").is_some()) {
                    <script defer=(true) src="/example-tabs.js"></script>
                }
            </head><body class=(if embedded { "embed" } else { "" })>
            if !embedded {
                <header><div class="wrap">
                    <a href="/grid" class="brand"><i aria-hidden="true"></i>"Topcoat Grid"</a>
                    <span class="version">"0.1.0"</span>
                    <a href="#install">"Installation"</a>
                    <a href="#api">"API reference"</a>
                </div></header>
            }
            <div class=(if embedded { "wrap" } else { "wrap layout" })>
                if !embedded {
                    <nav aria-label="Documentation">
                        <strong>"Getting started"</strong>
                        <a href="#preview">"Interactive demo"</a>
                        <a href="https://github.com/joseph-ruskiewicz/topcoat-blocks/blob/main/libraries/topcoat-grid/site/src/grid.rs" target="_blank" rel="noopener">"View code ↗"</a>
                        <a href="#install">"Installation"</a>
                        <a href="#columns">"Define columns"</a>
                        <strong>"Guides"</strong>
                        <a href="#live">"Live updates"</a>
                        <a href="#resize">"Column resizing"</a>
                        <a href="#selection">"Row selection"</a>
                        <a href="#csv">"CSV export"</a>
                        <strong>"Reference"</strong>
                        <a href="#api">"Rust API"</a>
                    </nav>
                }
                <main>
                    if !embedded {
                        <h1 id="preview">"Data grids for Rust"</h1>
                        <p class="intro">"Build sortable, filterable tables with Topcoat. Rust renders each page. A small optional script updates the grid in place."</p>
                    }
                    <section class="preview">
                        <div class="title"><h2>"Team usage"</h2><span>"Sample data · Last 30 days"</span></div>
                        <div data-grid-region="">
                            data_grid(label: String::from("Team usage"), grid: grid, export_url: Some(String::from("/grid/teams.csv")), render_cell: Some(usage_cell as crate::components::data_grid::Renderer))
                            if seats>0 { <p class="summary">"Selected teams use "(seats)" seats across all pages."</p> }
                        </div>
                    </section>
                    <p class="tip">"Try sorting by builds, dragging a column divider or selecting teams to total their seats."</p>
                    if !embedded {
                        <article>
                        <h2 id="install">"Installation"</h2>
                        <p><a href="https://topcoat-blocks.dev/skills/topcoat-blocks.zip">"Topcoat Blocks skill (ZIP)"</a>" · Extract into "<code>".agents/skills/"</code>" in your project."</p>
                        <p>"Use Rust 1.99 or later and Topcoat 0.12 with UI, Tailwind and a theme. Install " <a href="https://crates.io/crates/topcoat-blocks-cli">"topcoat-blocks-cli"</a> ", then run this command in your app directory."</p>
                        <pre><code>(include_str!("install.txt").trim())</code></pre>
                        <p>"The CLI copies the editable component into "<code>"src/components/data_grid.rs"</code>"."</p>
                        <h2 id="columns">"Define columns"</h2>
                        <p>"Import "<code>"Column"</code>" and "<code>"Grid"</code>" from "<code>"crate::components::topcoat_grid"</code>". Each column has a key, label, display function and comparator. Here each team is a tuple of name, plan, seats and builds. Seats sort numerically even though the display function returns text."</p>
                        <pre><code>(include_str!("example.txt").trim())</code></pre>
                        <h2 id="live">"Live updates"</h2>
                        <p>"Serve "<code>"crate::components::topcoat_grid::GRID_JS"</code>" as JavaScript at "<code>"/grid.js"</code>" and load it with a deferred script tag. The script fetches the current page and replaces the grid. Wrap it and related totals in "<code>"data-grid-region"</code>" to refresh them together. Without JavaScript, use the form buttons."</p>
                        <h2 id="resize">"Column resizing"</h2>
                        <p>"With the script loaded, drag the right edge of a heading or focus the divider and press Left or Right. Widths persist through grid updates and reset on reload. Open Columns to hide fields. The first column stays visible."</p>
                        <h2 id="selection">"Row selection"</h2>
                        <p>"Pass a unique ID function as the final argument to "<code>"Grid::from_query"</code>". Read "<code>"grid.selected"</code>" to include checked rows across pages and filters. IDs appear in the URL. Use short, non-sensitive identifiers and recheck permissions before taking action."</p>
                        <h2 id="csv">"CSV export"</h2>
                        <p>"Set the component’s "<code>"export_url"</code>" to a GET route. Use the same authorized rows and columns as the page. Return the resulting string as a CSV attachment."</p>
                        <pre><code>"let csv = Grid::export_csv(TEAMS, &columns(), &params);"</code></pre>
                        <p>"The download contains visible columns for every matching row in sort order. Pagination and checkbox selection don’t limit it."</p>
                        <h2 id="api">"Rust API"</h2>
                        <dl>
                            <dt>"Column::faceted()"</dt><dd>"Adds a dropdown of distinct nonempty values. Multiple filters must all match."</dd>
                            <dt>"Grid::new"</dt><dd>"Builds a page from a slice, columns, search text, sort key, page number and page size."</dd>
                            <dt>"Grid::from_query"</dt><dd>"Reads form state from a string map. Pages start at one. Prefix a sort key with a minus for descending order."</dd>
                            <dt>"render_cell"</dt><dd>"Optional component callback. Receives the context, column key and display text. Return a Topcoat Child for badges, meters or other custom content."</dd>
                            <dt>"Grid::export_csv"</dt><dd>"Returns a UTF-8 string with quoted fields and CRLF records. Formula-like text gets a leading apostrophe."</dd>
                        </dl>
                        <p>"Use one grid per page. The library filters an in-memory slice, so restrict the dataset before passing it to the grid."</p>
                        <a href="#preview">"Back to the demo"</a>
                        </article>
                    }
                </main>
            </div>
        </body></html>
    })
}
