use domain::Problem;

use crate::driven::{SourceError, WriteError};

pub trait BuildSite: Send + Sync {
    /// Writes the whole site, replacing the last one. If anything is wrong with
    /// the content, drafts included, nothing is written.
    fn build(&self) -> AppResult<Built>;
}

pub trait CheckSite: Send + Sync {
    /// Looks for problems in the content and writes nothing.
    fn check(&self) -> AppResult<Checked>;
}

/// The files that were written, as paths inside the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checked {
    pub projects: usize,
    pub posts: usize,
}

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("the content has problems:\n{}", list(.0))]
    Invalid(Vec<Problem>),
    #[error("cannot read {0}")]
    Unreadable(String),
    #[error(transparent)]
    Write(#[from] WriteError),
}

impl From<SourceError> for AppError {
    fn from(error: SourceError) -> Self {
        match error {
            SourceError::Invalid(problems) => Self::Invalid(problems),
            SourceError::Unreadable(what) => Self::Unreadable(what),
        }
    }
}

fn list(problems: &[Problem]) -> String {
    let lines: Vec<_> = problems.iter().map(|p| format!("  {p}")).collect();
    lines.join("\n")
}
