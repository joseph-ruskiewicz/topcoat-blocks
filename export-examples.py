"""Publish only the Rust and JavaScript used by the homepage demos."""
import json
import re
from html import escape
from pathlib import Path
from textwrap import dedent


def read(path):
    return Path(path).read_text(encoding="utf-8")


def section(source, start, end):
    begin = source.index(start)
    return dedent(source[begin:source.index(end, begin)]).strip()


template_apps = dict(line.split() for line in Path("templates/apps.txt").read_text().splitlines())

languages = {
    suffix: language
    for language, suffixes in {
        "ada": "ada adb ads", "nasm": "asm nasm", "basic": "bas", "batch": "bat cmd",
        "clojure": "clj cljs cljc edn", "cmake": "cmake", "cobol": "cob cbl",
        "csv": "csv", "d": "d", "dart": "dart", "diff": "diff patch", "docker": "dockerfile",
        "elixir": "ex exs", "erlang": "erl hrl", "fsharp": "fs fsx fsi",
        "fortran": "f f90 f95 f03", "gradle": "gradle", "graphql": "graphql gql",
        "groovy": "groovy", "handlebars": "hbs handlebars", "haskell": "hs lhs",
        "hcl": "tf hcl tfvars", "http": "http rest", "ini": "ini cfg",
        "json5": "json5", "julia": "jl", "latex": "tex latex", "less": "less",
        "lisp": "lisp lsp", "lua": "lua", "makefile": "mk", "matlab": "m",
        "mermaid": "mmd mermaid", "nim": "nim", "objectivec": "mm", "ocaml": "ml mli",
        "pascal": "pas", "perl": "pl pm", "php": "php phtml", "powershell": "ps1 psm1",
        "protobuf": "proto", "r": "r", "regex": "regex", "sass": "sass",
        "scala": "scala sc", "scheme": "scm", "scss": "scss", "solidity": "sol",
        "vbnet": "vb", "wasm": "wat", "zig": "zig",
        "bash": "sh bash", "c": "c h", "cpp": "cpp cc cxx hpp", "csharp": "cs",
        "css": "css", "go": "go", "html": "html htm", "java": "java",
        "js": "js mjs cjs", "json": "json", "jsx": "jsx", "kotlin": "kt kts",
        "markdown": "md markdown", "python": "py", "ruby": "rb", "rust": "rs",
        "sql": "sql", "swift": "swift", "toml": "toml", "tsx": "tsx",
        "typescript": "ts mts cts", "xml": "xml svg", "yaml": "yaml yml",
    }.items()
    for suffix in suffixes.split()
}


def detect_language(label):
    if label.startswith("JavaScript"):
        return "js"
    name = Path(label).name.lower()
    special = {"dockerfile": "docker", "makefile": "makefile", "cmakelists.txt": "cmake",
               "nginx.conf": "nginx", "gemfile": "ruby", "rakefile": "ruby"}
    if name in special:
        return special[name]
    suffix = Path(name).suffix.lstrip(".")
    # The untitled view! snippets in the gallery are Rust.
    return languages.get(suffix, "plain") if suffix else "rust"


def publish(slug, title, files):
    panels = []
    for label, code in files:
        language = detect_language(label)
        panels.append(f"""<section>
        <h2>{escape(label)}</h2>
        <pre tabindex="0"><code data-language="{language}">{escape(code.strip())}</code></pre>
        </section>""")
    back = "/" + slug[8:] if slug.startswith("topcoat-") else "/#" + ("examples" if slug in ("versions","calendar-example") else slug)
    if slug == "sales-dashboard":
        back = "/dashboard"
    if slug in template_apps:
        back = "/" + slug
    if slug == "team-workspace":
        back = "/workspace"
    if slug == "document-review":
        back = "/review"
    if slug == "studio-ide":
        back = "/ide"
    if slug.startswith("prompt-"):
        back = "/prompt/showcase" if slug == "prompt-showcase" else "/prompt/full/" + slug[7:]
    out = Path("dist/code")
    out.mkdir(exist_ok=True)
    (out / f"{slug}.html").write_text(f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<link rel="stylesheet" href="/dropdowns.css">
<title>{title} source · Topcoat Blocks</title>
<style>
body{{font:16px/1.5 system-ui;margin:32px auto;max-width:960px;padding:0 16px;color:#202224}}
a{{color:#ac3505}}h1{{letter-spacing:-.04em}}h2{{font-size:16px;display:flex;gap:8px;flex-wrap:wrap;overflow-wrap:anywhere;align-items:center}}
section{{margin:36px 0}}button,select{{cursor:pointer;background:white;border:1px solid #ccd1d4;border-radius:7px;padding:6px 12px}}
h2 .tb-language, h2 button:only-child{{margin-left:auto}}
pre{{overflow:auto;padding:20px;background:#192226;color:#edf4ef;border-radius:12px;font:14px/1.6 monospace}}
</style></head><body>
<a href="{back}">← Topcoat Blocks</a><h1>{title}</h1>
<p>Install components with <a href="https://crates.io/crates/topcoat-blocks-cli">topcoat-blocks-cli</a>.
<a href="/topcoat-blocks">Build an install command</a>.</p>
{''.join(panels)}
<script src="/code-block.js"></script>
<script type="module">
import {{ languagePicker }} from "/language-picker.js";
for (const code of document.querySelectorAll("code[data-language]")) {{
  const block = TopcoatCode.upgrade(code.parentElement, code.dataset.language);
  const picker = languagePicker(block.querySelector("code"));
  if (picker) block.closest("section").querySelector("h2").append(picker);
}}
</script></body></html>""", encoding="utf-8")


# Expose the same select implementation to dynamically mounted code panels.
Path("dist/search-select.js").write_text(
    read("libraries/topcoat-select/assets/select.js")
    + "\nexport { mountSearchSelect };\n"
    + f"export const extensions = {json.dumps(languages)};\n",
    encoding="utf-8",
)

main = read("src/main.rs")
js = read("static/demo.js")
data = ("src/data.rs", read("src/data.rs"))
selector = js.splitlines()[0] + "\n"
publish("prompt", "Chat with charts", [
    ("Rust · inside view!", section(main, '        <section class="demo" id="prompt">', '        grid::daily_metrics()')),
    ("Rust · comparison charts", section(main, "#[component]\nasync fn comparison", "#[page]")),
    ("JavaScript · prompts and chart controls", js[:js.index("const choices =")]),
    data,
])
publish("grid", "Daily metrics", [
    ("src/grid.rs", read("src/grid.rs")),
    ("JavaScript · grid controls", selector + js[js.index("function setupMetrics"):]),
    data,
])
publish("versions", "Answer picker", [
    ("src/examples/versions.rs", read("src/examples/versions.rs")),
    ("JavaScript · answer controls", section(js, "const versions =", "// Static hosting")),
])
publish("calendar-example", "Date ranges", [
    ("Rust · inside view!", section(read("src/examples.rs"), '                <form method="get" action="/calendar">', '            </div>')),
])

# Public demo routes. Include only files that implement the example.
libraries = "patterns foundations grid calendar flow forms kanban editor tree timeline command layout upload diff sheet map notify dock filters tour terminal code files pivot metrics report gantt whiteboard media pdf image signature comments presence activity sidebar tabs breadcrumbs agent artifacts reasoning pricing cart checkout inbox mentions reactions modal drawer popover markdown slides canvas databuilder query inspector heatmap gauge sparkline select datepicker color auth settings onboarding"
for name in libraries.split():
    local = Path("libraries") / ("topcoat-" + name)
    root = local / "site/src"
    paths = [name + ".rs", "demo.js", "demo.css", "project.js"]
    files = [(path, read(root / path)) for path in paths if (root / path).is_file()]
    assert files and files[0][0] == name + ".rs"
    if local.is_dir():
        for directory in [root/"components", local/"components", local/"helpers", local/"assets"]:
            files.extend((str(path.relative_to(local)),read(path)) for path in sorted(directory.glob("*")) if path.suffix in {".rs", ".css", ".js", ".txt"})
    if name == "calendar":
        files.append(("Date range form", section(read("src/examples.rs"),
                     '                <form method="get" action="/calendar">', '            </div>')))
    publish("topcoat-" + name, "Topcoat " + ("PDF" if name == "pdf" else name.title()), files)

for slug, name in (("forecast", "block_chart_answer"), ("ranked", "block_ranked_bars"),
                   ("season", "block_season")):
    publish(slug, name.replace("_", " ").title(), [
        (name + ".rs", read("src/examples/" + name + ".rs")),
    ])

# Full-page versions of the public Prompt examples run outside the docs shell.
prompt = Path("libraries/topcoat-prompt/site/src")
for slug, module in re.findall(r'slug: "([a-z-]+)",\s*example: example!\(\s*(\w+),',
                               read(prompt / "catalog.rs")):
    publish("prompt-" + slug, slug.replace("-", " ").title(), [
        (module + ".rs", read(prompt / "examples" / (module + ".rs"))),
    ])
for slug, files in [("live", ["live/view.rs", "live/chat.rs"]),
                    ("showcase", ["showcase.rs", "showcase/player.js", "showcase/style.css"])]:
    publish("prompt-" + slug, "Prompt " + slug.title(), [(f, read(prompt / f)) for f in files])

workspace = Path("templates/team-workspace/site/src")
publish("team-workspace", "Team workspace", [
    (file, read(workspace / file))
    for file in ("workspace.rs", "workspace.js", "relay.rs", "init.js", "workspace.css", "main.rs")
])

review = Path("templates/document-review/site/src")
publish("document-review", "Document review", [
    (file, read(review / file))
    for file in ("review.rs", "review.js", "review.css", "pdf.rs", "main.rs")
])

ide = Path("templates/studio-ide/site/src")
publish("studio-ide", "Studio IDE", [
    (file, read(ide / file))
    for file in ("ide.rs", "bootstrap.js", "studio.js", "studio.css", "main.rs")
])

dashboard = Path("templates/sales-dashboard/site")
publish("sales-dashboard", "Sales dashboard", [
    (file, read(dashboard / file))
    for file in ("src/dashboard.rs", "src/main.rs", "styles.css", "Cargo.toml")
])

for slug, mod in template_apps.items():
    directory = Path("templates") / slug / "site/src"
    publish(slug, slug.replace("-", " ").capitalize(), [
        (file, read(directory / file))
        for file in (mod + ".rs", mod + ".js", mod + ".css", "main.rs")
    ])
