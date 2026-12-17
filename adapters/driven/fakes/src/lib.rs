//! Stand-ins for the driven ports, for tests.

use std::sync::{Mutex, PoisonError};

use domain::{Content, Date, Page, Post, Profile, Project, RichText, Site, SiteConfig, Slug};
use ports::driven::{ContentSource, Renderer, SiteFile, SiteWriter, SourceError, WriteError};

/// One project and one post, with no domain and no contact details.
pub fn content() -> Content {
    let slug = |text| Slug::parse(text).expect("a good slug");
    Content {
        config: SiteConfig {
            title: "A site".to_owned(),
            author: "Someone".to_owned(),
            domain: None,
            x_handle: None,
            email: None,
        },
        profile: Profile {
            working_line: "I build things & test them.".to_owned(),
            about: RichText("<p>About me.</p>".to_owned()),
            draft: false,
        },
        projects: vec![Project {
            slug: slug("a-project"),
            title: "A project".to_owned(),
            summary: "What it is.".to_owned(),
            order: 1,
            body: RichText("<p>How it went.</p>".to_owned()),
            draft: false,
        }],
        posts: vec![Post {
            slug: slug("first-post"),
            title: "Faster <and> cheaper".to_owned(),
            summary: "What I learned.".to_owned(),
            date: Date::parse("2026-12-17").expect("a good date"),
            body: RichText("<p>The whole story.</p>".to_owned()),
            draft: false,
        }],
    }
}

pub struct FixedContent(pub Content);

impl ContentSource for FixedContent {
    fn load(&self) -> Result<Content, SourceError> {
        Ok(self.0.clone())
    }
}

pub struct PlainRenderer;

impl Renderer for PlainRenderer {
    fn page(&self, _: &Site, page: &Page) -> String {
        format!("page {}", page.path())
    }

    fn feed(&self, site: &Site) -> String {
        format!("feed of {}", site.posts().len())
    }
}

/// Keeps what was written last.
#[derive(Default)]
pub struct MemoryWriter(Mutex<Vec<SiteFile>>);

impl MemoryWriter {
    pub fn paths(&self) -> Vec<String> {
        self.files().into_iter().map(|file| file.path).collect()
    }

    pub fn text(&self, path: &str) -> Option<String> {
        let file = self.files().into_iter().find(|file| file.path == path);
        file.map(|file| file.text)
    }

    fn files(&self) -> Vec<SiteFile> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl SiteWriter for MemoryWriter {
    fn replace(&self, files: &[SiteFile]) -> Result<(), WriteError> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = files.to_vec();
        Ok(())
    }
}
