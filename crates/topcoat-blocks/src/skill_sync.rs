use super::{Result, catalog, write_skill};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    path::Path,
    process::{Command, Stdio},
};

const RELEASES: &str = include_str!("skill-releases.txt");

// Cargo has no post-install hook. Invoke the newly installed binary by absolute
// path so the old executable never writes its own skill after a successful upgrade.
pub fn upgrade() -> Result<()> {
    let exe = env::current_exe()?;
    let bin = exe.parent().filter(|p| p.ends_with("bin")).ok_or(
        "Run upgrade from a Cargo installation, or use cargo install topcoat-blocks-cli --locked",
    )?;
    let status = Command::new("cargo")
        .args([
            "install",
            "topcoat-blocks-cli",
            "--locked",
            "--registry",
            "crates-io",
            "--version",
            concat!(">=", env!("CARGO_PKG_VERSION")),
            "--root",
        ])
        .arg(bin.parent().ok_or("Missing installation root")?)
        .arg("--quiet")
        .status()?;
    if !status.success() {
        return Err("Cargo upgrade failed".into());
    }
    // Still run the skill check on a no-op and keep warnings on stderr.
    let version = Command::new(exe)
        .arg("--version")
        .stderr(Stdio::inherit())
        .output()?;
    if !version.status.success() {
        return Err("Could not start the upgraded CLI".into());
    }
    let installed = String::from_utf8(version.stdout)?;
    if installed.trim() == concat!("topcoat-blocks ", env!("CARGO_PKG_VERSION")) {
        println!("Already up to date");
    } else {
        print!("{installed}");
    }
    Ok(())
}

// Hash the same sorted, compact JSON as the release packager. Never follow
// links or silently drop additional files when swapping a skill directory.
fn snapshot(root: &Path) -> Result<String> {
    let mut files = BTreeMap::new();
    for prefix in ["", "references"] {
        for entry in fs::read_dir(root.join(prefix))? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| "Unexpected skill filename")?;
            if prefix.is_empty() && name == "references" && kind.is_dir() {
                continue;
            }
            if !kind.is_file() {
                return Err(format!("Unexpected entry at {}", entry.path().display()).into());
            }
            let key = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            files.insert(key, fs::read_to_string(entry.path())?);
        }
    }
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(&files)?)))
}

pub fn refresh() -> Result<()> {
    let Some(home) = env::home_dir().filter(|p| p.is_absolute()) else {
        return Ok(());
    };
    refresh_at(&home, RELEASES)
}

fn refresh_at(home: &Path, history: &str) -> Result<()> {
    let agents = home.join(".agents");
    let parent = agents.join("skills");
    let dest = parent.join("topcoat-blocks");
    for dir in [&agents, &parent, &dest] {
        match dir.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e.into()),
            Ok(meta) if meta.is_dir() => (),
            _ => return Err(format!("Expected a real directory at {}", dir.display()).into()),
        }
    }
    if !dest.join("SKILL.md").try_exists()? {
        return Ok(());
    }
    let old = snapshot(&dest)?;
    let mut releases = history
        .lines()
        .filter_map(|line| line.split_whitespace().next());
    let new = releases.next_back().ok_or("Missing bundled skill digest")?;
    if old == new {
        return Ok(());
    }
    if !releases.any(|hash| hash == old) {
        return Err(format!(
            "Local edits or unknown release at {}. Back up the folder before reinstalling.",
            dest.display()
        )
        .into());
    }
    let data = catalog(include_bytes!("../catalog.json.gz"))?;
    let skills = &data["skills"];

    // Only one updater may stage files at a time. Leave the backup in place
    // if even the rollback fails. The Claude link always targets the same path.
    let stage = agents.join(".topcoat-blocks-update");
    fs::create_dir(&stage)?;
    let backup = stage.join("original");
    let result = (|| -> Result<()> {
        write_skill(&stage, skills)?;
        let incoming = stage.join("skills/topcoat-blocks");
        if snapshot(&incoming)? != new || snapshot(&dest)? != old {
            return Err("Skill changed during update".into());
        }
        fs::rename(&dest, &backup)?;
        if let Err(error) = fs::rename(incoming, &dest) {
            fs::rename(&backup, &dest)
                .map_err(|e| format!("Restore {} manually: {e}", backup.display()))?;
            return Err(error.into());
        }
        eprintln!("Updated shared Topcoat Blocks skill at {}", dest.display());
        Ok(())
    })();
    if result.is_ok() || !backup.try_exists()? {
        fs::remove_dir_all(&stage)?;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_refresh_recognized_shared_installs() {
        let home = env::temp_dir().join(format!("topcoat-sync-{}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let dest = home.join(".agents/skills/topcoat-blocks");
        refresh_at(&home, RELEASES).unwrap();
        assert!(!dest.exists());
        fs::create_dir_all(dest.join("references")).unwrap();
        fs::write(dest.join("SKILL.md"), "previous release").unwrap();
        fs::write(dest.join("references/old.md"), "obsolete").unwrap();
        let history = format!("{} test\n{RELEASES}", snapshot(&dest).unwrap());
        refresh_at(&home, &history).unwrap();
        assert!(!dest.join("references/old.md").exists());
        assert!(dest.join("references/foundations.md").is_file());
        refresh_at(&home, RELEASES).unwrap();
        let file = dest.join("references/grid.md");
        fs::write(&file, "edited").unwrap();
        assert!(refresh_at(&home, RELEASES).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "edited");
        fs::remove_dir_all(home).unwrap();
    }
}
