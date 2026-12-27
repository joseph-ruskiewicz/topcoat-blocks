"""Compile the rendered Usage tabs. Run with a local server and the Topcoat CLI on PATH."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def generate(snippets, src):
    modules = []
    for path in sorted(snippets.glob("*.json")):
        key = path.stem.replace("-", "_")
        blocks = json.loads(path.read_text())
        imports = ""
        if key.startswith("foundations_"):
            imports = blocks.pop(0)
            assert imports.startswith("use ") and blocks, path
        if key == "grid_data_grid":
            # The CSV follow-up uses the columns and params from the page example.
            page, export = blocks
            assert "view! {" in page
            blocks = [page.replace("view! {", export + "\nview! {", 1)]
        for index, code in enumerate(blocks):
            name = f"{key}_{index}"
            if imports:
                code = f"{imports}\nview! {{\n{code}\n}}"
            if "fn example(" not in code:
                # Page fragments assume a Topcoat handler with cx and view! in scope.
                today = ", today: time::Date" if key == "calendar_date_range_picker" else ""
                code = f"""use topcoat::view::view;
async fn example(cx: &topcoat::context::Cx{today}) -> topcoat::Result<impl topcoat::view::View> {{
    Ok({{
{code}
    }})
}}
"""
            (src / f"{name}.rs").write_text(code)
            modules.append(f"mod {name};")
    assert modules
    (src / "main.rs").write_text(
        "#![allow(dead_code, unused_imports, unused_variables)]\nmod components;\n"
        + "\n".join(modules) + "\nfn main() {}\n"
    )
    print(f"Checking {len(modules)} examples in isolated Rust modules", flush=True)


def main(base):
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    # Use the workspace installer so unreleased layout changes are tested too.
    cli_target = target / "usage-cli"
    subprocess.run(["cargo", "build", "--locked", "--target-dir", cli_target,
                    "--manifest-path", ROOT / "crates/topcoat-blocks/Cargo.toml"], check=True)
    installer = cli_target / "debug" / ("topcoat-blocks.exe" if os.name == "nt" else "topcoat-blocks")
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        work = Path(tmp)
        snippets = work / "snippets"
        snippets.mkdir()
        subprocess.run(["node", "tests/component-previews.cjs", base, "--tabs"],
                       cwd=ROOT, env=dict(os.environ, USAGE_DIR=str(snippets)), check=True)
        # Keep CLI skill updates inside the test app's temporary home.
        env = os.environ.copy()
        env.setdefault("CARGO_HOME", str(Path.home() / ".cargo"))
        env.setdefault("RUSTUP_HOME", str(Path.home() / ".rustup"))
        env["HOME"] = tmp
        env["CARGO_TARGET_DIR"] = str(target / "usage-build")
        subprocess.run(["topcoat", "new", "demo", "--minimal", "--ui", "--interaction",
                        "topcoat", "--tailwind", "--icons", "iconify", "--no-git"],
                       cwd=work, env=env, check=True)
        app = work / "demo"
        subprocess.run([installer, "add", "all"], cwd=app, env=env, check=True)
        subprocess.run(["topcoat", "ui", "add", "alert", "kbd"], cwd=app, env=env, check=True)
        assert (app / "src/components/chart/mod.rs").exists()
        assert not (app / "src/components/bar_chart.rs").exists()
        generate(snippets, app / "src")
        subprocess.run(["cargo", "build", "--locked"], cwd=app, env=env, check=True)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:4000")
