use std::fmt;

use crate::DomainError;

/// Where GitHub serves the site while it has no domain of its own.
const GITHUB_URL: &str = "https://brunodslilly.github.io";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteConfig {
    pub title: String,
    pub author: String,
    pub domain: Option<Domain>,
    pub x_handle: Option<XHandle>,
    pub email: Option<Email>,
}

impl SiteConfig {
    /// The site's address, without a slash at the end.
    pub fn base_url(&self) -> String {
        match &self.domain {
            Some(domain) => format!("https://{domain}"),
            None => GITHUB_URL.to_owned(),
        }
    }
}

/// A bare host name, such as `example.com`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Domain(String);

impl Domain {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let label = |l: &str| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        if text.len() <= 253 && text.contains('.') && text.split('.').all(label) {
            Ok(Self(text.to_owned()))
        } else {
            Err(DomainError::Domain(text.to_owned()))
        }
    }
}

impl fmt::Display for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An X handle, kept without the `@`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XHandle(String);

impl XHandle {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let name = text.strip_prefix('@').unwrap_or(text);
        let fits = (1..=15).contains(&name.len());
        if fits && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            Ok(Self(name.to_owned()))
        } else {
            Err(DomainError::XHandle(text.to_owned()))
        }
    }
}

impl fmt::Display for XHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    /// Catches slips, such as a missing `@`. It does not prove that mail arrives.
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let plain = !text.contains(|c: char| c.is_whitespace() || "<>\"?&%".contains(c));
        match text.split_once('@') {
            Some((name, host))
                if plain && !name.is_empty() && Domain::parse(&host.to_lowercase()).is_ok() =>
            {
                Ok(Self(text.to_owned()))
            }
            _ => Err(DomainError::Email(text.to_owned())),
        }
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_domain_is_only_the_name() {
        for good in ["example.com", "8i8.dev", "www.my-site.co.uk"] {
            assert!(Domain::parse(good).is_ok(), "{good}");
        }
        for bad in [
            "",
            "example",
            "https://example.com",
            "example.com/",
            "Example.com",
            "-a.com",
            "a..com",
            "a b.com",
        ] {
            assert!(Domain::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_handle_loses_its_at_sign() {
        assert_eq!(XHandle::parse("@some_one").unwrap().to_string(), "some_one");
        assert!(XHandle::parse("x.com/some").is_err());
        assert!(XHandle::parse("@").is_err());
    }

    #[test]
    fn an_email_needs_a_name_and_a_host() {
        assert!(Email::parse("me@example.com").is_ok());
        for bad in ["me", "@example.com", "me@", "me @example.com", "a@b@c.com"] {
            assert!(Email::parse(bad).is_err(), "{bad}");
        }
    }
}
