use super::{Result, run};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const DIR: &str = "src/components";
const INDEX: &str = "src/components.rs";
const STATE: &str = "topcoat-blocks.json";

#[derive(Default, Serialize, Deserialize)]
struct State {
    requested: BTreeSet<String>,
    hashes: BTreeMap<String, String>,
    // Keep an exact copy only when taking over a pristine upstream module.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    originals: BTreeMap<String, String>,
}

fn select(data: &Value, names: &[String]) -> Result<BTreeSet<String>> {
    let mut selected = BTreeSet::new();
    for name in names {
        let key = name.replace('-', "_");
        if name == "all" {
            selected.extend(data["components"].as_object().unwrap().keys().cloned());
        } else if !data["components"][&key].is_null() {
            selected.insert(key);
        } else if let Some(group) =
            data["registry"][name.strip_prefix("topcoat-").unwrap_or(name)].as_array()
        {
            selected.extend(group.iter().map(|v| v.as_str().unwrap().to_owned()));
        } else {
            return Err(format!("Unknown component {name}. Run topcoat-blocks list.").into());
        }
    }
    Ok(selected)
}

#[derive(Default)]
struct Plan {
    modules: BTreeSet<String>,
    libraries: BTreeSet<String>,
    builtins: BTreeSet<String>,
    files: BTreeMap<String, String>,
}

fn plan(data: &Value, roots: &BTreeSet<String>) -> Result<Plan> {
    let manifest = toml::from_str::<toml::Value>(data["manifest"].as_str().unwrap())?;
    let mut todo: Vec<_> = roots.iter().cloned().collect();
    let mut p = Plan::default();
    let mut needs_helpers = BTreeSet::new();
    while let Some(name) = todo.pop() {
        if !p.modules.insert(name.clone()) {
            continue;
        }
        let item = &data["components"][&name];
        let group = item["library"]
            .as_str()
            .ok_or_else(|| format!("Unknown installed component {name}"))?;
        p.libraries.insert(group.to_string());
        // Some customized controls also use the shared browser helpers.
        if item["upstream"].is_null()
            || manifest["components"][&name].get("shared_assets").and_then(|v| v.as_bool()) == Some(true)
        {
            needs_helpers.insert(group);
        }
        p.files.insert(
            format!("{name}.rs"),
            item["source"].as_str().unwrap().into(),
        );
        if let Some(deps) = manifest["components"][&name]
            .get("dependencies")
            .and_then(|v| v.as_array())
        {
            for dep in deps {
                if let Some(child) = dep.as_str() {
                    todo.push(child.into())
                } else if dep["registry"].as_str() == Some("topcoat") {
                    p.builtins.insert(dep["name"].as_str().unwrap().into());
                } else {
                    return Err("Unsupported registry".into());
                }
            }
        }
    }
    if p.libraries.contains("markdown") {
        p.libraries.insert("editor".into());
        needs_helpers.insert("editor");
    }
    for group in &p.libraries {
        let dir = format!("topcoat_{group}");
        if let Some(files) = data["helpers"][group]
            .as_object()
            .filter(|_| needs_helpers.contains(group.as_str()))
        {
            p.modules.insert(dir.clone());
            for (path, body) in files {
                p.files
                    .insert(format!("{dir}/{path}"), body.as_str().unwrap().into());
            }
        }
        p.files.insert(
            format!("{dir}/LICENSE"),
            data["licenses"][group].as_str().unwrap().into(),
        );
    }
    Ok(p)
}

fn dependencies(p: &Plan) -> Result<()> {
    let cargo = toml::from_str::<toml::Value>(&fs::read_to_string("Cargo.toml")?)?;
    let deps = cargo
        .get("dependencies")
        .ok_or("Missing [dependencies] in Cargo.toml")?;
    if deps.get("topcoat").is_none() {
        return Err("This project needs Topcoat".into());
    }
    let ensure = |name: &str, version: &str, features: &[&str]| -> Result<()> {
        let current = deps.get(name);
        let enabled = current
            .and_then(|v| v.get("features"))
            .and_then(|v| v.as_array());
        if current.is_some()
            && features
                .iter()
                .all(|f| enabled.is_some_and(|a| a.iter().any(|x| x.as_str() == Some(f))))
        {
            return Ok(());
        }
        let package = if current.is_some() {
            name.to_owned()
        } else {
            format!("{name}@{version}")
        };
        let flags = features.join(",");
        let mut args = vec!["add", &package];
        if !flags.is_empty() {
            args.extend(["--features", &flags]);
        }
        run("cargo", &args)
    };
    let has = |name: &str| p.libraries.contains(name);
    let mut features = vec![];
    if has("graph")
        || has("prompt")
        || ["dialog", "navigation_menu", "foundation_tabs"]
            .iter()
            .any(|m| p.modules.contains(*m))
    {
        features.push("runtime");
    }
    if has("graph")
        || has("prompt")
        || [
            "input",
            "checkbox",
            "foundation_select",
            "accordion",
            "breadcrumb",
            "dropdown_menu",
            "navigation_menu",
            "spinner",
        ]
        .iter()
        .any(|m| p.modules.contains(*m))
    {
        features.push("icon-iconify");
    }
    if !features.is_empty() {
        ensure("topcoat", "0.12.1", &features)?;
    }
    if has("calendar") || has("timeline") || has("forms") {
        ensure("time", "0.3.55", &["macros", "parsing", "formatting"])?;
    }
    if has("editor") || p.modules.contains("markdown") {
        ensure("pulldown-cmark", "0.13", &["html"])?;
    }
    if has("filters") {
        ensure("serde", "1", &["derive"])?;
        ensure("serde_json", "1", &[])?;
    }
    let mut args = vec!["ui", "add"];
    for name in &p.builtins {
        if !Path::new(DIR).join(format!("{name}.rs")).exists() {
            args.push(name);
        }
    }
    if args.len() > 2 {
        run("topcoat", &args)?;
    }
    Ok(())
}

fn hash(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}
fn check_path(path: &Path, dir: bool) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(m) if (dir && m.is_dir()) || (!dir && m.is_file()) => Ok(true),
        Ok(_) => Err(format!("Unexpected file type at {}", path.display()).into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

pub fn apply(action: &str, names: &[String], data: &Value) -> Result<()> {
    let selected = select(data, names)?;
    let base = Path::new(DIR);
    if !check_path(Path::new("src"), true)?
        || !check_path(base, true)?
        || !check_path(Path::new(INDEX), false)?
        || toml::from_str::<toml::Value>(&fs::read_to_string("components.toml")?)?
            .get("components_dir")
            .and_then(|v| v.as_str())
            != Some(DIR)
    {
        return Err("Run in a Topcoat UI project with src/components and src/components.rs".into());
    }
    let mut state: State = if check_path(Path::new(STATE), false)? {
        serde_json::from_slice(&fs::read(STATE)?)?
    } else {
        State::default()
    };
    let old = plan(data, &state.requested)?;
    let mut targets = if action == "update" {
        let installed = selected
            .intersection(&old.modules)
            .cloned()
            .collect::<BTreeSet<_>>();
        if installed.is_empty() {
            return Err("No matching component installed".into());
        }
        plan(data, &installed)?
    } else {
        plan(data, &selected)?
    };
    match action {
        "add" => state.requested.extend(selected),
        "remove" => state.requested.retain(|m| !selected.contains(m)),
        "update" => {}
        _ => unreachable!(),
    }
    let new = plan(data, &state.requested)?;
    let original = fs::read_to_string(INDEX)?;
    targets.builtins.retain(|name| !new.modules.contains(name));
    let mut adopted = BTreeSet::new();
    let mut restored = BTreeSet::new();
    for name in new.modules.difference(&old.modules) {
        let public = format!("pub mod {name};");
        let private = format!("mod {name};");
        if original.lines().any(|l| l.trim() == private) {
            return Err(format!("Module {name} already exists").into());
        }
        if !original.lines().any(|l| l.trim() == public) {
            continue;
        }
        let file = format!("{name}.rs");
        let path = base.join(&file);
        let upstream = data["components"][name]["upstream"].as_str();
        if upstream.is_none() || !check_path(&path, false)? {
            return Err(format!("Module {name} already exists").into());
        }
        let body = fs::read_to_string(&path)?;
        let digest = hash(&body);
        if Some(digest.as_str()) != upstream && body != new.files[&file] {
            return Err(format!(
                "Refusing to replace {}. It differs from both the bundled and upstream versions.",
                path.display()
            )
            .into());
        }
        adopted.insert(file.clone());
        state.hashes.insert(file.clone(), digest);
        state.originals.insert(file, body);
    }
    for name in old.modules.difference(&new.modules) {
        if state.originals.contains_key(&format!("{name}.rs")) {
            restored.insert(name.clone());
        } else if new.builtins.contains(name) {
            return Err(format!("{name} is still required by another installed component").into());
        }
    }
    // Only paths derived from the bundled catalog can be written or removed.
    // Check every affected file before changing Cargo or the source tree.
    let mut writes = vec![];
    let mut deletes = vec![];
    for file in old
        .files
        .keys()
        .chain(new.files.keys())
        .collect::<BTreeSet<_>>()
    {
        let path = base.join(file);
        check_path(path.parent().unwrap(), true)?;
        let exists = check_path(&path, false)?;
        let adopting = adopted.contains(file);
        let managed = (adopting || old.files.contains_key(file)) && state.hashes.contains_key(file);
        if exists && !managed {
            return Err(format!("Refusing to replace {}", path.display()).into());
        }
        let update = action == "update" && targets.files.contains_key(file);
        if managed && !adopting && new.files.contains_key(file) && !update && exists {
            continue;
        }
        if exists && state.hashes.get(file) != Some(&hash(&fs::read_to_string(&path)?)) {
            return Err(format!(
                "Local changes in {}. Save or revert them first.",
                path.display()
            )
            .into());
        }
        if let Some(body) = new.files.get(file) {
            writes.push((path, body.clone()));
            state.hashes.insert(file.clone(), hash(body));
        } else {
            if let Some(original) = state.originals.remove(file) {
                writes.push((path, original));
            } else if exists {
                deletes.push(path);
            }
            state.hashes.remove(file);
        }
    }
    if action != "remove" {
        dependencies(&targets)?;
    }
    // Topcoat may have registered built-in modules during dependency installation.
    let mut index = fs::read_to_string(INDEX)?;
    for name in old.modules.difference(&new.modules) {
        if restored.contains(name) {
            continue;
        }
        let line = format!("pub mod {name};");
        index = index
            .split_inclusive('\n')
            .filter(|l| l.trim() != line)
            .collect();
    }
    for name in &new.modules {
        let line = format!("pub mod {name};");
        if !index.lines().any(|l| l.trim() == line) {
            if !index.is_empty() && !index.ends_with('\n') {
                index.push('\n');
            }
            index.push_str(&line);
            index.push('\n');
        }
    }
    for (path, body) in writes {
        let parent = path.parent().unwrap();
        if !parent.exists() {
            fs::create_dir(parent)?;
        }
        if path.exists() {
            fs::write(&path, body)?;
        } else {
            use std::io::Write;
            fs::File::create_new(&path)?.write_all(body.as_bytes())?;
        }
        println!("Installed {}", path.display());
    }
    for path in deletes {
        fs::remove_file(&path)?;
        let dir = path.parent().unwrap();
        if dir != base && dir.read_dir()?.next().is_none() {
            fs::remove_dir(dir)?;
        }
        println!("Removed {}", path.display());
    }
    fs::write(INDEX, index)?;
    fs::write(STATE, serde_json::to_string_pretty(&state)?)?;
    Ok(())
}
