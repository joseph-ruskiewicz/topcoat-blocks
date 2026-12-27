use std::path::Path;
use topcoat_ui::Registry;

#[test]
fn demo_uses_registry_sources() {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let registry = Registry::load(library).unwrap();
    let modules = include_str!("../src/charts.rs");
    for name in registry.names() {
        let component = registry.get(name).unwrap();
        let file = component.file_name();
        assert!(modules.contains(&format!(
            r#"#[path = "../../components/{file}"]
pub mod {name};"#
        )));
    }
}

use topcoat_ui::manage::{InstallStatus, Package, list};

#[test]
fn built_in_components_are_up_to_date() {
    let package = Package::locate(Some(String::from("graph-demo"))).expect("the site is a package");
    let listings = list(&package, Some("topcoat")).expect("the built-in registry can be listed");
    let statuses = listings
        .into_iter()
        .next()
        .expect("listing the built-in registry yields it")
        .outcome
        .expect("the built-in registry loads");

    let mut installed = Vec::new();
    for status in statuses {
        let name = status.name;
        match status.status {
            InstallStatus::UpToDate { .. } => installed.push(name),
            // The site installs only what its pages use.
            InstallStatus::Available { .. } => {}
            InstallStatus::Update { .. } => panic!(
                "the built-in `{name}` has an update available; \
                 run `topcoat ui add {name} --overwrite` in site"
            ),
            InstallStatus::Orphaned { .. } => panic!(
                "the site has the built-in `{name}` installed, which Topcoat no longer offers"
            ),
        }
    }
    installed.sort();
    assert_eq!(
        installed,
        ["button", "card", "dialog", "floating", "sheet", "tooltip"],
        "the built-in components the site uses"
    );
}
