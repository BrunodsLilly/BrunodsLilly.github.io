use crate::Slug;

/// One page of the site, and where it lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Home,
    Projects,
    Writing,
    Post(Slug),
    About,
}

impl Page {
    /// The address under the site's own, such as `/writing/`.
    pub fn path(&self) -> String {
        match self {
            Self::Home => "/".to_owned(),
            Self::Projects => "/projects/".to_owned(),
            Self::Writing => "/writing/".to_owned(),
            Self::Post(slug) => format!("/writing/{slug}/"),
            Self::About => "/about/".to_owned(),
        }
    }

    /// The file that answers for [`Page::path`].
    pub fn file(&self) -> String {
        format!("{}index.html", &self.path()[1..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_address_has_its_file() {
        assert_eq!(Page::Home.file(), "index.html");
        assert_eq!(Page::About.file(), "about/index.html");
        let post = Page::Post(Slug::parse("first-post").unwrap());
        assert_eq!(post.path(), "/writing/first-post/");
        assert_eq!(post.file(), "writing/first-post/index.html");
    }
}
