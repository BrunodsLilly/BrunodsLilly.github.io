//! Reads the site from a folder: `site.toml`, and Markdown with front matter in
//! `content/about.md`, `content/projects/` and `content/posts/`. A post may also
//! be `NAME.html`: front matter, then HTML that goes to the page as written.

mod front;
mod markdown;
mod raw;

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use domain::{
    Content, Domain, Email, Post, Problem, Profile, Project, RichText, SiteConfig, Slug, XHandle,
};
use ports::driven::{ContentSource, SourceError};
use serde::Deserialize;

use front::Front;

const CONFIG: &str = "site.toml";
const CONTENT: &str = "content";
const ABOUT: &str = "content/about.md";
const PROJECTS: &str = "content/projects";
const POSTS: &str = "content/posts";

pub struct MarkdownFiles {
    root: PathBuf,
}

impl MarkdownFiles {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl ContentSource for MarkdownFiles {
    fn load(&self) -> Result<Content, SourceError> {
        let mut problems = Vec::new();
        let config = config(&self.read(CONFIG)?, &mut problems);
        self.expect_only_known(&mut problems)?;

        let text = self.read(ABOUT)?;
        let mut about = Front::read(ABOUT, &text);
        let profile = Profile {
            working_line: about.text("working_line"),
            draft: about.draft(),
            about: markdown::to_html(about.body()),
        };
        about.finish(&mut problems);

        let mut projects = Vec::new();
        for (path, slug) in self.pieces(PROJECTS, &[".md"], &mut problems)? {
            let text = self.read(&path)?;
            let mut front = Front::read(&path, &text);
            projects.push(Project {
                slug,
                title: front.text("title"),
                summary: front.text("summary"),
                order: front.number("order"),
                draft: front.draft(),
                body: markdown::to_html(front.body()),
            });
            front.finish(&mut problems);
        }

        let mut posts = Vec::new();
        for (path, slug) in self.pieces(POSTS, &[".md", ".html"], &mut problems)? {
            let text = self.read(&path)?;
            let mut front = Front::read(&path, &text);
            let (title, summary) = (front.text("title"), front.text("summary"));
            let (date, draft) = (front.date("date"), front.draft());
            let body = if path.ends_with(".html") {
                raw::to_html(front.body()).unwrap_or_else(|e| {
                    problems.push(problem(&path, e));
                    RichText(String::new())
                })
            } else {
                markdown::to_html(front.body())
            };
            front.finish(&mut problems);
            if let Some(date) = date {
                posts.push(Post {
                    slug,
                    title,
                    summary,
                    date,
                    body,
                    draft,
                });
            }
        }

        match config {
            Some(config) if problems.is_empty() => Ok(Content {
                config,
                profile,
                projects,
                posts,
            }),
            _ => Err(SourceError::Invalid(problems)),
        }
    }
}

impl MarkdownFiles {
    fn read(&self, path: &str) -> Result<String, SourceError> {
        fs::read_to_string(self.root.join(path)).map_err(|e| unreadable(path, &e))
    }

    /// A file where nobody looks would be left out without a word. It could also
    /// hold a draft that the check does not see.
    fn expect_only_known(&self, problems: &mut Vec<Problem>) -> Result<(), SourceError> {
        for path in self.list(CONTENT)? {
            if ![ABOUT, PROJECTS, POSTS].contains(&path.as_str()) {
                problems.push(misplaced(path));
            }
        }
        Ok(())
    }

    /// The files in a folder with one of these endings, each with the slug its
    /// name gives.
    fn pieces(
        &self,
        folder: &str,
        endings: &[&str],
        problems: &mut Vec<Problem>,
    ) -> Result<Vec<(String, Slug)>, SourceError> {
        let mut pieces = Vec::new();
        for path in self.list(folder)? {
            let name = path.strip_prefix(folder).unwrap_or(&path);
            let name = name.trim_start_matches('/');
            let stem = endings.iter().find_map(|end| name.strip_suffix(end));
            match stem.map(Slug::parse) {
                Some(Ok(slug)) if self.root.join(&path).is_file() => pieces.push((path, slug)),
                Some(Err(e)) => problems.push(problem(path, e)),
                _ => problems.push(misplaced(path)),
            }
        }
        Ok(pieces)
    }

    /// What is in a folder, by name. Hidden files are skipped. A missing folder
    /// is an empty one, because git does not keep empty folders.
    fn list(&self, folder: &str) -> Result<Vec<String>, SourceError> {
        let entries = match fs::read_dir(self.root.join(folder)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(unreadable(folder, &e)),
        };
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| unreadable(folder, &e))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                paths.push(format!("{folder}/{name}"));
            }
        }
        paths.sort();
        Ok(paths)
    }
}

fn unreadable(path: &str, error: &io::Error) -> SourceError {
    SourceError::Unreadable(format!("{}: {error}", Path::new(path).display()))
}

fn problem(place: impl Into<String>, reason: impl ToString) -> Problem {
    Problem {
        place: place.into(),
        reason: reason.to_string(),
    }
}

fn misplaced(path: String) -> Problem {
    problem(
        path,
        "does not belong here: content is about.md, projects/NAME.md and posts/NAME.md or NAME.html",
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    title: String,
    author: String,
    #[serde(default)]
    domain: String,
    #[serde(default)]
    x_handle: String,
    #[serde(default)]
    email: String,
}

fn config(text: &str, problems: &mut Vec<Problem>) -> Option<SiteConfig> {
    let file: ConfigFile = match toml::from_str(text) {
        Ok(file) => file,
        Err(e) => {
            problems.push(problem(CONFIG, e.to_string().trim_end()));
            return None;
        }
    };
    let mut note = |e| problems.push(problem(CONFIG, e));
    let domain = filled(&file.domain).map(Domain::parse).transpose();
    let x_handle = filled(&file.x_handle).map(XHandle::parse).transpose();
    let email = filled(&file.email).map(Email::parse).transpose();
    Some(SiteConfig {
        title: file.title,
        author: file.author,
        domain: domain.map_err(&mut note).ok().flatten(),
        x_handle: x_handle.map_err(&mut note).ok().flatten(),
        email: email.map_err(&mut note).ok().flatten(),
    })
}

fn filled(text: &str) -> Option<&str> {
    Some(text.trim()).filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABOUT_TEXT: &str = "---\nworking_line: I build.\n---\nHello.\n";
    const POST: &str = "---\ntitle: One\nsummary: Two\ndate: 2026-12-17\n---\nText.\n";

    /// A folder with a good site, changed by these files.
    fn load(files: &[(&str, &str)]) -> Result<Content, SourceError> {
        let root = tempfile::tempdir().unwrap();
        let good = [
            (CONFIG, "title = \"T\"\nauthor = \"A\"\n"),
            (ABOUT, ABOUT_TEXT),
        ];
        for (path, text) in good.iter().chain(files) {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        MarkdownFiles::new(root.path()).load()
    }

    fn problems(files: &[(&str, &str)]) -> Vec<String> {
        match load(files) {
            Err(SourceError::Invalid(problems)) => problems.iter().map(|p| p.to_string()).collect(),
            other => panic!("expected problems, got {other:?}"),
        }
    }

    #[test]
    fn a_site_is_read_from_its_files() {
        let content = load(&[
            ("content/posts/one.md", POST),
            (
                "content/projects/thing.md",
                "---\ntitle: \"Thing: a tool\"\nsummary: S\norder: 1\ndraft: true\n---\n",
            ),
            ("content/.DS_Store", ""),
        ])
        .unwrap();
        assert_eq!(content.config.domain, None);
        assert_eq!(content.profile.working_line, "I build.");
        assert_eq!(content.profile.about.0, "<p>Hello.</p>\n");
        assert_eq!(content.posts[0].slug.to_string(), "one");
        assert_eq!(content.projects[0].title, "Thing: a tool");
        assert!(content.projects[0].draft && !content.posts[0].draft);
    }

    #[test]
    fn contact_details_are_read_when_filled_in() {
        let content = load(&[(
            CONFIG,
            "title = \"T\"\nauthor = \"A\"\ndomain = \"example.com\"\nx_handle = \"@me\"\nemail = \"\"\n",
        )])
        .unwrap();
        assert_eq!(content.config.base_url(), "https://example.com");
        assert_eq!(content.config.x_handle.unwrap().to_string(), "me");
        assert_eq!(content.config.email, None);
    }

    #[test]
    fn all_problems_are_reported_with_their_files() {
        let found = problems(&[
            (
                CONFIG,
                "title = \"T\"\nauthor = \"A\"\ndomain = \"https://example.com\"\n",
            ),
            (
                "content/posts/one.md",
                "---\ntitle: One\ndraft: yes\nmood: good\n---\n",
            ),
            ("content/posts/Bad Name.md", POST),
            ("content/posts/later/two.md", POST),
            ("content/notes.md", POST),
        ]);
        for expected in [
            "site.toml: \"https://example.com\" is not a domain",
            "content/posts/one.md: summary is missing",
            "content/posts/one.md: date is missing",
            "content/posts/one.md: draft must be true or false",
            "content/posts/one.md: mood is not known here",
            "content/posts/Bad Name.md: \"Bad Name\" is not a usable name",
            "content/posts/later: does not belong here",
            "content/notes.md: does not belong here",
        ] {
            let hits = found.iter().filter(|p| p.starts_with(expected)).count();
            assert_eq!(hits, 1, "{expected} in {found:#?}");
        }
        assert_eq!(found.len(), 8);
    }

    #[test]
    fn an_html_post_goes_to_the_page_as_written() {
        let body = "<style>.a{}</style>\n<svg viewBox=\"0 0 1 1\"><text>Hi</text></svg>\n";
        let post = format!("---\ntitle: One\nsummary: Two\ndate: 2026-12-17\n---\n{body}");
        let content = load(&[("content/posts/one.html", &post)]).unwrap();
        assert_eq!(content.posts[0].slug.to_string(), "one");
        assert_eq!(content.posts[0].body.0, body);
    }

    #[test]
    fn an_html_post_may_not_run_code() {
        let post =
            "---\ntitle: One\nsummary: Two\ndate: 2026-12-17\n---\n<p onclick=\"x()\">Hi</p>\n";
        let found = problems(&[("content/posts/one.html", post)]);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with("content/posts/one.html: "),
            "{found:#?}"
        );
    }

    #[test]
    fn html_is_for_posts_only() {
        let found = problems(&[("content/projects/thing.html", POST)]);
        assert!(found[0].starts_with("content/projects/thing.html: does not belong here"));
    }

    #[test]
    fn a_missing_config_is_unreadable() {
        let empty = tempfile::tempdir().unwrap();
        let error = MarkdownFiles::new(empty.path()).load().unwrap_err();
        assert!(matches!(error, SourceError::Unreadable(what) if what.starts_with(CONFIG)));
    }
}
