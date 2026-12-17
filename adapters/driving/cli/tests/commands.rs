//! Runs the real program on a folder of its own.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use tempfile::TempDir;

const ABOUT: &str = "content/about.md";
const PROJECT: &str = "content/projects/thing.md";
const POST: &str = "content/posts/one.md";

fn site(root: &Path, command: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_site"))
        .arg(command)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap()
}

/// A good site, in which the file `draft` is marked as one.
fn folder(draft: &str) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    let files = [
        (ABOUT, "working_line: I build."),
        (PROJECT, "title: A\nsummary: B\norder: 1"),
        (POST, "title: A\nsummary: B\ndate: 2026-12-17"),
    ];
    for (path, fields) in files {
        let text = format!("---\n{fields}\ndraft: {}\n---\nText.\n", path == draft);
        let path = root.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fs::write(
        root.path().join("site.toml"),
        "title = \"T\"\nauthor = \"A\"\n",
    )
    .unwrap();
    root
}

#[test]
fn good_content_passes_the_check_and_is_built() {
    let root = folder("");
    assert!(site(root.path(), "check").status.success());
    assert!(!root.path().join("dist").exists());
    assert!(site(root.path(), "build").status.success());
    assert!(root.path().join("dist/writing/one/index.html").exists());
}

#[test]
fn a_draft_anywhere_fails_the_check_and_the_build() {
    for draft in [ABOUT, PROJECT, POST] {
        let root = folder(draft);
        let check = site(root.path(), "check");
        assert!(!check.status.success(), "{draft}");
        let said = String::from_utf8(check.stderr).unwrap();
        assert!(said.contains("is a draft"), "{said}");
        assert!(!site(root.path(), "build").status.success(), "{draft}");
        assert!(!root.path().join("dist").exists());
    }
}
