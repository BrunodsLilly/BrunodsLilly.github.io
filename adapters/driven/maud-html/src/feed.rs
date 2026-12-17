use domain::{Page, Site};
use maud::{Html, html};
use ports::driven::FEED;

const XML: Html = Html::from_already_escaped_const("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");

/// RSS 2.0. Maud writes and escapes XML as well as HTML, as long as no element
/// has a name that HTML leaves unclosed; `link {}` with braces is closed.
pub fn feed(site: &Site) -> String {
    let config = site.config();
    let base = config.base_url();
    html! {
        (XML)
        rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" {
            channel {
                title { (config.title) }
                link { (base) "/" }
                description { (site.profile().working_line) }
                language { "en" }
                atom:link href={ (base) "/" (FEED) } rel="self" type="application/rss+xml" {}
                @for post in site.posts() {
                    @let url = format!("{base}{}", Page::Post(post.slug.clone()).path());
                    item {
                        title { (post.title) }
                        link { (url) }
                        guid { (url) }
                        pubDate { (post.date.rfc_822()) }
                        description { (post.summary) }
                    }
                }
            }
        }
    }
    .into_string()
}

#[cfg(test)]
mod tests {
    use domain::Domain;

    use super::*;

    #[test]
    fn the_feed_is_xml_with_every_post() {
        let mut content = fakes::content();
        content.config.domain = Some(Domain::parse("example.com").unwrap());
        let text = feed(&Site::new(content).unwrap());
        let xml = roxmltree::Document::parse(&text).unwrap();
        let item = xml.descendants().find(|n| n.has_tag_name("item")).unwrap();
        let field = |name| {
            let node = item.children().find(|n| n.has_tag_name(name)).unwrap();
            node.text().unwrap()
        };
        assert_eq!(field("title"), "Faster <and> cheaper");
        assert_eq!(field("link"), "https://example.com/writing/first-post/");
        assert_eq!(field("pubDate"), "Thu, 17 Dec 2026 00:00:00 GMT");
    }
}
