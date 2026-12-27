#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
PYTHONPATH=scripts python3 - <<'PY'
import gzip
import json
from pathlib import Path
from catalog import helper_files, load_catalog

registry, components, manifest = load_catalog()
assert len(registry) == 66 and len(components) == 179
with gzip.open("crates/topcoat-blocks/catalog.json.gz") as catalog:
    bundle = json.load(catalog)
assert bundle["registry"] == registry
assert bundle["components"] == components
assert bundle["manifest"] == manifest
assert Path("static/registry.js").read_text() == "const registry = " + json.dumps(registry, indent=2) + ";\n"
for name in registry:
    library = Path("libraries") / ("topcoat-" + name)
    assert not (library / "crates").exists(), library
    assert helper_files(library) == bundle["helpers"].get(name, {}), name
    assert (library / "LICENSE").read_text() == bundle["licenses"][name], name
    modules = (library / "site/src" / ("charts.rs" if name == "graph" else "components.rs")).read_text()
    for path in (library / "components").glob("*.rs"):
        assert f'#[path = "../../components/{path.name}"]' in modules, path
        assert f'source = "components/{path.name}"' in (library / "registry.toml").read_text(), path
print("Verified 66 libraries and 179 components against the site and CLI")
PY
