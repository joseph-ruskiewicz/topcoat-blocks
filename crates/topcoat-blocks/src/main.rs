mod blocks;
mod skill_sync;
use flate2::read::GzDecoder;
use serde_json::Value;
use std::{
    env, fs,
    io::Write,
    path::{Component, Path},
    process::Command,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HELP: &str = "Topcoat Blocks
  topcoat-blocks list
  topcoat-blocks upgrade
  topcoat-blocks add <component...|all>
  topcoat-blocks update <component...|all>
  topcoat-blocks remove <component...|all>
  topcoat-blocks skills install --global
  topcoat-blocks skills install <codex|claude|agy>
  topcoat-blocks template <name> [directory]

Create an app with topcoat new. Run component commands in a Topcoat UI app.
Use --global once for Codex, Claude Code and Antigravity CLI (agy).
Run upgrade to update the CLI and shared skill. After cargo install, the first
CLI command refreshes an unmodified shared skill offline. Local edits are preserved.
A client name installs only in this project.
Use topcoat-blocks add input dialog for customized controls or add topcoat-foundations for all 40.
Use foundation_select for the native Select, select for the separate block and topcoat-sheet for spreadsheets.
Use topcoat-<library> for a whole group. Component names accept hyphens or underscores.";

fn run(tool: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(tool)
        .args(args)
        .status()
        .map_err(|e| format!("Cannot run {tool}: {e}"))?;
    if !status.success() {
        return Err(format!("{tool} failed ({status})").into());
    }
    Ok(())
}

fn catalog(bytes: &[u8]) -> Result<Value> {
    Ok(serde_json::from_reader(GzDecoder::new(bytes))?)
}

fn directory(path: &Path) -> Result<()> {
    if let Ok(meta) = path.symlink_metadata() {
        if !meta.is_dir() {
            return Err(format!("Expected a real directory at {}", path.display()).into());
        }
    } else {
        fs::create_dir(path)?
    }
    Ok(())
}

#[cfg(unix)]
use std::os::unix::fs::symlink as link_dir;
#[cfg(windows)]
use std::os::windows::fs::symlink_dir as link_dir;

fn install_global(skills: &Value) -> Result<()> {
    let home = env::home_dir()
        .filter(|p| p.is_absolute() && p.is_dir())
        .ok_or("Expected an absolute home directory")?;
    let agents = home.join(".agents");
    let dest = agents.join("skills/topcoat-blocks");
    let claude = home.join(".claude");
    let links = claude.join("skills");
    let link = links.join("topcoat-blocks");
    directory(&claude)?;
    directory(&links)?;
    let create_link = match link.symlink_metadata() {
        Ok(meta) if meta.is_symlink() && link.read_link()? == dest => false,
        Ok(_) => {
            return Err(format!(
                "Move {} aside before installing the shared skill. Your files were preserved.",
                link.display()
            )
            .into());
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        Err(e) => return Err(e.into()),
    };
    write_skill(&agents, skills)?;
    if create_link {
        link_dir(&dest, &link)
            .map_err(|e| format!("Cannot link {} to {}: {e}", link.display(), dest.display()))?;
    }
    println!(
        "Codex, Claude Code and Antigravity CLI share {}",
        dest.display()
    );
    Ok(())
}

fn install(client: &str, names: &[String], skills: &Value) -> Result<()> {
    let base = Path::new(match client {
        "codex" | "agy" => ".agents",
        "claude" => ".claude",
        _ => return Err("Choose codex, claude or agy".into()),
    });
    // Older clients may supply library names. Every install now includes the full skill.
    for name in names {
        let short = name.strip_prefix("topcoat-").unwrap_or(name);
        if !matches!(
            name.as_str(),
            "all" | "blocks" | "topcoat-blocks" | "rust-blocks"
        ) && skills[format!("references/{short}.md")].is_null()
        {
            return Err(format!("Unknown library {name}. Run the list command.").into());
        }
    }
    write_skill(base, skills)?;
    println!(
        "Topcoat Blocks skill ready at {}",
        base.join("skills/topcoat-blocks").display()
    );
    Ok(())
}

fn write_skill(base: &Path, skills: &Value) -> Result<()> {
    let dest = base.join("skills/topcoat-blocks");
    for path in [base, &base.join("skills"), &dest, &dest.join("references")] {
        directory(path)?;
    }
    let mut plan = vec![];
    for (key, content) in skills.as_object().ok_or("Invalid skill catalog")? {
        let file = dest.join(key);
        let body = content.as_str().ok_or("Invalid skill file")?;
        if let Ok(meta) = file.symlink_metadata() {
            if meta.is_file() && fs::read(&file)? == body.as_bytes() {
                continue;
            }
            return Err(format!("Refusing to replace {}", file.display()).into());
        }
        plan.push((file, body));
    }
    for (file, body) in plan {
        fs::File::create_new(&file)?.write_all(body.as_bytes())?;
    }
    Ok(())
}

fn template(name: &str, dest: &str, templates: &Value) -> Result<()> {
    let name = if name == "dashboard" {
        "traffic-dashboard"
    } else {
        name
    };
    let files = templates[name]
        .as_object()
        .ok_or("Unknown template. Run the list command.")?;
    let root = Path::new(dest);
    fs::create_dir(root).map_err(|e| format!("Cannot create {dest}: {e}"))?;
    for (relative, value) in files {
        if !Path::new(relative)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        {
            return Err("Invalid template path".into());
        }
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut out = fs::File::create_new(path)?;
        if let Some(text) = value.as_str() {
            out.write_all(text.as_bytes())?
        } else {
            out.write_all(&serde_json::from_value::<Vec<u8>>(value.clone())?)?
        }
    }
    println!("Created {dest}. See {dest}/README.md for run instructions.");
    Ok(())
}

fn execute(args: &[String]) -> Result<()> {
    let argv: Vec<_> = args.iter().map(String::as_str).collect();
    if argv == ["upgrade"] {
        return skill_sync::upgrade();
    }
    if let Err(error) = skill_sync::refresh() {
        if argv == ["skills", "install", "--global"] {
            return Err(error);
        }
        eprintln!("topcoat-blocks: shared skill unchanged: {error}");
    }
    match argv.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            return Ok(());
        }
        ["--version" | "-V"] => {
            println!("topcoat-blocks {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => {}
    }
    if matches!(argv.first(), Some(&"template")) {
        let templates = catalog(include_bytes!("../templates.json.gz"))?;
        return match argv.as_slice() {
            ["template", name] => template(name, name, &templates),
            ["template", name, dir] => template(name, dir, &templates),
            _ => Err(HELP.into()),
        };
    }
    let data = catalog(include_bytes!("../catalog.json.gz"))?;
    let registry = &data["registry"];
    match argv.as_slice() {
        ["list"] => {
            for (name, components) in registry.as_object().unwrap() {
                println!(
                    "{name:16} {}",
                    components
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            println!(
                "Templates: {}",
                data["templates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        ["skills", "install", "--global"] => install_global(&data["skills"])?,
        ["skills", "install", client, ..] => install(client, &args[3..], &data["skills"])?,
        [action @ ("add" | "update" | "remove"), _, ..] => {
            blocks::apply(action, &args[1..], &data)?
        }
        _ => return Err(HELP.into()),
    }
    Ok(())
}

fn main() {
    if let Err(err) = execute(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("topcoat-blocks: {err}");
        std::process::exit(1)
    }
}
