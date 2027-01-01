#!/bin/sh
# These demos need no runtime backend. Render each variant with its own Rust app.
set -eu
cd "$(dirname "$0")"
out="$PWD/dist"
mkdir -p "$out/_topcoat/assets"
cp static/dropdowns.css "$out/"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/static-demos}"
# Pass library names and template slugs for an incremental local export.
selected() {
    case " $wanted " in "  "|*" $1 "*) return 0 ;; *) return 1 ;; esac
}
wanted="$*"
for app in patterns foundations layout diff sheet map notify dock filters tour terminal code files pivot metrics report gantt whiteboard media pdf image signature comments presence activity sidebar tabs breadcrumbs agent artifacts reasoning pricing cart checkout inbox mentions reactions modal drawer popover markdown slides canvas databuilder query inspector heatmap gauge sparkline select datepicker color auth settings onboarding timeline; do
    selected "$app" || continue
    (
        cd "libraries/topcoat-$app/site"
        topcoat asset bundle
        cargo build --locked
        bin="$CARGO_TARGET_DIR/debug"
        RUST_BLOCKS_EXPORT=1 HOST=127.0.0.1 PORT=39284 "$bin/$app-demo" &
        server=$!
        trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
        sleep 1
        kill -0 "$server"
        url="http://127.0.0.1:39284/$app"
        mkdir -p "$out/$app"
        if [ "$app" = patterns ]; then
            cp ../assets/patterns.css "$out/$app/"
            for block in $(sed -n 's/^\[components\.\([a-z_]*\)\]$/\1/p' ../registry.toml); do
                curl --retry 6 --retry-connrefused --retry-delay 1 -fsS "$url?block=$block" -o "$out/$app/$block.html"
            done
            cp "$bin"/assets/*.css "$out/_topcoat/assets/"
            exit 0
        fi
        # Only Foundations still needs a gallery as input to the module exporter.
        if [ "$app" = foundations ]; then
            curl --retry 6 --retry-connrefused --retry-delay 1 -fsS "$url" -o "$out/$app.html"
        fi
        curl --retry 6 --retry-connrefused --retry-delay 1 -fsS "$url?embed=1" -o "$CARGO_TARGET_DIR/$app-embed.html"
        sed 's|</head>|<link rel="stylesheet" href="/dropdowns.css"></head>|' "$CARGO_TARGET_DIR/$app-embed.html" > "$out/$app-embed.html"
        for asset in "$app.css" "$app.js"; do
            curl -fsS "$url/$asset" -o "$out/$app/$asset"
        done
        if [ "$app" = foundations ]; then
            cp "src/demo.css" "$out/$app/demo.css"
        fi
        if [ "$app" = foundations ] || [ "$app" = layout ] || [ "$app" = notify ] || [ "$app" = terminal ]; then
            curl -fsS "$url/demo.js" -o "$out/$app/demo.js"
        fi
        if [ "$app" = media ]; then
            for asset in dunes.png drift.webm drift.vtt bells.wav; do
                curl -fsS "$url/$asset" -o "$out/media/$asset"
            done
        fi
        if [ "$app" = pdf ]; then
            cp "$out/../templates/document-review/THIRD-PARTY.txt" "$out/pdf/licenses.txt"
            for asset in brief.pdf reader.mjs worker.mjs writer.mjs; do
                curl -fsS "$url/$asset" -o "$out/pdf/$asset"
            done
        elif [ "$app" = image ]; then
            curl -fsS "$url/dunes.png" -o "$out/image/dunes.png"
        fi
        cp "$bin"/assets/*.css "$out/_topcoat/assets/"
    )
done

if selected studio-ide; then
    (
        cd templates/studio-ide/site
        topcoat asset bundle
        cargo build --locked
        bin="$CARGO_TARGET_DIR/debug"
        HOST=127.0.0.1 PORT=39284 "$bin/ide-demo" &
        server=$!
        trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
        sleep 1
        kill -0 "$server"
        mkdir -p "$out/ide"
        curl --retry 6 --retry-connrefused --retry-delay 1 -fsS http://127.0.0.1:39284/ide -o "$CARGO_TARGET_DIR/ide-standalone.html"
        sed 's|</head>|<script defer src="/example-tabs.js"></script></head>|' "$CARGO_TARGET_DIR/ide-standalone.html" > "$out/ide.html"
        for asset in studio.css studio.js; do
            curl -fsS "http://127.0.0.1:39284/ide/$asset" -o "$out/ide/$asset"
        done
        cp "$bin"/assets/*.css "$out/_topcoat/assets/"
    )
fi

if selected document-review; then
    (
        cd templates/document-review/site
        topcoat asset bundle
        cargo build --locked
        bin="$CARGO_TARGET_DIR/debug"
        HOST=127.0.0.1 PORT=39284 "$bin/review-demo" &
        server=$!
        trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
        sleep 1
        kill -0 "$server"
        mkdir -p "$out/review"
        curl --retry 6 --retry-connrefused --retry-delay 1 -fsS http://127.0.0.1:39284/review -o "$CARGO_TARGET_DIR/review-standalone.html"
        sed 's|</head>|<script defer src="/example-tabs.js"></script></head>|' "$CARGO_TARGET_DIR/review-standalone.html" > "$out/review.html"
        for asset in review.css review.js brief.pdf dunes.png; do
            curl -fsS "http://127.0.0.1:39284/review/$asset" -o "$out/review/$asset"
        done
        cp "$bin"/assets/*.css "$out/_topcoat/assets/"
    )
fi

if selected team-workspace; then
    (
        cd templates/team-workspace/site
        topcoat asset bundle
        cargo build --locked
        bin="$CARGO_TARGET_DIR/debug"
        HOST=127.0.0.1 PORT=39284 "$bin/workspace-demo" &
        server=$!
        trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
        sleep 1
        kill -0 "$server"
        mkdir -p "$out/workspace"
        curl --retry 6 --retry-connrefused --retry-delay 1 -fsS http://127.0.0.1:39284/workspace -o "$CARGO_TARGET_DIR/workspace-standalone.html"
        sed 's|</head>|<script defer src="/example-tabs.js"></script></head>|' "$CARGO_TARGET_DIR/workspace-standalone.html" > "$out/workspace.html"
        for asset in workspace.css workspace.js; do
            curl -fsS "http://127.0.0.1:39284/workspace/$asset" -o "$out/workspace/$asset"
        done
        cp "$bin"/assets/*.css "$out/_topcoat/assets/"
    )
fi

while read -r slug mod; do
    selected "$slug" || continue
    (
        cd "templates/$slug"/site
        topcoat asset bundle
        cargo build --locked
        bin="$CARGO_TARGET_DIR/debug"
        HOST=127.0.0.1 PORT=39284 "$bin/$mod-demo" &
        server=$!
        trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
        sleep 1
        kill -0 "$server"
        mkdir -p "$out/$mod"
        curl --retry 6 --retry-connrefused --retry-delay 1 -fsS http://127.0.0.1:39284/$mod -o "$CARGO_TARGET_DIR/$mod-standalone.html"
        sed 's|</head>|<script defer src="/example-tabs.js"></script></head>|' "$CARGO_TARGET_DIR/$mod-standalone.html" > "$out/$mod.html"
        for asset in "$mod.css" "$mod.js"; do
            curl -fsS "http://127.0.0.1:39284/$mod/$asset" -o "$out/$mod/$asset"
        done
        cp "$bin"/assets/*.css "$out/_topcoat/assets/"
    )
done < templates/apps.txt
