//! `benthic init`: a new app in a folder without one, or the kit brought into a Rust project.
//! Every file it would write is checked first, and nothing is changed when one is in the way.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::skill;

/// The kit's version a new or joined project depends on.
const KIT: &str = "0.5";
const EFRAME: &str = "0.38";

/// What `init` was asked to do.
pub struct Init<'a> {
    /// The folder it works in.
    pub dir: &'a Path,
    /// The look's code, already read.
    pub code: String,
    /// A local kit to depend on instead of crates.io (before 0.5 is published, and for tests).
    pub kit_path: Option<&'a Path>,
    /// Cargo without the network (tests).
    pub offline: bool,
}

/// Why `init` stopped.
#[derive(Debug)]
pub enum InitError {
    /// A file `init` would write is there already.
    InTheWay(String),
    /// A command it ran failed.
    Command(String),
    /// Reading or writing a file failed.
    Io(String),
}

impl fmt::Display for InitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InitError::InTheWay(path) => write!(
                f,
                "{path} is already here, and benthic init does not overwrite what it did not make. Move it away, or set the look in it by hand."
            ),
            InitError::Command(what) => write!(f, "{what}"),
            InitError::Io(what) => write!(f, "{what}"),
        }
    }
}

fn io(path: &Path) -> impl Fn(std::io::Error) -> InitError + '_ {
    move |e| InitError::Io(format!("{}: {e}", path.display()))
}

/// Whether anything is at `path`, a link that leads nowhere included.
fn taken(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// The files `init` writes, relative to its folder.
fn planned(new_app: bool) -> Vec<PathBuf> {
    let mut files = vec![PathBuf::from("src/theme.rs")];
    if new_app {
        files.push(PathBuf::from("src/main.rs"));
    }
    for (rel, _) in skill::FILES {
        files.push(Path::new(".claude/skills/benthic").join(rel));
    }
    files
}

fn cargo(dir: &Path, args: &[&str], offline: bool) -> Result<(), InitError> {
    let mut command = Command::new("cargo");
    command.current_dir(dir).args(args);
    if offline {
        command.arg("--offline");
    }
    let out = command
        .output()
        .map_err(|e| InitError::Command(format!("cargo could not run: {e}")))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(InitError::Command(format!(
            "cargo {} failed:\n{}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        )))
    }
}

/// A package name from the folder's name.
fn name_of(dir: &Path) -> String {
    let raw = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("my-app")
        .to_lowercase();
    let name: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let name = name.trim_matches('-').to_string();
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("app-{name}").trim_end_matches('-').to_string()
    } else {
        name
    }
}

/// Runs `init`; returns what to tell the person.
pub fn run(init: &Init) -> Result<String, InitError> {
    let dir = init.dir;
    let new_app = !dir.join("Cargo.toml").exists();
    // First: is anything in the way? Nothing is changed before this is known.
    if new_app && taken(&dir.join("src/main.rs")) {
        return Err(InitError::InTheWay("src/main.rs".into()));
    }
    for rel in planned(new_app) {
        if new_app && rel == Path::new("src/main.rs") {
            continue;
        }
        if taken(&dir.join(&rel)) {
            return Err(InitError::InTheWay(rel.display().to_string()));
        }
    }
    let skill_dir = dir.join(".claude/skills/benthic");
    if taken(&skill_dir) {
        return Err(InitError::InTheWay(".claude/skills/benthic/".into()));
    }

    let name = name_of(dir);
    if new_app {
        cargo(dir, &["init", "--name", &name, "--vcs", "none"], false)?;
    }
    let kit_spec;
    let mut add_kit = vec!["add"];
    match init.kit_path {
        Some(path) => {
            kit_spec = path.display().to_string();
            add_kit.extend(["benthic", "--path", &kit_spec]);
        }
        None => {
            kit_spec = format!("benthic@{KIT}");
            add_kit.push(&kit_spec);
        }
    }
    cargo(dir, &add_kit, init.offline)?;
    if new_app {
        let eframe = format!("eframe@{EFRAME}");
        cargo(
            dir,
            &[
                "add",
                &eframe,
                "--no-default-features",
                "-F",
                "default_fonts,wgpu",
            ],
            init.offline,
        )?;
    }

    // Each file is made new: if anything appeared there since the check, the write fails
    // rather than following it. The one exception is the main.rs `cargo init` just made.
    let write = |rel: &str, text: &str| -> Result<(), InitError> {
        use std::io::Write;
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io(parent))?;
        }
        if new_app && rel == "src/main.rs" {
            let made = std::fs::symlink_metadata(&path).map_err(io(&path))?;
            if !made.is_file() {
                return Err(InitError::InTheWay(rel.into()));
            }
            std::fs::remove_file(&path).map_err(io(&path))?;
        }
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::AlreadyExists => InitError::InTheWay(rel.into()),
                _ => InitError::Io(format!("{}: {e}", path.display())),
            })?;
        file.write_all(text.as_bytes()).map_err(io(&path))
    };
    write(
        "src/theme.rs",
        &include_str!("../templates/theme.rs.txt").replace("{{CODE}}", &init.code),
    )?;
    if new_app {
        write(
            "src/main.rs",
            &include_str!("../templates/main.rs.txt").replace("{{NAME}}", &name),
        )?;
    }
    for (rel, text) in skill::FILES {
        write(&format!(".claude/skills/benthic/{rel}"), text)?;
    }

    let look = format!("The look: {}", init.code);
    Ok(if new_app {
        format!(
            "Made {name}, a Benthic app.\n{look} (in src/theme.rs).\nThe agent skill is in .claude/skills/benthic/.\n\nRun it:\n  cargo run\n"
        )
    } else {
        format!(
            "Benthic is added.\n{look} (in src/theme.rs).\nThe agent skill is in .claude/skills/benthic/.\n\nTwo lines to add:\n  mod theme;                                          (at the top of main.rs)\n  benthic::install(ctx, theme::preset().theme);      (where the app draws, every frame)\n"
        )
    })
}
