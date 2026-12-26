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
        if key == "slider":
            selectors.add(".tf-range")
        if key == "input_otp":
            selectors.update({".tf-otp", ".tf-otp-boxes"})

        def matches(selector):
            return selectors.intersection(re.findall(r"\.tf-[\w-]+", selector))

        styles = [selector.strip() + body for selector, body in rules if matches(selector)]
        if key == "avatar":
            styles.append(avatar_css)
        scripts = []
        for loop in loops:
            if matches(loop[1]):
                scripts.append("(() => {\n" + helper + "\n" + loop[0] + "\n})();")
        if key in examples:
            scripts.extend(examples[key])
        return {"css": "\n".join(styles), "javascript": "\n\n".join(scripts)}

    return collect


# Extra blocks imported directly by the first example, beyond registry dependencies.
EXAMPLE_BLOCKS = {
    "branch_picker": ["copy_button", "message"],
    "conversation": ["message"],
    "prompt_file_upload": ["prompt_input"],
    "chart_legend": ["chart"],
}


def usage_guide(dist, lib, key):
    # The library guides end with links and sometimes separate multi-block tutorials.
    # Only single-component libraries can use the introductory guide verbatim.
    guide = (dist / "skills" / "topcoat-blocks" / "references" / f"{lib}.md").read_text()
    guide = guide.partition("[Documentation and demo]")[0].strip()
    if f"topcoat-blocks add {key}" not in guide or "```rust" not in guide:
        raise ValueError(f"Missing usage for {key}")
    return guide


def export_modules(dist, registry, index):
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
            functions = re.findall(
                r"^pub (?:async )?fn \w+[^{};]*?(?=\s*\{)", source, re.M
            )
            reference = {
                "source": source,
                "api": functions,
                "description": index[lib]["summary"],
            }
            if catalog:
                # The last component is followed by home and theme examples.
                # Stop at the end of this entry, even when no next entry exists.
                doc = catalog.split(f'name: "{local}",', 1)[1].split("\n    },", 1)[0]
                reference["description"] = re.search(r'description: "([^"]+)"', doc)[1]
                examples = re.findall(r'example!\(\s*(\w+),\s*"([^"]+)"', doc)
                reference["examples"] = examples
                if examples:
                    reference["usage"] = (
                        site / "examples" / (examples[0][0] + ".rs")
                    ).read_text()
                    if key == "prompt_file_upload":
                        reference["usage"] = reference["usage"].replace(
                            "file_upload::{", "prompt_file_upload::{"
                        )
                    reference["exampleBlocks"] = EXAMPLE_BLOCKS.get(key, [])
            elif lib == "select":
                reference["usage"] = (site / f"{key}.txt").read_text().strip()
            elif lib != "foundations":
                if len(ids) != 1:
                    raise ValueError(f"Provide component-specific examples for {lib}")
                reference["usageGuide"] = usage_guide(dist, lib, key)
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
                if key in ("input", "input_otp", "input_group", "field", "button", "button_group", "toggle", "toggle_group", "checkbox", "checkbox_group", "radio_group", "switch"):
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
                if key == "avatar":
                    reference["usageCss"] = reference["assets"]["css"]
                (folder / (key + ".html")).write_text(
                    head
                    + """<link rel="stylesheet" href="/dropdowns.css">
                    <style>body{margin:0}.fb-gallery{padding:0;display:grid;place-items:center;min-height:100vh}
                    .fb-sample{width:min(100%,420px);border:0}.fb-preview{min-height:0;flex-wrap:wrap;padding:12px}
                    #field.fb-sample{width:min(100%,540px)}
                    #navigation_menu.fb-sample{width:min(100%,680px)}
                    </style></head><body><main class="fb-gallery">"""
                    + f'<section class="fb-sample" id="{key}">{controls[key]}</section></main></body></html>'
                )
            elif assets:
                reference["sharedAssets"] = True
            (folder / (key + ".json")).write_text(json.dumps(reference))
            total += 1
    print(f"Exported {total} module references")
