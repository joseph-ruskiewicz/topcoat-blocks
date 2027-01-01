"""Publish per-module source references and standalone previews from the rendered gallery."""

import json
from pathlib import Path
import re
from textwrap import dedent


def foundation_examples():
    # The examples can contain arbitrary nested expressions. Use the closing
    # delimiter at the same indent as sample(), or the last one on a single line.
    source = Path("libraries/topcoat-foundations/site/src/foundations.rs").read_text()
    samples = {}
    pattern = r"^( +)sample\(([^\n]+\)$|.*?^\1\))"
    for _, call in re.findall(pattern, source, re.M | re.S):
        name, example = re.search(r'name: "(\w+)",(.*)', call[:-1], re.S).groups()
        samples[name] = dedent(example).strip()
    return samples


def foundation_assets(base):
    # Foundations bundles flat CSS rules and one initializer per interactive control.
    assets = base / "assets"
    site = base / "site/src"
    css = (assets / "foundations.css").read_text()
    rules = re.findall(r"([^{}]+)(\{[^{}]*\})", css)
    js = (assets / "foundations.js").read_text()
    helper = re.search(r"^  const all = .*", js, re.M)[0]
    loops = list(re.finditer(r'^  for .*? of all\("([^"]+)"\)\) \{.*?^  \}', js, re.M | re.S))
    demo = (site / "demo.js").read_text()
    snippets = re.split(r"^// Source: (.+)$", demo, flags=re.M)
    examples = {}
    for names, code in zip(snippets[1::2], snippets[2::2]):
        for key in names.split():
            examples.setdefault(key, []).append(code.strip())
    avatar_css = re.search(r"\.profile-avatar \{[^}]+\}", (site / "demo.css").read_text())[0]

    def collect(key):
        selectors = {".tf-" + key}
        if key in ("combobox", "select"):
            selectors.add(".tf-picker")
        if key == "slider":
            selectors.update({".tf-range", ".tf-range-pair"})
        if key in ("item", "empty"):
            selectors.update(re.findall(r"\.tf-" + key + r"-[\w-]+", css))
        if key == "input_otp":
            selectors.update({".tf-otp", ".tf-otp-boxes"})

        def matches(selector):
            return selectors.intersection(re.findall(r"\.tf-[\w-]+", selector))

        styles = [selector.strip() + body for selector, body in rules if matches(selector)]
        if key == "avatar":
            styles.append(avatar_css)
        if key == "sidebar":
            styles.extend(line for line in (site / "demo.css").read_text().splitlines()
                          if line.startswith("[data-demo-sidebar]") or line.startswith("[data-demo-sidebar="))
        scripts = []
        for loop in loops:
            if matches(loop[1]):
                scripts.append("(() => {\n" + helper + "\n" + loop[0] + "\n})();")
        if key in examples:
            scripts.extend(examples[key])
        return {"css": "\n".join(styles), "javascript": "\n\n".join(scripts),
                "demo": "\n\n".join(examples.get(key, []))}

    return collect


# Extra blocks imported directly by the first example, beyond registry dependencies.
EXAMPLE_BLOCKS = {
    "workflow_panel": ["workflow_canvas", "workflow_edge", "workflow_node"],
    "workflow_controls": ["workflow_canvas", "workflow_edge", "workflow_node"],
    "workflow_connection": ["workflow_canvas", "workflow_node"],
    "workflow_edge": ["workflow_canvas", "workflow_node"],
    "workflow_node": ["workflow_canvas"],
    "workflow_canvas": ["workflow_controls", "workflow_edge", "workflow_node"],
    "branch_picker": ["copy_button", "message"],
    "conversation": ["message"],
    "prompt_file_upload": ["prompt_input"],
    "chart_controls": ["bar_chart"],
    "chart_export": ["bar_chart"],
    "chart_legend": ["chart"],
}


def usage_guide(dist, lib, key):
    # The library guides end with links and sometimes separate multi-block tutorials.
    # Only single-component libraries can use the introductory guide verbatim.
    guide = (dist / "skills" / "topcoat-blocks" / "references" / f"{lib}.md").read_text()
    # Keep the integration checklist and template tutorials in the agent skill.
    intro, _, rest = guide.partition("## Add the component")
    install, _, example = rest.partition("## Page example")
    command = re.search(r"```sh\n(.*?)\n```", install, re.S)
    rust = re.search(r"```rust\n(.*?)\n```", example, re.S)
    if not command or f"topcoat-blocks add {key}" not in command[1] or not rust:
        raise ValueError(f"Missing usage for {key}")
    return {
        "usageIntro": intro.strip().split("\n\n")[-1],
        "usage": rust[1].strip(),
        "install": command[1].strip(),
        "setup": install[command.end():].strip(),
    }


def export_modules(dist, registry, index):
    block_examples = json.loads(Path("src/navigation.json").read_text())["blockExamples"]
    api_notes = json.loads(Path(__file__).with_name("component-api.json").read_text())
    gallery = (dist / "foundations.html").read_text()
    head = gallery.split("</head>", 1)[0]
    # Keep the rendered control, including Topcoat's runtime bindings, without the
    # gallery's own links, installation controls or unrelated examples.
    controls = dict(
        re.findall(
            r'<section class="fb-sample" id="(\w+)">.*?</h3>(.*?)<button type="button" class="fb-copy"',
            gallery,
            re.S,
        )
    )
    samples = foundation_examples()
    total = 0
    for lib, ids in registry.items():
        base = Path("libraries") / ("topcoat-" + lib)
        site = base / "site/src"
        folder = dist / "modules" / lib
        folder.mkdir(parents=True, exist_ok=True)
        if lib == "foundations":
            collect = foundation_assets(base)
        else:
            # Publish shared library assets once, fetched only on the Source tab.
            assets = {}
            for ext, lang in [("css", "css"), ("js", "javascript")]:
                path = base / "assets" / f"{lib}.{ext}"
                if path.exists():
                    assets[lang] = path.read_text()
            if assets:
                (folder / "_assets.json").write_text(json.dumps(assets))
        catalog = (
            (site / "catalog.rs").read_text() if lib in ("graph", "prompt") else ""
        )
        for key in ids + index[lib].get("builtins", []):
            local = "file_upload" if key == "prompt_file_upload" else key
            if lib == "foundations" and key.startswith("foundation_"):
                key = local = key.removeprefix("foundation_")  # Preserve the original explorer URL.
            path = base / "components" / (local + ".rs")
            if lib == "foundations" and not path.exists():
                path = site / "components" / (local + ".rs")
            source = path.read_text()
            # Ignore braces in doc comments when locating the function body.
            # Slice the original source so parameter docs remain copyable.
            masked = re.sub(r"^ *//[^\n]*", lambda m: " " * len(m[0]), source, flags=re.M)
            functions = [
                source[m.start():m.end()].rstrip()
                for m in re.finditer(r"^pub (?:async )?fn \w+[^{}]*(?=\{)", masked, re.M)
            ]
            reference = {
                "source": source,
                "api": functions,
                "description": index[lib]["summary"],
            }
            # The site also maintains richer, multi-paragraph Foundations guides.
            if note := api_notes.pop(f"{lib}/{key}", None):
                reference["apiNote"] = note
            if lib == "patterns":
                labels = block_examples[lib][key]
                examples = [(f"{key}_{i}", label) for i, label in enumerate(labels, 1)]
                snippets = [(label, (site / "examples" / f"{name}.rs").read_text().strip())
                            for name, label in examples]
                entry = (base / "registry.toml").read_text().split(f"[components.{key}]", 1)[1]
                reference.update(
                    description=re.search(r"^/// (.*)", source, re.M)[1],
                    usageIntro=json.loads((site / "usage.json").read_text())[key],
                    setup="Load crate::components::topcoat_patterns::CSS once alongside your theme. The CLI installs the controls used by this block.",
                    install=f"topcoat-blocks add {key}",
                    componentsUsed=json.loads(re.search(r"dependencies = (\[.*\])", entry)[1]),
                    examples=examples, usage=snippets[0][1], usageExamples=snippets[1:],
                )
            elif catalog:
                # The last component is followed by home and theme examples.
                # Stop at the end of this entry, even when no next entry exists.
                doc = catalog.split(f'name: "{local}",', 1)[1].split("\n    },", 1)[0]
                reference["description"] = json.loads(re.search(r'description: ("(?:\\.|[^"\\])*")', doc)[1])
                examples = re.findall(r'example!\(\s*(\w+),\s*"([^"]+)"', doc)
                reference["examples"] = examples
                if examples:
                    snippets = []
                    for filename, title in examples:
                        code = (site / "examples" / (filename + ".rs")).read_text()
                        if lib == "prompt":
                            code = re.sub(r"\bfile_upload::", "prompt_file_upload::", code)
                        imports = set(re.findall(r"(?:crate::components::|^    )(\w+)::", code, re.M))
                        if lib == "graph":
                            # The chart module re-exports component calls and their types.
                            imports = set(re.findall(r"\b(\w+)\s*\(", code))
                        related = sorted(imports.intersection(ids) - {key})
                        snippets.append((title, code, related))
                    reference["usage"] = snippets[0][1]
                    reference["usageExamples"] = snippets[1:]
                    reference["exampleBlocks"] = EXAMPLE_BLOCKS.get(key, [])
            elif lib == "select":
                reference["usage"] = (site / f"{key}.txt").read_text().strip()
                if key == "select":
                    reference["usageExamples"] = [
                        ("Combine three controls", (site / "usage.txt").read_text().strip())
                    ]
            elif lib != "foundations":
                if len(ids) != 1:
                    raise ValueError(f"Provide component-specific examples for {lib}")
                reference.update(usage_guide(dist, lib, key))
                variants = {
                    "tree": [("tree_default", "Project explorer"), ("tree_changes", "Changed files and diffs")],
                    "terminal": [("terminal_default", "Interactive console"), ("terminal_success", "Completed command"), ("terminal_failure", "Failed command"), ("terminal_stream", "Streaming command")],
                }.get(lib)
                if lib in block_examples:
                    names = block_examples[lib]
                    variants = list(zip([lib + "_default", lib + "_variant_1", lib + "_variant_2"], names))
                    dependencies = re.search(r"dependencies = (\[.*\])", (base / "registry.toml").read_text())
                    reference["componentsUsed"] = json.loads(dependencies[1])
                if variants:
                    reference["examples"] = variants
                    reference["usageExamples"] = [
                        (label, (site / (name + ".rs")).read_text()) for name, label in variants[1:]
                    ]
            if lib == "foundations":
                comments = re.search(
                    r"((?:///[^\n]*\n)+)(?:#\[[^\n]+\n)*pub async fn "
                    + re.escape(key)
                    + r"\(",
                    source,
                )
                reference["description"] = (
                    comments[1].splitlines()[0][3:].strip().replace("`", "")
                    if comments
                    else "Included with Topcoat UI."
                    if key not in ids
                    else "Part of the Foundations extensions."
                )
                reference["usage"] = samples[key]
                reference["assets"] = collect(key)
                if 'data-example="' in samples[key]:
                    variants = re.findall(
                        r'^( *)<div id="([\w-]+)" data-example="([^"]+)"[^>]*>\n(.*?)\n\1</div>',
                        samples[key], re.M | re.S,
                    )
                    if not variants:
                        raise ValueError(f"Missing {key} examples")
                    reference["examples"] = [(id, title) for _, id, title, _ in variants]
                    # The standalone gallery shows several examples together. Render only
                    # the default one in the iframe, even before its load event fires.
                    for example_id, _ in reference["examples"][1:]:
                        controls[key] = re.sub(
                            rf'<div id="{re.escape(example_id)}"(?= data-example=)(?![^>]* hidden)',
                            f'<div hidden id="{example_id}"',
                            controls[key],
                        )
                    reference["usage"] = "\n\n".join(
                        f"// {title}\n{dedent(code)}" for _, _, title, code in variants
                    )

                (folder / (key + ".html")).write_text(
                    head
                    + """<link rel="stylesheet" href="/dropdowns.css">
                    <style>body{margin:0}.fb-gallery{padding:0;display:grid;place-items:center;min-height:100vh}
                    .fb-sample{width:min(100%,420px);border:0}.fb-preview{min-height:0;flex-wrap:wrap;padding:12px}
                    #calendar.fb-sample{width:min(100%,690px)}
                    #field.fb-sample{width:min(100%,540px)}
                    #navigation_menu.fb-sample{width:min(100%,680px)}
                    </style></head><body><main class="fb-gallery">"""
                    + f'<section class="fb-sample" id="{key}">{controls[key]}</section></main></body></html>'
                )
            elif assets:
                reference["sharedAssets"] = True
            (folder / (key + ".json")).write_text(json.dumps(reference))
            total += 1
    if api_notes:
        raise ValueError(f"Unknown API references: {sorted(api_notes)}")
    print(f"Exported {total} module references")
