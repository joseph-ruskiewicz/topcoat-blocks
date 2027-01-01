#!/bin/sh
# Assemble the homepage and static library demos, templates and twelve Rust functions in one Build Output API v3 deployment.
set -eu
cd "$(dirname "$0")"
apps="graph prompt grid calendar flow forms kanban editor tree command upload"
if [ "${1:-}" != --assemble-only ]; then
    sh scripts/build-dashboard.sh
    sh export.sh
    sh export-demos.sh
    for app in $apps; do
        "libraries/topcoat-$app/scripts/build-vercel.sh"
    done
fi
test -s dist/index.html
test -s dist/patterns/patterns.css
for block in $(sed -n 's/^\[components\.\([a-z_]*\)\]$/\1/p' libraries/topcoat-patterns/registry.toml); do
    test -s "dist/patterns/$block.html"
done
python3 package-skills.py
python3 scripts/build-docs.py
TOPCOAT_EXPORT=1 TOPCOAT_PAGE_OUTPUT=dist target/debug/topcoat-blocks
for demo in foundations layout diff sheet map notify dock filters tour terminal code files pivot metrics report gantt whiteboard media pdf image signature comments presence activity sidebar tabs breadcrumbs agent artifacts reasoning pricing cart checkout inbox mentions reactions modal drawer popover markdown slides canvas databuilder query inspector heatmap gauge sparkline select datepicker color auth settings onboarding timeline; do
    test -s "dist/$demo-embed.html"
    test -s "dist/$demo/$demo.js"
    test -s "dist/$demo/$demo.css"
done
for asset in dunes.png drift.webm drift.vtt bells.wav; do test -s "dist/media/$asset"; done
test -s dist/notify/demo.js
test -s dist/terminal/demo.js
for asset in pdf/licenses.txt pdf/brief.pdf pdf/reader.mjs pdf/worker.mjs pdf/writer.mjs image/dunes.png review.html review/review.js review/review.css review/brief.pdf review/dunes.png document-review.zip; do
    test -s "dist/$asset"
done
for asset in workspace.html workspace/workspace.js workspace/workspace.css team-workspace.zip; do
    test -s "dist/$asset"
done
while read -r slug mod; do
    for file in "$mod.html" "$mod/$mod.js" "$mod/$mod.css" "$slug.zip" "code/$slug.html"; do
        test -s "dist/$file"
    done
done < templates/apps.txt
test -s dist/ide.html
test -s dist/ide/studio.js
test -s dist/ide/studio.css
test -s dist/studio-ide.zip
test -s dist/sales-dashboard.zip
mkdir -p .vercel
out=$(mktemp -d .vercel/build.XXXXXX)
mkdir -p "$out/static/_topcoat/assets"
python3 scripts/routes.py > "$out/config.json"
# Exclude the gallery build input and any standalone pages from older exports.
python3 - "$out/static" <<'PYTHON'
import json, shutil, sys
from pathlib import Path

libraries = json.loads(Path("dist/registry.js").read_text().split(" = ", 1)[1].strip().rstrip(";"))
retired = {name + ".html" for name in libraries}
shutil.copytree("dist", sys.argv[1], dirs_exist_ok=True,
                ignore=lambda directory, names: retired if directory == "dist" else set())
PYTHON
cp libraries/topcoat-graph/docs/images/social-preview.png "$out/static/graph-social-preview.png"
for app in $apps dashboard; do
    executable="$app-demo"
    bin="libraries/topcoat-$app/target/x86_64-unknown-linux-musl/release"
    if [ "$app" = dashboard ]; then bin="templates/sales-dashboard/target/x86_64-unknown-linux-musl/release"; fi
    test -x "$bin/$executable"
    test -s "$bin/assets/manifest.toml"
    fn="$out/functions/$app.func"
    mkdir -p "$fn/assets"
    cp vercel/rust.json "$fn/.vc-config.json"
    cp "$bin/$executable" "$fn/executable"
    cp "$bin/assets/manifest.toml" "$fn/assets/"
    for asset in "$bin"/assets/*; do
        case "$asset" in
            */manifest.toml) continue ;;
        esac
        cp "$asset" "$out/static/_topcoat/assets/"
    done
done
if [ -d .vercel/output ]; then
    mv .vercel/output "$out.previous"
fi
mv "$out" .vercel/output
