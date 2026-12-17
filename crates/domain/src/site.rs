use std::{collections::HashSet, fmt};

use crate::{Date, DomainError, Page, SiteConfig};

/// The part of an address that names one piece, such as `story-pictures`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Slug(String);

impl Slug {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let word = |w: &str| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        };
        if text.split('-').all(word) {
            Ok(Self(text.to_owned()))
        } else {
            Err(DomainError::Slug(text.to_owned()))
        }
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Formatted text as HTML that is ready for a page. Whoever makes one must
/// leave out raw HTML from the author, so that no script can slip in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichText(pub String);

/// Who the site is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub working_line: String,
    pub about: RichText,
    pub draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub slug: Slug,
    pub title: String,
    pub summary: String,
    /// The lowest comes first.
    pub order: u32,
    pub body: RichText,
    pub draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub slug: Slug,
    pub title: String,
    pub summary: String,
    pub date: Date,
    pub body: RichText,
    pub draft: bool,
}

/// Everything that was written, before the rules were checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    pub config: SiteConfig,
    pub profile: Profile,
    pub projects: Vec<Project>,
    pub posts: Vec<Post>,
}

/// Something in the content that must be fixed before the site can be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub place: String,
    pub reason: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.place, self.reason)
    }
}

/// Content that follows the rules, in the order it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    config: SiteConfig,
    profile: Profile,
    projects: Vec<Project>,
    posts: Vec<Post>,
}

impl Site {
    /// Fails with every problem there is, not only the first.
    pub fn new(content: Content) -> Result<Self, Vec<Problem>> {
        let Content {
            config,
            profile,
            mut projects,
            mut posts,
        } = content;

        let mut problems = Vec::new();
        check("about", profile.draft, &mut problems);
        let mut seen = HashSet::new();
        for project in &projects {
            let place = format!("project {}", project.slug);
            check(&place, project.draft, &mut problems);
            once(&mut seen, &project.slug, place, &mut problems);
        }
        seen.clear();
        for post in &posts {
            let place = format!("post {}", post.slug);
            check(&place, post.draft, &mut problems);
            once(&mut seen, &post.slug, place, &mut problems);
        }
        if !problems.is_empty() {
            return Err(problems);
        }

        projects.sort_by(|a, b| (a.order, &a.title).cmp(&(b.order, &b.title)));
        posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));
        Ok(Self {
            config,
            profile,
            projects,
            posts,
        })
    }

    pub fn config(&self) -> &SiteConfig {
        &self.config
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// By their order.
    pub fn projects(&self) -> &[Project] {
        &self.projects
    }

    /// Newest first.
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    pub fn post(&self, slug: &Slug) -> Option<&Post> {
        self.posts.iter().find(|post| post.slug == *slug)
    }

    pub fn pages(&self) -> Vec<Page> {
        let mut pages = vec![Page::Home, Page::Projects, Page::Writing, Page::About];
        pages.extend(self.posts.iter().map(|post| Page::Post(post.slug.clone())));
        pages
    }
}

fn check(place: &str, draft: bool, problems: &mut Vec<Problem>) {
    if draft {
        problems.push(Problem {
            place: place.to_owned(),
            reason: "is a draft, and drafts must stay out of this public repository".to_owned(),
        });
    }
}

fn once<'a>(
    seen: &mut HashSet<&'a Slug>,
    slug: &'a Slug,
    place: String,
    problems: &mut Vec<Problem>,
) {
    if !seen.insert(slug) {
        problems.push(Problem {
            place,
            reason: "is there twice".to_owned(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(slug: &str, date: &str) -> Post {
        Post {
            slug: Slug::parse(slug).unwrap(),
            title: slug.to_owned(),
            summary: String::new(),
            date: Date::parse(date).unwrap(),
            body: RichText(String::new()),
            draft: false,
        }
    }

    fn project(slug: &str, order: u32) -> Project {
        Project {
            slug: Slug::parse(slug).unwrap(),
            title: slug.to_owned(),
            summary: String::new(),
            order,
            body: RichText(String::new()),
            draft: false,
        }
    }

    fn content(projects: Vec<Project>, posts: Vec<Post>) -> Content {
        Content {
            config: SiteConfig {
                title: "T".to_owned(),
                author: "A".to_owned(),
                domain: None,
                x_handle: None,
                email: None,
            },
            profile: Profile {
                working_line: "I build.".to_owned(),
                about: RichText(String::new()),
                draft: false,
            },
            projects,
            posts,
        }
    }

    #[test]
    fn slugs_are_plain() {
        for good in ["a", "story-pictures", "2026-review"] {
            assert!(Slug::parse(good).is_ok(), "{good}");
        }
        for bad in ["", "A", "a_b", "-a", "a-", "a--b", "a/b", "..", "é"] {
            assert!(Slug::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn newest_posts_and_lowest_orders_come_first() {
        let site = Site::new(content(
            vec![project("second", 2), project("first", 1)],
            vec![post("old", "2026-01-01"), post("new", "2026-12-17")],
        ))
        .unwrap();
        assert_eq!(site.projects()[0].title, "first");
        assert_eq!(site.posts()[0].title, "new");
        assert_eq!(site.pages().len(), 6);
    }

    #[test]
    fn every_draft_and_double_is_named() {
        let mut content = content(
            vec![project("one", 1)],
            vec![post("two", "2026-01-01"), post("two", "2026-01-02")],
        );
        content.profile.draft = true;
        content.projects[0].draft = true;
        content.posts[0].draft = true;
        let problems = Site::new(content).unwrap_err();
        let places: Vec<_> = problems.iter().map(|p| p.place.as_str()).collect();
        assert_eq!(places, ["about", "project one", "post two", "post two"]);
    }
}
