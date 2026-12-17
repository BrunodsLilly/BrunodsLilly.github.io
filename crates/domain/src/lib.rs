//! What the site is made of, and the rules its content must follow.

mod config;
mod date;
mod page;
mod site;

pub use config::{Domain, Email, SiteConfig, XHandle};
pub use date::Date;
pub use page::Page;
pub use site::{Content, Post, Problem, Profile, Project, RichText, Site, Slug};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    #[error("\"{0}\" is not a usable name: use lowercase letters, digits and single hyphens")]
    Slug(String),
    #[error("\"{0}\" is not a date like 2026-12-17")]
    Date(String),
    #[error("\"{0}\" is not a domain: write only the name, like example.com")]
    Domain(String),
    #[error("\"{0}\" is not an email address")]
    Email(String),
    #[error("\"{0}\" is not an X handle")]
    XHandle(String),
}
