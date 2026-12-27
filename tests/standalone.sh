#!/bin/sh
# Exercise the actual packaged executable and the stock Topcoat CLI in a clean app.
set -eu
cd "$(dirname "$0")/.."
root=$PWD
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
cargo install --locked --path crates/topcoat-blocks --root "$temp" --target-dir "$temp/build" --debug
# Keep the CLI's automatic shared skill refresh inside the test directory.
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export PATH="$temp/bin:$PATH" HOME="$temp"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/registry-test}"
cd "$temp"
topcoat new demo --minimal --ui --interaction topcoat --tailwind --icons iconify --no-git
cd demo
topcoat ui add input
cp src/components/input.rs ../original.rs
printf '\n// local edit\n' >> src/components/input.rs
if topcoat-blocks add input checkbox; then exit 1; fi
grep -q 'local edit' src/components/input.rs
test ! -f src/components/checkbox.rs
cp ../original.rs src/components/input.rs
topcoat-blocks add input alert-dialog sheet
if grep -Eq "password_toggle|copy_button" src/components/input.rs; then exit 1; fi
test ! -f src/components/topcoat_foundations/foundations.js
grep -q close_on_backdrop src/components/dialog.rs
test "$(grep -c '^pub mod input;' src/components.rs)" = 1
topcoat-blocks update input
topcoat-blocks remove alert_dialog
test -f src/components/dialog.rs
topcoat-blocks remove sheet input
cmp ../original.rs src/components/input.rs
test ! -f src/components/dialog.rs
topcoat-blocks add checkbox_group radio_group switch field
grep -q 'indeterminate: bool' src/components/checkbox.rs
grep -q 'tf-checkbox_group' src/components/topcoat_foundations/foundations.js
grep -q 'field_choice' src/components/field.rs
test -f src/components/label.rs
cargo check --quiet
topcoat-blocks remove checkbox_group switch field
grep -q tf-radio_group src/components/topcoat_foundations/foundations.js
topcoat-blocks remove radio_group
topcoat-blocks add toggle_group
test -f src/components/toggle.rs
grep -q ToggleGroupMode src/components/toggle_group.rs
grep -q tf-toggle_group src/components/topcoat_foundations/foundations.js
topcoat-blocks remove toggle_group
test ! -f src/components/toggle.rs
topcoat-blocks add calendar combobox
test -f src/components/foundation_select.rs
grep -q tf-picker src/components/topcoat_foundations/foundations.js
grep -q tf-calendar src/components/topcoat_foundations/foundations.js
cargo check --quiet
topcoat-blocks remove calendar combobox
test ! -f src/components/foundation_select.rs
topcoat-blocks add topcoat-foundations
grep -q IconXs src/components/button.rs
grep -q button_group_separator src/components/button_group.rs
test -f src/components/foundation_select.rs
grep -q input_group_password_toggle src/components/input_group.rs
grep -q input_group_copy_button src/components/input_group.rs
cargo check --quiet
topcoat-blocks remove topcoat-foundations
cmp ../original.rs src/components/input.rs
topcoat-blocks add data-grid bar-chart
test -f src/components/topcoat_grid/grid.js
test -f src/components/select.rs
test -f src/components/chart_axis.rs
test -f src/components/chart_plot.rs
test -f src/components/chart_label.rs
test -f src/components/chart_reference.rs
test ! -f src/components/line_chart.rs
cargo check --quiet
topcoat-blocks add select
test -f src/components/select.rs
test ! -f src/components/dropdown.rs
topcoat-blocks add dropdown
topcoat-blocks remove select
test -f src/components/dropdown.rs
# Grid still requires Select after its direct request is removed.
test -f src/components/select.rs
topcoat-blocks remove data-grid
test ! -f src/components/select.rs
topcoat-blocks add topcoat-select
test -f src/components/search_select.rs
test -f src/components/select.rs
topcoat-blocks add composed_chart scatter_chart radar_chart radial_bar_chart funnel_chart treemap sankey sunburst_chart
topcoat-blocks add box_plot bullet_chart calendar_heatmap candlestick_chart histogram live_chart waterfall_chart chart_controls chart_export
test -f src/components/topcoat_graph/graph.js
test -f src/components/topcoat_graph/hierarchy.rs
for chart in composed_chart scatter_chart radar_chart radial_bar_chart funnel_chart treemap sankey sunburst_chart; do
    test -f "src/components/$chart.rs"
done
cargo check --quiet
topcoat-blocks add all
python3 - <<'PY'
import json
from pathlib import Path
state = json.loads(Path('topcoat-blocks.json').read_text())
assert len(state["requested"]) == 179
for name in state["hashes"]:
    assert (Path("src/components") / name).is_file(), name
manifest = Path("Cargo.toml").read_text()
assert "rust-blocks" not in manifest and "topcoat-" not in manifest
PY
cargo check --locked --quiet
topcoat-blocks remove all
test -f src/components/card.rs
test ! -f src/components/chart_axis.rs
cargo check --locked --quiet
