use domain::{Content, Page, Problem, Site};

pub trait ContentSource: Send + Sync {
    /// Everything that was written, drafts included: the rules are the domain's.
    fn load(&self) -> Result<Content, SourceError>;
}

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("the content has {} problems", .0.len())]
    Invalid(Vec<Problem>),
    /// What could not be read, and why.
    #[error("cannot read {0}")]
    Unreadable(String),
}

pub trait Renderer: Send + Sync {
    fn page(&self, site: &Site, page: &Page) -> String;
    /// The RSS feed, which lives at [`FEED`].
    fn feed(&self, site: &Site) -> String;
}

/// The feed's file, at the top of the site.
pub const FEED: &str = "feed.xml";

pub trait SiteWriter: Send + Sync {
    /// Puts these files in place of everything written before.
    fn replace(&self, files: &[SiteFile]) -> Result<(), WriteError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteFile {
    /// Inside the site, with `/` between the parts.
    pub path: String,
    pub text: String,
}

#[derive(Debug, thiserror::Error)]
#[error("cannot write {0}")]
pub struct WriteError(pub String);
