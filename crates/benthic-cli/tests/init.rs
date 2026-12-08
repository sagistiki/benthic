//! `benthic init`: a new app in an empty folder, or the kit brought into a project; never a
//! file overwritten.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn kit() -> PathBuf {
    root().join("crates/benthic").canonicalize().unwrap()
}

/// A fresh empty folder outside the workspace (cargo would take one inside it for a member);
/// removed after.
fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("benthic-cli-tests").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn benthic(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_benthic"))
        .current_dir(dir)
        .env("BENTHIC_CLI_OFFLINE", "1")
        .args(args)
        .output()
        .unwrap()
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn init_makes_a_new_app() {
    let dir = temp("new-app");
    let out = benthic(
        &dir,
        &[
            "init",
            "--preset",
            "lilac-day-satin-round-bouncy",
            "--kit-path",
            kit().to_str().unwrap(),
        ],
    );
    assert!(out.status.success(), "{}", said(&out));
    assert!(dir.join("src/main.rs").exists());
    let theme = std::fs::read_to_string(dir.join("src/theme.rs")).unwrap();
    assert!(
        theme.contains("\"lilac-day-satin-round-bouncy\""),
        "{theme}"
    );
    assert!(dir.join(".claude/skills/benthic/SKILL.md").exists());
    let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("benthic"), "{manifest}");
    assert!(manifest.contains("eframe"), "{manifest}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn init_joins_a_project() {
    let dir = temp("a-project");
    assert!(
        Command::new("cargo")
            .args(["init", "--name", "a-project", "--vcs", "none"])
            .current_dir(&dir)
            .status()
            .unwrap()
            .success()
    );
    let main_before = std::fs::read_to_string(dir.join("src/main.rs")).unwrap();
    let out = benthic(&dir, &["init", "--kit-path", kit().to_str().unwrap()]);
    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(
        std::fs::read_to_string(dir.join("src/main.rs")).unwrap(),
        main_before,
        "the app's own main.rs is left alone"
    );
    let theme = std::fs::read_to_string(dir.join("src/theme.rs")).unwrap();
    assert!(theme.contains("\"blue-night-soft-soft-snappy\""), "{theme}");
    let words = said(&out);
    assert!(words.contains("mod theme;"), "{words}");
    assert!(
        words.contains("benthic::install(ctx, theme::preset().theme);"),
        "{words}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn never_overwrites() {
    let dir = temp("in-the-way");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
    std::fs::write(dir.join("src/theme.rs"), "// mine\n").unwrap();
    let out = benthic(&dir, &["init", "--kit-path", kit().to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(said(&out).contains("src/theme.rs"), "{}", said(&out));
    assert_eq!(
        std::fs::read_to_string(dir.join("src/theme.rs")).unwrap(),
        "// mine\n"
    );
    let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    assert!(
        !manifest.contains("benthic"),
        "nothing changed before stopping"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_bad_preset_says_why() {
    let dir = temp("bad-preset");
    let out = benthic(&dir, &["init", "--preset", "blue-night"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(said(&out).contains("finish"), "{}", said(&out));
    assert!(!dir.join("Cargo.toml").exists(), "nothing made");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_skill_file_is_inside() {
    let source = root().join("skills/benthic");
    let copy = Path::new(env!("CARGO_MANIFEST_DIR")).join("skill");
    let mut files = Vec::new();
    let mut stack = vec![source.clone()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push(path);
            }
        }
    }
    assert!(!files.is_empty());
    for file in files {
        let rel = file.strip_prefix(&source).unwrap();
        let inside = std::fs::read_to_string(copy.join(rel)).unwrap_or_default();
        assert_eq!(
            inside,
            std::fs::read_to_string(&file).unwrap(),
            "{} differs from the CLI's copy: run `cargo test -p benthic-cli --test init -- --ignored sync_the_skill`",
            rel.display()
        );
    }
}

#[test]
#[ignore = "copies skills/benthic into the CLI"]
fn sync_the_skill() {
    let copy = Path::new(env!("CARGO_MANIFEST_DIR")).join("skill");
    let _ = std::fs::remove_dir_all(&copy);
    let status = Command::new("cp")
        .args(["-R"])
        .arg(root().join("skills/benthic"))
        .arg(&copy)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
#[ignore = "compiles the new app: slow and large; run by hand when the disk allows"]
fn the_new_app_compiles() {
    let dir = temp("compiles");
    let out = benthic(&dir, &["init", "--kit-path", kit().to_str().unwrap()]);
    assert!(out.status.success(), "{}", said(&out));
    let status = Command::new("cargo")
        .args(["check", "--offline"])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", root().join("target"))
        .status()
        .unwrap();
    assert!(status.success());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_link_in_the_way_stops_it_too() {
    // A dangling link where a file would go counts as in the way; nothing is written through it.
    let dir = temp("dangling-link");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
    let target = dir.join("elsewhere.rs");
    std::os::unix::fs::symlink(&target, dir.join("src/theme.rs")).unwrap();
    let out = benthic(&dir, &["init", "--kit-path", kit().to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(said(&out).contains("src/theme.rs"), "{}", said(&out));
    assert!(!target.exists(), "nothing was written through the link");
    let _ = std::fs::remove_dir_all(&dir);
}
