"""Index the published registry and bundle browser demos for the sandbox."""

from pathlib import Path
from html.parser import HTMLParser
import json
import re
from base64 import b64encode
from explorer import export_modules

dist = Path("dist")
registry = json.loads(
    (dist / "registry.js").read_text().split(" = ", 1)[1].strip().rstrip(";")
)
out = dist / "samples"
out.mkdir(exist_ok=True)
index = {}


class Assets(HTMLParser):
    def __init__(self):
        super().__init__()
        self.files = {"css": [], "js": []}

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        for key, path in [("css", attrs.get("href", "")), ("js", attrs.get("src", ""))]:
            if (
                tag in ("link", "script")
                and (path.startswith("/" + name + "/") or path == "/dropdowns.css")
                and path.endswith("." + key)
            ):
                self.files[key].append((dist / path[1:]).read_text())


for name, components in registry.items():
    skill = (dist / "skills" / "topcoat-blocks" / "references" / (name + ".md")).read_text()
    description = re.search(r"^description: (.*)", skill, re.M)[1].strip('"')
    description = (
        re.split(r" in Rust (?:apps|applications) using ", description)[0].rstrip(".")
        + "."
    )
    code = {"graph": "forecast", "prompt": "prompt"}.get(name, "topcoat-" + name)
    assert (dist / "code" / (code + ".html")).is_file(), name
    page = dist / (name + "-embed.html")
    # PDF needs a module worker and network access. Keep its full demo separate.
    editable = page.is_file() and name != "pdf"
    index[name] = {"summary": description, "source": code, "editable": editable}
    if name == "foundations":
        manifest = Path("libraries/topcoat-foundations/site/components.toml").read_text()
        installed = re.findall(r"\[registries\.topcoat\.components\.(\w+)\]", manifest)
        index[name]["builtins"] = [key for key in installed
                                   if key not in components and "foundation_" + key not in components]
    if not editable:
        continue
    text = page.read_text()
    assets = Assets()
    assets.feed(text)
    body = re.search(r"<body[^>]*>(.*?)</body>", text, re.S)[1]
    sample = {key: "\n".join(parts) for key, parts in assets.files.items()}
    if name in ("media", "image"):
        sample["assets"] = {}
        for ext, mime in [
            ("png", "image/png"),
            ("vtt", "text/vtt"),
            ("wav", "audio/wav"),
            ("webm", "video/webm"),
        ]:
            for file in (dist / name).glob("*." + ext):
                key = "/" + str(file.relative_to(dist))
                if key in body:
                    sample["assets"][key] = (
                        f"data:{mime};base64," + b64encode(file.read_bytes()).decode()
                    )
    sample["html"] = re.sub(
        r"><(?=(?:section|div|label|input|button|h\d|main|table|tr|/main|/section)\b)",
        ">\n<",
        body,
    )
    (out / (name + ".json")).write_text(json.dumps(sample))
for lib in json.loads(Path("src/navigation.json").read_text())["blockExamples"]:
    index[lib]["block"] = True
(dist / "docs-index.json").write_text(json.dumps(index, ensure_ascii=False))
print(
    f"Indexed {len(index)} libraries and {sum(x['editable'] for x in index.values())} editable examples"
)
export_modules(dist, registry, index)
