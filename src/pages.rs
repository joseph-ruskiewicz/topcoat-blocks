//! One route table for the local server and pre-rendered production pages.
//! Only registry entries become routes. Request paths never become file names.
use serde_json::Value;
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};
use topcoat::router::{Body, Router, request::Request, to_bytes};

pub const NAV: &str = include_str!("navigation.json");
const TABS: [(&str, &str); 4] = [
    ("preview", "Preview"),
    ("source", "Source"),
    ("usage", "Usage"),
    ("api", "API"),
];

#[derive(Clone, Default)]
pub struct Page {
    pub heading: String,
    pub title: String,
    pub description: String,
    pub path: String,
    pub group: String,
    pub guide: bool,
    pub reader: String,
    pub cards: String,
    pub count: String,
    pub links: String,
}

pub type Routes = BTreeMap<String, Page>;

fn json(file: &str) -> Value {
    let input = fs::read(file).unwrap_or_else(|e| panic!("{file}: {e}"));
    serde_json::from_slice(&input).unwrap_or_else(|e| panic!("{file}: {e}"))
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn human(id: &str) -> String {
    let mut name = id.replace('_', " ");
    name[..1].make_ascii_uppercase();
    name
}
fn snippet(value: &str) -> String {
    format!("<pre><code>{}</code></pre>", esc(value))
}

struct Entry {
    lib: String,
    id: String,
    label: String,
    path: String,
    group: String,
    builtin: bool,
    command: String,
    rank: usize,
}

impl Entry {
    fn panel(&self, tab: &str, reference: &Value) -> String {
        let code = |key: &str| snippet(text(&reference[key]));
        match tab {
            "source" => code("source"),
            "api" => {
                let mut html = format!(
                    "<h2>Public Rust functions</h2><p>{}</p>",
                    esc(text(&reference["apiNote"]))
                );
                for signature in reference["api"].as_array().unwrap() {
                    html += &snippet(text(signature));
                }
                html
            }
            "usage" => {
                let mut html = format!(
                    "<p>{}</p>{}",
                    esc(text(&reference["usageIntro"])),
                    code("usage")
                );
                if let Some(examples) = reference["usageExamples"].as_array() {
                    for example in examples {
                        write!(
                            html,
                            "<h3>{}</h3>{}",
                            esc(text(&example[0])),
                            snippet(text(&example[1]))
                        )
                        .unwrap();
                    }
                }
                let mut command = self.command.clone();
                if let Some(extra) = reference["exampleBlocks"].as_array() {
                    for name in extra {
                        command.push(' ');
                        command.push_str(text(name));
                    }
                }
                html += "<h2>Installation</h2>";
                html += &snippet(reference["install"].as_str().unwrap_or(&command));
                html
            }
            _ => {
                let (lib, id) = (&self.lib, &self.id);
                let (url, kind) = if lib == "patterns" {
                    (format!("/patterns/{id}.html"), "demo")
                } else if lib == "foundations" {
                    (format!("/modules/{lib}/{id}.html"), "control")
                } else if !self.group.starts_with("block_")
                    && !matches!(lib.as_str(), "terminal" | "tree")
                    && reference["examples"]
                        .as_array()
                        .is_some_and(|a| !a.is_empty())
                {
                    (
                        format!(
                            "/{lib}/docs/{}",
                            if id == "prompt_file_upload" {
                                "file_upload"
                            } else {
                                id
                            }
                        ),
                        "demo",
                    )
                } else {
                    (format!("/{lib}?embed=1"), "demo")
                };
                format!(
                    r#"<iframe data-components="{}" data-examples="{}" class="reader-frame view-{kind}" src="{url}" title="{} preview"></iframe><div data-install><h2>Installation</h2>{}</div>"#,
                    esc(&reference["componentsUsed"].to_string()),
                    esc(&reference["examples"].to_string()),
                    esc(&self.label),
                    snippet(&self.command)
                )
            }
        }
    }
}

fn registry() -> Value {
    serde_json::from_str(
        include_str!("../static/registry.js")
            .trim()
            .strip_prefix("const registry = ")
            .unwrap()
            .trim_end_matches(';'),
    )
    .unwrap()
}

pub fn routes() -> Routes {
    let nav: Value = serde_json::from_str(NAV).unwrap();
    let registry = registry();
    let index = json("dist/docs-index.json");
    let mut entries = vec![];
    for (lib, modules) in registry.as_object().unwrap() {
        let group = nav["groups"]
            .as_object()
            .unwrap()
            .iter()
            .find(|(_, names)| text(names).split_whitespace().any(|n| n == lib))
            .unwrap()
            .0;
        let modules = modules.as_array().unwrap().iter().map(|v| (text(v), false));
        let builtins = index[lib]["builtins"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| (text(v), true));
        for (module, builtin) in modules.chain(builtins) {
            let id = if lib == "foundations" {
                module.trim_start_matches("foundation_")
            } else {
                module
            };
            let label = nav["special"][module]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| human(id));
            let rank = nav["featured"]
                .as_array()
                .unwrap()
                .iter()
                .position(|v| v == id)
                .filter(|_| lib != "foundations")
                .unwrap_or(usize::MAX);
            let cmd = if builtin {
                "topcoat ui add"
            } else {
                "topcoat-blocks add"
            };
            entries.push(Entry {
                lib: lib.clone(),
                id: id.into(),
                label,
                path: format!(
                    "/{}/{lib}/{id}",
                    if group.starts_with("block_") {
                        "blocks"
                    } else {
                        "components"
                    }
                ),
                group: nav["componentGroups"][format!("{lib}/{id}")]
                    .as_str()
                    .unwrap_or(group)
                    .to_owned(),
                builtin,
                command: format!("{cmd} {module}"),
                rank,
            });
        }
    }
    entries.sort_by_key(|e| e.label.to_lowercase());
    let mut routes = Routes::new();
    for (group, name) in nav["categories"].as_object().unwrap() {
        let blocks = group == "blocks" || group.starts_with("block_");
        let all = group == "all" || group == "blocks";
        let mut items: Vec<_> = entries
            .iter()
            .filter(|e| {
                if all {
                    blocks == e.group.starts_with("block_")
                } else {
                    e.group == *group
                }
            })
            .collect();
        let path = if group == "blocks" {
            "/blocks".to_string()
        } else if all {
            "/components".to_string()
        } else {
            format!("/category/{group}")
        };
        let heading = if group == "all" {
            "UI components for Topcoat"
        } else {
            text(name)
        };
        let mut page = Page {
            path: path.clone(),
            group: group.clone(),
            heading: heading.into(),
            title: heading.into(),
            description: format!("Browse {heading} and explore Rust examples for Topcoat."),
            ..Default::default()
        };
        if group == "favorites" {
            page.count = "Favorites".into();
        } else {
            page.count = format!(
                "{} {}{}",
                items.len(),
                if blocks { "block" } else { "component" },
                if items.len() == 1 { "" } else { "s" }
            );
        }
        for e in &items {
            write!(page.links, r#"<a href="{}">{}</a>"#, e.path, esc(&e.label)).unwrap();
        }
        if all {
            items.sort_by_key(|e| {
                nav[if blocks { "blockGroups" } else { "order" }]
                    .as_array()
                    .unwrap()
                    .iter()
                    .position(|g| g == &e.group)
                    .unwrap()
            });
        } else {
            items.sort_by_key(|e| e.rank);
        }
        let mut previous = "";
        for e in items {
            if all && previous != e.group {
                write!(
                    page.cards,
                    r#"<h3 class="catalog-section">{}</h3>"#,
                    esc(text(&nav["categories"][&e.group]))
                )
                .unwrap();
                previous = &e.group;
            }
            write!(
                page.cards,
                r#"<article><a class="initial-card" href="{}"><span class="catalog-caption">{}</span><span class="sample"><span>{}</span></span></a></article>"#,
                e.path,
                esc(&e.label),
                esc(&e.command)
            )
            .unwrap();
        }
        routes.insert(path, page);
    }
    for e in entries {
        let reference = json(&format!("dist/modules/{}/{}.json", e.lib, e.id));
        let group = esc(text(&nav["categories"][&e.group]));
        let description = text(&reference["description"]);
        let provider = if e.builtin {
            "Topcoat UI"
        } else {
            "Topcoat Blocks"
        };
        let links = routes[&format!("/category/{}", e.group)].links.clone();
        for (tab, label) in TABS {
            let path = format!("{}/{tab}", e.path);
            let mut reader = format!(
                r#"<div class="byline"><a href="/category/{}">{group}</a> / {provider}</div><p class="description">{}</p><div class="view-tabs">"#,
                e.group,
                esc(description)
            );
            for (key, title) in TABS {
                let active = if key == tab { "page" } else { "false" };
                write!(
                    reader,
                    r#"<a href="{}/{key}" aria-current="{active}">{title}</a>"#,
                    e.path
                )
                .unwrap();
            }
            write!(reader,r#"</div><div class="panels"><div class="prose" data-initial data-view="{tab}">{}</div></div>"#,e.panel(tab,&reference)).unwrap();
            routes.insert(
                path.clone(),
                Page {
                    heading: e.label.clone(),
                    title: format!(
                        "{} · {} · {label}",
                        e.label,
                        text(&nav["categories"][&e.group])
                    ),
                    description: description.into(),
                    path,
                    group: e.group.clone(),
                    reader,
                    links: links.clone(),
                    ..Default::default()
                },
            );
        }
    }
    for (topic, title) in nav["docLinks"].as_object().unwrap() {
        let path = format!("/docs/{topic}");
        let html = text(&nav["guides"][topic]);
        routes.insert(
            path.clone(),
            Page {
                guide: true,
                heading: text(title).into(),
                title: format!("{} · Docs", text(title)),
                description: format!("{} for Topcoat Blocks and the Rust CLI.", text(title)),
                path,
                reader: format!(r#"<div class="prose" data-guide="{topic}">{html}</div>"#),
                ..Default::default()
            },
        );
    }
    let mut home = routes["/components"].clone();
    home.path = "/".into();
    routes.insert("/".into(), home);
    routes
}

pub fn canonical(path: &str) -> String {
    if path == "/" {
        return path.into();
    }
    let path = path.trim_end_matches('/');
    if path.starts_with("/components/") || path.starts_with("/blocks/") {
        if path.matches('/').count() == 3 {
            return format!("{path}/preview");
        }
        if let Some(base) = path.strip_suffix("/code") {
            return format!("{base}/source");
        }
    }
    path.into()
}

pub async fn export(router: &Router, output: &Path) {
    let pages = routes();
    for (path, page) in pages {
        let req = Request::builder()
            .uri("/")
            .extension(page)
            .body(Body::empty())
            .unwrap();
        let res = router.handle(req).await;
        assert_eq!(res.status(), 200, "{path}");
        let file = if path == "/" {
            output.join("index.html")
        } else {
            output.join(format!("pages{path}.html"))
        };
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let html = to_bytes(res.into_body(), 8 * 1024 * 1024).await.unwrap();
        fs::write(file, html).unwrap();
    }
    for (key, html) in books(router).await {
        let file = output.join(format!("pages/library/{key}.html"));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, html).unwrap();
    }
}

// Library tools share a layout. Render the requested library before the editor starts.
pub type Books = BTreeMap<String, String>;
pub fn book_key(path: &str, query: &str) -> Option<String> {
    let mode = path.trim_matches('/');
    let default = match mode {
        "docs" => "grid",
        "themes" | "playground" => "heatmap",
        _ => return None,
    };
    let library = query
        .split('&')
        .find_map(|s| s.strip_prefix("library="))
        .unwrap_or(default);
    Some(format!("{mode}/{library}"))
}

pub async fn books(router: &Router) -> Books {
    let req = Request::builder().uri("/docs").body(Body::empty()).unwrap();
    let res = router.handle(req).await;
    assert_eq!(res.status(), 200);
    let bytes = to_bytes(res.into_body(), 4 * 1024 * 1024).await.unwrap();
    let template = std::str::from_utf8(&bytes).unwrap();
    let index = json("dist/docs-index.json");
    let registry = registry();
    let mut pages = Books::new();
    for mode in ["docs", "themes", "playground"] {
        let libs: Vec<_> = index
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, item)| mode == "docs" || item["editable"] == true)
            .collect();
        let label = |lib: &str| match lib {
            "databuilder" => "Data builder".into(),
            "datepicker" => "Date picker".into(),
            "pdf" => "PDF".into(),
            _ => human(lib),
        };
        let mut links = String::new();
        for (lib, _) in &libs {
            write!(
                links,
                r#"<a href="/{mode}?library={lib}">{}</a>"#,
                label(lib)
            )
            .unwrap();
        }
        for (lib, item) in libs {
            let title = label(lib);
            let summary = esc(text(&item["summary"]));
            let section = human(mode);
            let canonical = format!("https://topcoat-blocks.dev/{mode}?library={lib}");
            let mut html=template
              .replace("<title>Docs · Topcoat Blocks</title>",&format!(r#"<title>{title} · {section} · Topcoat Blocks</title><meta name="description" content="{summary}"><link rel="canonical" href="{canonical}">"#))
              .replace("<body>",&format!(r#"<body class="{mode}" data-library="{lib}">"#))
              .replace("Loading library…",&title)
              .replace(r#"<small id="breadcrumb"></small>"#,&format!(r#"<small id="breadcrumb">{section} / topcoat-{lib}</small>"#))
              .replace(r#"<div id="catalog"></div>"#,&format!(r#"<div id="catalog">{links}</div>"#))
              .replace(r#"<p id="description"></p>"#,&format!(r#"<p id="description">{summary}</p>"#));
            if mode == "docs" {
                let skill =
                    fs::read_to_string(format!("dist/skills/topcoat-blocks/references/{lib}.md"))
                        .unwrap();
                let intro = skill
                    .split_once("\n# ")
                    .and_then(|(_, body)| body.split_once("\n\n"))
                    .map(|(_, p)| p.split("\n\n").next().unwrap())
                    .unwrap_or("");
                let rust = skill
                    .split_once("```rust\n")
                    .and_then(|(_, p)| p.split_once("```"))
                    .map(|(s, _)| s)
                    .unwrap_or("");
                let first = text(&registry[lib][0]);
                let mut names = String::new();
                for name in registry[lib]
                    .as_array()
                    .unwrap()
                    .iter()
                    .chain(item["builtins"].as_array().into_iter().flatten())
                {
                    write!(
                        names,
                        r#"<a href="/{}/{lib}/{}">{}</a> "#,
                        if item["block"].as_bool().unwrap_or(false) {
                            "blocks"
                        } else {
                            "components"
                        },
                        text(name).trim_start_matches("foundation_"),
                        text(name)
                    )
                    .unwrap();
                }
                html = html
                    .replace(r#"id="guide" hidden"#, r#"id="guide""#)
                    .replace(
                        r#"<pre id="commands"></pre>"#,
                        &format!(r#"<pre id="commands">topcoat-blocks add {first}</pre>"#),
                    )
                    .replace(
                        r#"<div id="modules"></div>"#,
                        &format!(r#"<div id="modules">{names}</div>"#),
                    )
                    .replace(
                        r#"<p id="usage"></p>"#,
                        &format!(r#"<p id="usage">{}</p>"#, esc(intro)),
                    )
                    .replace(
                        r#"<pre id="snippet"></pre>"#,
                        &format!(r#"<pre id="snippet">{}</pre>"#, esc(rust)),
                    );
            } else {
                let sample = json(&format!("dist/samples/{lib}.json"));
                html = html
                    .replace(r#"id="studio" hidden"#, r#"id="studio""#)
                    .replace(
                        "></textarea>",
                        &format!(">{}</textarea>", esc(text(&sample["html"]))),
                    );
            }
            pages.insert(format!("{mode}/{lib}"), html);
        }
    }
    pages
}
