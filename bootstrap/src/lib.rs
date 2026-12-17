//! Puts the app together. The only crate that knows the driven adapters.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use fs_writer::FsWriter;
use markdown_files::MarkdownFiles;
use maud_html::MaudHtml;
use ports::driving::{BuildSite, CheckSite};
use usecases::{Builder, Checker};

pub struct App {
    pub build: Arc<dyn BuildSite>,
    pub check: Arc<dyn CheckSite>,
    /// Where the built site is.
    pub dist: PathBuf,
}

/// `root` is the folder with `site.toml` and `content/`. The site goes to its
/// `dist/`.
pub fn start(root: &Path) -> App {
    let dist = root.join("dist");
    let source = Arc::new(MarkdownFiles::new(root));
    App {
        build: Arc::new(Builder {
            source: source.clone(),
            renderer: Arc::new(MaudHtml),
            writer: Arc::new(FsWriter::new(&dist)),
        }),
        check: Arc::new(Checker { source }),
        dist,
    }
}
