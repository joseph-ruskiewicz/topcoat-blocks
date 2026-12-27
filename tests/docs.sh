#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
TOPCOAT_EXPORT=1 TOPCOAT_PAGE_OUTPUT=dist target/debug/topcoat-blocks
python3 tests/install-docs.py
python3 tests/site-controls.py
python3 tests/skills.py
port=${PORT:-39765}
base="http://127.0.0.1:$port"
log=$(mktemp)
python3 scripts/preview-docs.py "$port" >"$log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; unlink "$log"' EXIT
sleep 1
kill -0 "$server"
node tests/catalog.cjs "$base"
node tests/book.cjs "$base"
node tests/installer.cjs "$base/topcoat-blocks"
STATIC_ONLY=1 node tests/skill-commands.cjs "$base"
STATIC_ONLY=1 node tests/examples.cjs "$base"
for test in libraries/topcoat-*/tests/demo.cjs; do
    name=${test#libraries/topcoat-}
    test -f "dist/${name%%/*}-embed.html" || continue
    node "$test" "$base/${name%%/*}"
done
sh tests/install-skills.sh
