use std::{env, fs, path::Path, process::Command};
fn cli(dir: &Path, args: &[&str]) -> bool {
    Command::new(env!("CARGO_BIN_EXE_topcoat-blocks"))
        .current_dir(dir)
        .env("HOME", dir.join("test-home"))
        .env("USERPROFILE", dir.join("test-home"))
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}
#[test]
fn offline_workflows() {
    let dir = env::temp_dir().join(format!("topcoat-blocks-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    assert!(!cli(
        &dir,
        &["skills", "install", "codex", "grid", "../bad"]
    ));
    assert!(!dir.join(".agents").exists());
    for (client, root) in [("agy", ".agents"), ("claude", ".claude")] {
        let args = ["skills", "install", client];
        assert!(cli(&dir, &args));
        assert!(cli(&dir, &args));
        assert!(cli(
            &dir,
            &["skills", "install", client, "topcoat-grid", "pdf"]
        ));
        if client == "agy" {
            assert!(cli(&dir, &["skills", "install", "codex"]));
        }
        let skills = dir.join(root).join("skills");
        assert_eq!(fs::read_dir(&skills).unwrap().count(), 1);
        let skill = skills.join("topcoat-blocks");
        let guide = fs::read_to_string(skill.join("SKILL.md")).unwrap();
        assert!(guide.contains("references/prompt.md"));
        let refs = skill.join("references");
        assert_eq!(fs::read_dir(&refs).unwrap().count(), 66);
        assert!(
            fs::read_to_string(refs.join("prompt.md"))
                .unwrap()
                .contains("prompt_input")
        );
        let path = refs.join("grid.md");
        fs::write(&path, "custom").unwrap();
        assert!(!cli(&dir, &args));
        assert_eq!(fs::read_to_string(path).unwrap(), "custom");
    }
    assert!(cli(&dir, &["template", "dashboard"]));
    assert!(dir.join("dashboard/Cargo.toml").exists());
    assert!(!cli(&dir, &["template", "dashboard"]));
    assert!(cli(&dir, &["template", "document-review", "review"]));
    assert!(
        fs::read(dir.join("review/site/src/brief.pdf"))
            .unwrap()
            .starts_with(b"%PDF")
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn standalone_commands() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_topcoat-blocks"))
            .env("HOME", env::temp_dir().join("topcoat-empty-home"))
            .env("USERPROFILE", env::temp_dir().join("topcoat-empty-home"))
            .args(args)
            .output()
            .unwrap()
    };
    let help = run(&["--help"]);
    assert!(help.status.success());
    let usage = String::from_utf8(help.stdout).unwrap();
    assert!(usage.contains("topcoat-blocks add"));
    assert!(usage.contains("Antigravity CLI (agy)"));
    assert!(!usage.contains("init"));
    let list = run(&["list"]);
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout).contains("grid"));
    let invalid = run(&["init", "my-app"]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("topcoat new"));
}

#[test]
fn editable_components_share_helpers_and_protect_changes() {
    let dir = env::temp_dir().join(format!("topcoat-components-{}", std::process::id()));
    let components = dir.join("src/components");
    fs::create_dir_all(&components).unwrap();
    fs::write(dir.join("src/components.rs"), "pub mod existing;\n").unwrap();
    fs::write(
        dir.join("components.toml"),
        "components_dir = \"src/components\"",
    )
    .unwrap();
    let manifest =
        "[dependencies]\ntopcoat = {version='0.12', features=['runtime','icon-iconify']}\n";
    fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    assert!(cli(&dir, &["add", "data-grid", "bar_chart"]));
    assert!(components.join("topcoat_grid/grid.js").is_file());
    assert!(components.join("select.rs").is_file());
    assert!(cli(&dir, &["add", "signature_pad", "spreadsheet"]));
    assert!(components.join("dropdown.rs").is_file());
    assert!(cli(&dir, &["remove", "signature_pad"]));
    assert!(components.join("dropdown.rs").is_file());
    assert!(cli(&dir, &["remove", "spreadsheet"]));
    assert!(!components.join("dropdown.rs").exists());
    assert!(components.join("topcoat_select/select.js").is_file());
    assert!(components.join("chart/axis.rs").is_file());
    assert!(!components.join("chart/pie.rs").exists());
    assert!(!components.join("bar_chart.rs").exists());
    assert!(!components.join("topcoat_graph").exists());
    let module = components.join("chart/mod.rs");
    let index = dir.join("src/components.rs");
    let imports = fs::read_to_string(&index).unwrap();
    assert!(imports.contains("pub mod chart;"));
    assert!(!imports.contains("mod bar_chart;"));
    let before = fs::read_to_string(&module).unwrap();
    assert!(before.contains("mod bar_chart;"));
    assert!(!before.contains("mod line_chart;"));
    fs::write(&module, "local changes").unwrap();
    assert!(!cli(&dir, &["add", "line_chart"]));
    assert_eq!(fs::read_to_string(&module).unwrap(), "local changes");
    fs::write(&module, before).unwrap();
    assert!(cli(&dir, &["add", "line_chart"]));
    assert!(components.join("chart/line.rs").is_file());
    assert!(cli(&dir, &["remove", "bar_chart"]));
    assert!(!components.join("chart/bar.rs").exists());
    assert!(components.join("chart/layout/layout.rs").is_file());
    assert!(cli(&dir, &["remove", "line_chart"]));
    assert!(!components.join("chart").exists());
    assert!(!components.join("topcoat_graph").exists());
    assert!(cli(&dir, &["update", "all"]));
    let file = components.join("data_grid.rs");
    let original = fs::read(&file).unwrap();
    fs::write(&file, "custom").unwrap();
    assert!(cli(&dir, &["add", "data-grid"]));
    assert!(!cli(&dir, &["update", "data-grid"]));
    assert!(!cli(&dir, &["remove", "all"]));
    assert_eq!(fs::read(&file).unwrap(), b"custom");
    fs::write(&file, original).unwrap();
    assert!(cli(&dir, &["remove", "all"]));
    assert_eq!(
        fs::read_to_string(dir.join("src/components.rs")).unwrap(),
        "pub mod existing;\n"
    );
    assert_eq!(
        fs::read_to_string(dir.join("Cargo.toml")).unwrap(),
        manifest
    );
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn shared_global_skill() {
    let home = env::temp_dir().join(format!("shared-topcoat-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let install = || {
        Command::new(env!("CARGO_BIN_EXE_topcoat-blocks"))
            .current_dir(&home)
            .env("HOME", &home)
            .args(["skills", "install", "--global"])
            .output()
            .unwrap()
            .status
            .success()
    };
    let dest = home.join(".agents/skills/topcoat-blocks");
    let link = home.join(".claude/skills/topcoat-blocks");
    assert!(install() && install());
    assert_eq!(link.read_link().unwrap(), dest);
    assert!(link.join("references/select.md").is_file());
    fs::remove_file(&link).unwrap();
    assert!(install());
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(home.join("other"), &link).unwrap();
    assert!(!install());
    fs::remove_file(&link).unwrap();
    fs::create_dir(&link).unwrap();
    assert!(!install());
    fs::remove_dir(&link).unwrap();
    fs::write(dest.join("SKILL.md"), "custom").unwrap();
    assert!(!install());
    assert_eq!(fs::read_to_string(dest.join("SKILL.md")).unwrap(), "custom");
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn customized_controls_preserve_user_edits_and_share_dialog() {
    let dir = env::temp_dir().join(format!("topcoat-custom-{}", std::process::id()));
    let components = dir.join("src/components");
    fs::create_dir_all(&components).unwrap();
    fs::write(dir.join("src/components.rs"), "").unwrap();
    fs::write(
        dir.join("components.toml"),
        "components_dir = 'src/components'",
    )
    .unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[dependencies]\ntopcoat = {version='0.12', features=['runtime','icon-iconify']}\n",
    )
    .unwrap();
    assert!(cli(
        &dir,
        &[
            "add",
            "input",
            "alert-dialog",
            "sheet",
            "foundation_select",
            "select"
        ]
    ));
    assert!(components.join("foundation_select.rs").is_file());
    assert!(components.join("select.rs").is_file());
    let input = components.join("input.rs");
    let dialog = components.join("dialog.rs");
    let source = fs::read_to_string(&input).unwrap();
    assert!(!source.contains("password_toggle") && !source.contains("copy_button"));
    assert!(
        fs::read_to_string(&dialog)
            .unwrap()
            .contains("close_on_backdrop: bool")
    );
    assert!(
        components
            .join("topcoat_foundations/foundations.js")
            .exists()
    );
    assert!(cli(&dir, &["add", "input_group"]));
    let group = fs::read_to_string(components.join("input_group.rs")).unwrap();
    assert!(group.contains("pub async fn input_group_password_toggle("));
    assert!(group.contains("pub async fn input_group_copy_button("));
    assert!(cli(&dir, &["remove", "input_group"]));
    assert!(cli(&dir, &["remove", "alert-dialog"]));
    assert!(dialog.exists());
    assert!(cli(&dir, &["remove", "sheet"]));
    assert!(!dialog.exists());
    fs::write(&input, "// edited").unwrap();
    assert!(!cli(&dir, &["update", "input"]));
    assert!(!cli(&dir, &["remove", "input"]));
    assert_eq!(fs::read_to_string(input).unwrap(), "// edited");
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn upgrade_runs_the_replacement_only_after_success() {
    use std::os::unix::fs::PermissionsExt;
    let home = env::temp_dir().join(format!("topcoat-upgrade-{}", std::process::id()));
    let bin = home.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let exe = bin.join("topcoat-blocks");
    fs::copy(env!("CARGO_BIN_EXE_topcoat-blocks"), &exe).unwrap();
    let cargo = bin.join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
set -eu
test "$1 $2 $3 $4 $5" = "install topcoat-blocks-cli --locked --registry crates-io"
test "$8" = "--root"
test "$9" -ef "$HOME"
test "${10}" = "--quiet"
if test "$FAIL" = yes; then echo "registry unavailable" >&2; exit 1; fi
if test "$FAIL" = current; then exit 0; fi
printf '%s\n' '#!/bin/sh' 'echo "new binary: $1"' > "$HOME/bin/next"
chmod +x "$HOME/bin/next"
mv "$HOME/bin/next" "$HOME/bin/topcoat-blocks"
"#,
    )
    .unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |fail| {
        Command::new(&exe)
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .env("HOME", &home)
            .env("FAIL", fail)
            .arg("upgrade")
            .output()
            .unwrap()
    };
    let failed = run("yes");
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("registry unavailable"));
    let current = run("current");
    assert!(current.status.success());
    assert_eq!(current.stdout, b"Already up to date\n");
    assert!(current.stderr.is_empty());
    let output = run("no");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"new binary: --version\n");
    assert!(!home.join(".agents").exists());
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn migrate_flat_chart_only_on_chart_operations() {
    use sha2::{Digest, Sha256};
    let dir = env::temp_dir().join(format!("topcoat-chart-migration-{}", std::process::id()));
    let components = dir.join("src/components");
    fs::create_dir_all(components.join("topcoat_graph")).unwrap();
    let index = dir.join("src/components.rs");
    fs::write(&index, "pub mod chart;\npub mod topcoat_graph;\n").unwrap();
    fs::write(
        dir.join("components.toml"),
        "components_dir = \"src/components\"",
    )
    .unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[dependencies]\ntopcoat = {version='0.12', features=['runtime','icon-iconify']}\n",
    )
    .unwrap();
    let digest = format!("{:x}", Sha256::digest(b"original"));
    let state = serde_json::json!({
        "requested": ["chart"],
        "hashes": {"chart.rs": digest, "topcoat_graph/mod.rs": digest}
    });
    fs::write(dir.join("topcoat-blocks.json"), state.to_string()).unwrap();
    let frame = components.join("chart.rs");
    fs::write(&frame, "local edits").unwrap();
    fs::write(components.join("topcoat_graph/mod.rs"), "original").unwrap();
    assert!(cli(&dir, &["add", "signature_pad"]));
    assert!(!cli(&dir, &["update", "chart"]));
    assert_eq!(fs::read_to_string(&frame).unwrap(), "local edits");
    assert!(!components.join("chart").exists());
    fs::write(&frame, "original").unwrap();
    assert!(cli(&dir, &["update", "topcoat-graph"]));
    assert!(!frame.exists());
    assert!(components.join("chart/frame.rs").exists());
    assert!(components.join("chart/layout/mod.rs").exists());
    assert!(
        fs::read_to_string(&index)
            .unwrap()
            .contains("pub use chart::parts::topcoat_graph;")
    );
    assert!(cli(&dir, &["remove", "chart"]));
    assert!(!fs::read_to_string(&index).unwrap().contains("graph"));
    assert!(!components.join("chart").exists());
    fs::remove_dir_all(dir).unwrap();
}
