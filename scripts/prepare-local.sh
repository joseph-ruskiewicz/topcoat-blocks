#!/bin/sh
# Prepare the same static demos and source references used by the public site.
set -eu
cd "$(dirname "$0")/.."
mkdir -p dist/_topcoat/assets
cp static/registry.js dist/
python3 package-templates.py
python3 package-skills.py
python3 export-examples.py
# Only the rendered pages are used locally. Skip debug symbols for the exporters.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
sh export-demos.sh
python3 scripts/build-docs.py
