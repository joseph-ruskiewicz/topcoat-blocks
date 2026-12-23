"""Read the library sources shared by the demos and the offline CLI."""
from pathlib import Path
import re
from hashlib import sha256

ROOT = Path(__file__).resolve().parents[1]


def load_catalog():
    registry = {}
    components = {}
    manifest = ["version = 1"]
    for library in sorted((ROOT / "libraries").glob("topcoat-*")):
        name = library.name.removeprefix("topcoat-")
        registry[name] = []
        text = (library / "registry.toml").read_text()
        customized = {}
        if name == "foundations":
            # Topcoat records the upstream digest at installation. Use it both
            # to detect missing entries and to protect edited files on adoption.
            state = (library / "site/components.toml").read_text()
            for module, digest in re.findall(
                r'\[registries\.topcoat\.components\.(\w+)\]\nhash = "sha256:([a-f0-9]{64})"', state
            ):
                path = f"site/src/components/{module}.rs"
                if sha256((library / path).read_bytes()).hexdigest() != digest:
                    customized["foundation_" + module if f"[components.foundation_{module}]" in text else module] = (path, digest)
        for section in re.split(r"(?m)^\[components\.", text)[1:]:
            local = section.split("]", 1)[0]
            source, upstream = customized.pop(local, (f"components/{local}.rs", None))
            if f'source = "{source}"' not in section:
                raise ValueError(f"Expected {source} in {library}")
            # Upload and Prompt each have a file_upload component.
            key = "prompt_file_upload" if (name, local) == ("prompt", "file_upload") else local
            if key in components:
                raise ValueError(f"Duplicate component: {key}")
            registry[name].append(key)
            components[key] = dict(library=name, source=(library / source).read_text())
            if upstream:
                components[key]["upstream"] = upstream
            section = section.replace(local + "]", key + "]", 1)
            manifest.append("[components." + section.replace(source, f"components/{key}.rs").strip())
        if customized:
            raise ValueError(f"Missing customized Foundations modules: {list(customized)}")
        if not registry[name]:
            raise ValueError(f"No components in {library}")
    return registry, components, "\n\n".join(manifest) + "\n"


def helper_files(library):
    # Existing apps store assets beside mod.rs. Keep installed paths and hashes stable.
    files = {}
    for directory in ("helpers", "assets"):
        for path in sorted((library / directory).glob("*")):
            if path.name.startswith("."):
                continue
            if path.name in files:
                raise ValueError(f"Duplicate helper or asset: {path}")
            text = path.read_bytes().decode()
            if directory == "helpers":
                text = re.sub(r'(include_(?:str|bytes)!\(")\.\./assets/', r'\1', text)
            files[path.name] = text
    return files
