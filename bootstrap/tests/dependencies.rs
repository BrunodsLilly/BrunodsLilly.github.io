//! Dependencies point inward, and the inside touches nothing outside. A new
//! crate needs a line in `allowed`.

use std::{fs, path::Path};

use cargo_metadata::{DependencyKind, MetadataCommand};

const INSIDE: &[&str] = &["domain", "ports", "usecases"];

/// The workspace crates each crate may use. Test-only dependencies are free.
fn allowed(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "domain" => &[],
        "ports" => &["domain"],
        "usecases" | "fakes" | "markdown-files" | "maud-html" => &["domain", "ports"],
        "fs-writer" | "web" => &["ports"],
        "bootstrap" => &[
            "fs-writer",
            "markdown-files",
            "maud-html",
            "ports",
            "usecases",
        ],
        // The command that starts the preview is also the program.
        "cli" => &["bootstrap", "ports", "web"],
        _ => return None,
    })
}

#[test]
fn dependencies_point_inward() {
    let metadata = MetadataCommand::new().no_deps().exec().unwrap();
    let packages = metadata.workspace_packages();
    let names: Vec<_> = packages.iter().map(|p| p.name.to_string()).collect();
    for package in &packages {
        let name = package.name.as_str();
        let may_use = allowed(name).unwrap_or_else(|| panic!("{name} has no rule"));
        assert_eq!(
            package.publish,
            Some(vec![]),
            "{name} must not be published"
        );
        for dependency in &package.dependencies {
            let other = dependency.name.as_str();
            if dependency.kind != DependencyKind::Normal {
                continue;
            }
            if names.iter().any(|n| n == other) {
                assert!(may_use.contains(&other), "{name} must not use {other}");
            } else if INSIDE.contains(&name) {
                assert_eq!(other, "thiserror", "{name} is on the inside");
            }
        }
        if INSIDE.contains(&name) {
            let root = package.manifest_path.parent().unwrap();
            stays_inside(root.join("src").as_std_path());
        }
    }
}

fn stays_inside(folder: &Path) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            stays_inside(&path);
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for word in ["std::fs", "std::net", "std::process", "std::env"] {
            assert!(!text.contains(word), "{} uses {word}", path.display());
        }
    }
}
