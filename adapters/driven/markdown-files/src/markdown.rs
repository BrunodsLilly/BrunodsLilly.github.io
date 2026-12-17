use domain::RichText;
use pulldown_cmark::{Event, Options, Parser, html};

/// Raw HTML in the text is shown as written, never passed on to the page. That
/// keeps scripts and trackers out.
pub fn to_html(markdown: &str) -> RichText {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_SMART_PUNCTUATION;
    let events = Parser::new_ext(markdown, options).map(|event| match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    RichText(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_becomes_html() {
        let html = to_html("### It's *fast*\n\n- one\n").0;
        assert!(html.contains("<h3>It’s <em>fast</em></h3>"), "{html}");
        assert!(html.contains("<li>one</li>"), "{html}");
    }

    #[test]
    fn raw_html_is_only_text() {
        let html = to_html("<script>alert(1)</script>\n\nHi <img src=x onerror=y>\n").0;
        assert!(
            !html.contains("<script") && !html.contains("<img"),
            "{html}"
        );
        assert!(html.contains("&lt;script&gt;"), "{html}");
    }
}
