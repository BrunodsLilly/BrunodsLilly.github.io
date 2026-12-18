use domain::RichText;

/// What an HTML post may not hold, because it would run code or load another
/// site's page: the site needs no JavaScript and has no trackers.
const REFUSED: [&str; 6] = [
    "<script",
    "<iframe",
    "<object",
    "<embed",
    "javascript:",
    "<link",
];

/// An HTML post's text goes to the page as written, as long as nothing in it
/// runs code.
pub fn to_html(text: &str) -> Result<RichText, String> {
    let lower = text.to_ascii_lowercase();
    if let Some(found) = REFUSED.iter().find(|bad| lower.contains(*bad)) {
        return Err(format!("{found} is not allowed: posts run no code"));
    }
    if let Some(handler) = event_handler(&lower) {
        return Err(format!("{handler}= is not allowed: posts run no code"));
    }
    Ok(RichText(text.to_owned()))
}

/// The first `on...=` attribute, like `onclick=`, if any.
fn event_handler(lower: &str) -> Option<String> {
    lower.match_indices(" on").find_map(|(at, _)| {
        let rest = &lower[at + 1..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphabetic())
            .collect();
        let after = rest[name.len()..].trim_start();
        (name.len() > 2 && after.starts_with('=')).then_some(name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_and_svg_pass_as_written() {
        let text = "<style>p{}</style><svg><text>Turn on = off</text></svg>";
        assert_eq!(to_html(text).unwrap().0, text);
    }

    #[test]
    fn code_is_refused() {
        for bad in [
            "<SCRIPT>x()</SCRIPT>",
            "<img src=x onerror = y>",
            "<a href=\"javascript:x()\">a</a>",
            "<iframe src=x>",
        ] {
            assert!(to_html(bad).is_err(), "{bad}");
        }
    }
}
