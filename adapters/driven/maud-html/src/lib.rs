//! Draws the pages and the feed with Maud. Every page has the one layout, with
//! its styles inside, so that a page is a single request. No JavaScript.

mod feed;

use domain::{Page, Post, RichText, Site, SiteConfig};
use maud::{DOCTYPE, Html, html};
use ports::driven::{FEED, Renderer};

const STYLE: Html = Html::from_already_escaped_const(include_str!("style.css"));
/// How many posts the home page shows.
const LATEST: usize = 5;

pub struct MaudHtml;

impl Renderer for MaudHtml {
    fn page(&self, site: &Site, page: &Page) -> String {
        let (title, about, main) = match page {
            Page::Home => (None, &*site.profile().working_line, home(site)),
            Page::Projects => (
                Some("Projects"),
                "What I built: what worked, what broke and what it cost.",
                projects(site),
            ),
            Page::Writing => (
                Some("Writing"),
                "Everything I wrote, newest first.",
                writing(site),
            ),
            Page::About => (Some("About"), &*site.profile().working_line, about(site)),
            Page::Post(slug) => match site.post(slug) {
                Some(post) => (Some(&*post.title), &*post.summary, article(post)),
                // `Site::pages` only names posts that exist.
                None => (Some("Not found"), "", html! { h1 { "Not found" } }),
            },
        };
        layout(site.config(), page, title, about, &main).into_string()
    }

    fn feed(&self, site: &Site) -> String {
        feed::feed(site)
    }
}

fn layout(
    config: &SiteConfig,
    page: &Page,
    title: Option<&str>,
    description: &str,
    main: &Html,
) -> Html {
    let base = config.base_url();
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title {
                    @if let Some(title) = title { (title) " · " }
                    (config.title)
                }
                meta name="description" content=(description);
                meta name="author" content=(config.author);
                meta name="color-scheme" content="light dark";
                link rel="canonical" href={ (base) (page.path()) };
                link rel="alternate" type="application/rss+xml" title=(config.title)
                    href={ "/" (FEED) };
                // Keeps browsers from asking for an icon that is not there.
                link rel="icon" href="data:,";
                style { (STYLE) }
            }
            body {
                a.skip href="#main" { "Skip to content" }
                header {
                    a.name href="/" { (config.title) }
                    nav {
                        (tab(page, &Page::Projects, "Projects"))
                        (tab(page, &Page::Writing, "Writing"))
                        (tab(page, &Page::About, "About"))
                    }
                }
                main id="main" { (main) }
                footer {
                    span { (config.author) }
                    @if let Some(email) = &config.email {
                        a href={ "mailto:" (email) } { "Email" }
                    }
                    @if let Some(handle) = &config.x_handle {
                        a href={ "https://x.com/" (handle) } { "@" (handle) " on X" }
                    }
                    a href={ "/" (FEED) } { "RSS" }
                }
            }
        }
    }
}

fn tab(here: &Page, page: &Page, name: &str) -> Html {
    let current = match here {
        Page::Post(_) if *page == Page::Writing => Some("true"),
        _ if here == page => Some("page"),
        _ => None,
    };
    html! { a href=(page.path()) aria-current=[current] { (name) } }
}

fn home(site: &Site) -> Html {
    html! {
        h1.lead { (site.profile().working_line) }
        section {
            h2 { "Projects" }
            ul.list {
                @for project in site.projects() {
                    li {
                        a href={ (Page::Projects.path()) "#" (project.slug) } { (project.title) }
                        p { (project.summary) }
                    }
                }
            }
        }
        section {
            h2 { "Latest writing" }
            (posts(site.posts().iter().take(LATEST)))
        }
    }
}

fn projects(site: &Site) -> Html {
    html! {
        h1 { "Projects" }
        @for project in site.projects() {
            article.project id=(project.slug) {
                h2 { (project.title) }
                p.summary { (project.summary) }
                (rich(&project.body))
            }
        }
    }
}

fn writing(site: &Site) -> Html {
    html! {
        h1 { "Writing" }
        (posts(site.posts().iter()))
    }
}

fn posts<'a>(posts: impl ExactSizeIterator<Item = &'a Post>) -> Html {
    html! {
        @if posts.len() == 0 {
            p.quiet { "Writing coming soon." }
        } @else {
            ul.list {
                @for post in posts {
                    li {
                        a href=(Page::Post(post.slug.clone()).path()) { (post.title) }
                        " " (day(post))
                        p { (post.summary) }
                    }
                }
            }
        }
    }
}

fn article(post: &Post) -> Html {
    html! {
        article {
            h1 { (post.title) }
            p { (day(post)) }
            (rich(&post.body))
        }
    }
}

fn about(site: &Site) -> Html {
    html! {
        h1 { "About" }
        (rich(&site.profile().about))
    }
}

fn day(post: &Post) -> Html {
    html! { time.quiet datetime=(post.date) { (post.date.long()) } }
}

fn rich(text: &RichText) -> Html {
    Html::from_already_escaped(text.0.clone())
}

#[cfg(test)]
mod tests {
    use domain::{Content, Domain, Email, XHandle};

    use super::*;

    fn draw(content: Content, page: &Page) -> String {
        MaudHtml.page(&Site::new(content).unwrap(), page)
    }

    #[test]
    fn titles_are_escaped_and_bodies_are_not() {
        let content = fakes::content();
        let post = Page::Post(content.posts[0].slug.clone());
        let html = draw(content, &post);
        assert!(
            html.contains("<h1>Faster &lt;and&gt; cheaper</h1>"),
            "{html}"
        );
        assert!(html.contains("<p>The whole story.</p>"));
        assert!(html.contains("December 17, 2026"));
    }

    #[test]
    fn the_canonical_address_follows_the_domain() {
        let mut content = fakes::content();
        let canonical = |url| format!("<link rel=\"canonical\" href=\"{url}/projects/\">");
        let github = canonical("https://brunodslilly.github.io");
        assert!(draw(content.clone(), &Page::Projects).contains(&github));
        content.config.domain = Some(Domain::parse("example.com").unwrap());
        let own = canonical("https://example.com");
        assert!(draw(content, &Page::Projects).contains(&own));
    }

    #[test]
    fn contact_links_show_only_when_filled_in() {
        let mut content = fakes::content();
        let without = draw(content.clone(), &Page::Home);
        assert!(!without.contains("mailto:") && !without.contains("x.com"));
        content.config.email = Some(Email::parse("me@example.com").unwrap());
        content.config.x_handle = Some(XHandle::parse("@me").unwrap());
        let with = draw(content, &Page::Home);
        assert!(with.contains("mailto:me@example.com"));
        assert!(with.contains("https://x.com/me"));
    }

    #[test]
    fn the_working_line_is_read_only_on_the_home_page() {
        let shown = |page| {
            let html = draw(fakes::content(), page);
            let (_, body) = html.split_once("<body>").unwrap();
            body.contains("I build things &amp; test them.")
        };
        assert!(shown(&Page::Home));
        assert!(!shown(&Page::About));
    }

    #[test]
    fn without_posts_the_writing_is_coming_soon() {
        let mut content = fakes::content();
        content.posts.clear();
        for page in [Page::Home, Page::Writing] {
            assert!(draw(content.clone(), &page).contains("Writing coming soon."));
        }
    }
}
