"""Build the production route table and use it in the static preview server."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]


def config():
    result = json.loads((root / "vercel/config.json").read_text())
    # Match only libraries we exported. Unrecognized query values use the
    # default page for that tool, just as they do in the local Rust router.
    index = json.loads((root / "dist/docs-index.json").read_text())
    rules = []
    for name, item in index.items():
        modes = "docs|playground|themes" if item["editable"] else "docs"
        rules.append({
            "src": f"^/({modes})/?$",
            "has": [{"type": "query", "key": "library", "value": name}],
            "dest": f"/pages/library/$1/{name}.html",
        })
    result["routes"][:0] = rules
    return result


if __name__ == "__main__":
    print(json.dumps(config(), indent=2))
