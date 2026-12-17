//! Builds the site that is in this repository, as GitHub does, but into a
//! folder of its own.

use std::{
    fs,
    path::{Path, PathBuf},
};

use tempfile::TempDir;

const CONFIG: &str = "title = \"T\"\nauthor = \"A\"\n";

/// The repository's own content, with one post more so that every kind of page
/// is there. `config` takes the place of `site.toml`, if given.
fn built(config: Option<&str>) -> TempDir {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let root = tempfile::tempdir().unwrap();
    copy(&repository.join("content"), &root.path().join("content"));
    fs::create_dir_all(root.path().join("content/posts")).unwrap();
    fs::write(
        root.path().join("content/posts/a-test.md"),
        "---\ntitle: Salt & <script>pepper</script>\nsummary: S\ndate: 2026-12-17\n---\n\
         <script>alert(1)</script>\n",
    )
    .unwrap();
    match config {
        Some(text) => fs::write(root.path().join("site.toml"), text).unwrap(),
        None => {
            fs::copy(repository.join("site.toml"), root.path().join("site.toml")).unwrap();
        }
    }
    bootstrap::start(root.path()).build.build().unwrap();
    root
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn read(root: &TempDir, path: &str) -> String {
    let path = root.path().join("dist").join(path);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn html_files(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(html_files(&path));
        } else if path.extension().is_some_and(|e| e == "html") {
            found.push(path);
        }
    }
    found
}

#[test]
fn every_page_is_there() {
    let root = built(None);
    assert!(read(&root, "index.html").contains("I'm a software engineer trained in"));
    assert!(read(&root, "projects/index.html").contains("Story pictures"));
    assert!(read(&root, "writing/index.html").contains("/writing/a-test/"));
    assert!(read(&root, "writing/a-test/index.html").contains("<h1>Salt &amp; "));
    assert!(read(&root, "about/index.html").contains("<h1>About</h1>"));
}

#[test]
fn the_feed_is_xml() {
    let root = built(None);
    let text = read(&root, "feed.xml");
    let xml = roxmltree::Document::parse(&text).unwrap();
    assert_eq!(xml.root_element().tag_name().name(), "rss");
}

#[test]
fn no_page_has_a_script() {
    let root = built(None);
    let pages = html_files(&root.path().join("dist"));
    assert!(pages.len() >= 5);
    for page in pages {
        let html = fs::read_to_string(&page).unwrap().to_lowercase();
        assert!(!html.contains("<script"), "{}", page.display());
    }
}

#[test]
fn links_inside_the_site_lead_somewhere() {
    let root = built(None);
    let dist = root.path().join("dist");
    for page in html_files(&dist) {
        let html = fs::read_to_string(&page).unwrap();
        for part in html.split("href=\"/").skip(1) {
            let link = part.split('"').next().unwrap();
            let (path, id) = link.split_once('#').unwrap_or((link, ""));
            let mut file = dist.join(path);
            if file.is_dir() {
                file.push("index.html");
            }
            let target = fs::read_to_string(&file)
                .unwrap_or_else(|e| panic!("/{link} in {}: {e}", page.display()));
            assert!(id.is_empty() || target.contains(&format!("id=\"{id}\"")));
        }
    }
}

#[test]
fn only_a_domain_gives_a_cname() {
    let without = built(Some(CONFIG));
    assert!(!without.path().join("dist/CNAME").exists());
    let github = "https://brunodslilly.github.io/writing/a-test/";
    assert!(read(&without, "feed.xml").contains(github));
    assert!(read(&without, "writing/a-test/index.html").contains(github));

    let with = built(Some(&format!("{CONFIG}domain = \"example.com\"\n")));
    assert_eq!(read(&with, "CNAME").trim(), "example.com");
    let own = "https://example.com/writing/a-test/";
    for file in ["feed.xml", "writing/a-test/index.html"] {
        let text = read(&with, file);
        assert!(text.contains(own) && !text.contains("github.io"), "{file}");
    }
}
