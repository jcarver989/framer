use framer::testing::{render_into, render_preset};
use framer::{MemoryFs, Mode, Project, Result};
use framer_presets::{Dist, Release, ReleasePlz};
use indoc::indoc;

#[test]
fn applied_alone_generates_only_the_release_files() -> Result<()> {
    let existing = MemoryFs::new()
        .with_file("Cargo.toml", CARGO_TOML)
        .with_file("mise.toml", MISE_TOML);

    let fs = render_into(&project(full_release()), existing)?;

    assert!(
        file(&fs, "release-plz.toml").contains("git_tag_name = \"{{ package }}-v{{ version }}\"\n")
    );
    assert!(file(&fs, ".github/workflows/release-plz.yml").contains("command: release-pr\n"));
    assert!(file(&fs, "dist-workspace.toml").contains("cargo-dist-version = \"0.34.0\"\n"));
    assert_eq!(
        file(&fs, "Cargo.toml"),
        format!("{CARGO_TOML}\n[profile.dist]\ninherits = \"release\"\nlto = \"thin\"\n")
    );
    assert_eq!(file(&fs, "mise.toml"), MISE_TOML);
    for path in [
        ".github/workflows/ci.yml",
        ".tool-versions",
        "rust-toolchain.toml",
        "rustfmt.toml",
    ] {
        assert_eq!(fs.get(path), None, "{path} was generated");
    }
    Ok(())
}

#[test]
fn release_plz_alone_leaves_cargo_toml_alone() -> Result<()> {
    let fs = render_preset(Release::new().release_plz(ReleasePlz::new()))?;

    assert!(fs.get("release-plz.toml").is_some());
    assert_eq!(fs.get("Cargo.toml"), None);
    assert_eq!(fs.get("dist-workspace.toml"), None);
    Ok(())
}

#[test]
fn dropping_dist_removes_its_profile() -> Result<()> {
    let existing = MemoryFs::new().with_file("Cargo.toml", CARGO_TOML);
    let mut fs = render_into(&project(full_release()), existing)?;

    project(Release::new().release_plz(ReleasePlz::new())).synth_with(&mut fs, Mode::Write)?;

    assert_eq!(fs.get("dist-workspace.toml"), None);
    assert!(!file(&fs, "Cargo.toml").contains("[profile.dist]"));
    assert!(file(&fs, "Cargo.toml").contains("[profile.release]\nlto = \"fat\"\n"));
    Ok(())
}

const CARGO_TOML: &str = indoc! {r#"
    [workspace]
    members = ["crates/*"]

    [profile.release]
    lto = "fat"
"#};

const MISE_TOML: &str = indoc! {r#"
    [tasks.verify]
    run = "cargo test"
"#};

fn full_release() -> Release {
    Release::new()
        .release_plz(ReleasePlz::new())
        .dist(Dist::new())
}

fn project(release: Release) -> Project {
    let mut project = Project::new();
    project.apply(release);
    project
}

fn file<'a>(fs: &'a MemoryFs, path: &str) -> &'a str {
    fs.get(path)
        .unwrap_or_else(|| panic!("{path} was not generated"))
}
