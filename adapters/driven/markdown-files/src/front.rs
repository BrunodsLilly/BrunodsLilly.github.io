//! The front matter: `key: value` lines between two lines of `---`, one value
//! each. It is the simple part of YAML that the site needs, read strictly.

use std::collections::BTreeMap;

use domain::{Date, Problem};

use crate::problem;

/// One file. Its fields are taken one by one, and [`Front::finish`] tells what
/// was wrong, along with any field that nobody took.
pub struct Front<'a> {
    path: &'a str,
    fields: BTreeMap<&'a str, &'a str>,
    body: &'a str,
    problems: Vec<Problem>,
    /// Without front matter, every field would be reported as missing too.
    found: bool,
}

impl<'a> Front<'a> {
    pub fn read(path: &'a str, text: &'a str) -> Self {
        let mut front = Self {
            path,
            fields: BTreeMap::new(),
            body: "",
            problems: Vec::new(),
            found: false,
        };
        let text = text.trim_start_matches('\u{feff}');
        let mut lines = text.split_inclusive('\n');
        let mut read = lines.next().unwrap_or_default().len();
        if text[..read].trim_end() != "---" {
            front.note("must start with front matter between two lines of ---");
            return front;
        }
        for line in lines {
            read += line.len();
            let line = line.trim();
            if line == "---" {
                front.found = true;
                front.body = &text[read..];
                return front;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line.split_once(':') {
                Some((key, value)) => {
                    let key = key.trim_end();
                    if front.fields.insert(key, unquoted(value.trim())).is_some() {
                        front.note(format!("{key} is there twice"));
                    }
                }
                None => front.note(format!("\"{line}\" is not a line like key: value")),
            }
        }
        front.note("has front matter without a closing ---");
        front
    }

    pub fn body(&self) -> &'a str {
        self.body
    }

    pub fn text(&mut self, key: &str) -> String {
        match self.fields.remove(key) {
            Some(value) if !value.is_empty() => value.to_owned(),
            _ => {
                if self.found {
                    self.note(format!("{key} is missing"));
                }
                String::new()
            }
        }
    }

    pub fn number(&mut self, key: &str) -> u32 {
        let text = self.text(key);
        text.parse().unwrap_or_else(|_| {
            if !text.is_empty() {
                self.note(format!("{key} must be a whole number"));
            }
            0
        })
    }

    pub fn date(&mut self, key: &str) -> Option<Date> {
        let text = self.text(key);
        if text.is_empty() {
            return None;
        }
        Date::parse(&text).map_err(|e| self.note(e)).ok()
    }

    /// Anything but a clear yes or no is a problem, so that no draft gets out
    /// because of how it was spelled.
    pub fn draft(&mut self) -> bool {
        match self.fields.remove("draft") {
            None | Some("false") => false,
            Some("true") => true,
            Some(_) => {
                self.note("draft must be true or false");
                true
            }
        }
    }

    pub fn finish(mut self, problems: &mut Vec<Problem>) {
        if self.found {
            for key in std::mem::take(&mut self.fields).into_keys() {
                self.note(format!("{key} is not known here"));
            }
        }
        problems.append(&mut self.problems);
    }

    fn note(&mut self, reason: impl ToString) {
        self.problems.push(problem(self.path, reason));
    }
}

fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .iter()
        .find_map(|&quote| value.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reasons(text: &str) -> Vec<String> {
        let mut problems = Vec::new();
        Front::read("a.md", text).finish(&mut problems);
        problems.into_iter().map(|p| p.reason).collect()
    }

    #[test]
    fn the_body_starts_after_the_second_line() {
        let mut front = Front::read("a.md", "---\r\ntitle: 'A: b'\r\n---\r\nOne\n\n---\n\nTwo\n");
        assert_eq!(front.text("title"), "A: b");
        assert_eq!(front.body(), "One\n\n---\n\nTwo\n");
    }

    #[test]
    fn a_file_without_front_matter_gets_one_clear_problem() {
        assert_eq!(reasons("Just text").len(), 1);
        assert_eq!(reasons("").len(), 1);
        assert_eq!(reasons("---\ntitle: A\n").len(), 1);
    }

    #[test]
    fn slips_in_the_lines_are_found() {
        assert_eq!(
            reasons("---\nwhat\n---\n"),
            ["\"what\" is not a line like key: value"]
        );
        assert!(reasons("---\na: 1\na: 2\n---\n").contains(&"a is there twice".to_owned()));
    }

    #[test]
    fn an_unclear_draft_counts_as_one() {
        for value in ["True", "yes", "true # later", ""] {
            let text = format!("---\ndraft: {value}\n---\n");
            let mut front = Front::read("a.md", &text);
            assert!(front.draft(), "{value}");
            assert_eq!(front.problems.len(), 1, "{value}");
        }
    }
}
