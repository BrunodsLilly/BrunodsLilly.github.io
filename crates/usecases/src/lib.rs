//! What the app does, through the driven ports only.

use std::sync::Arc;

use domain::Site;
use ports::{
    driven::{ContentSource, FEED, Renderer, SiteFile, SiteWriter},
    driving::{AppError, AppResult, BuildSite, Built, CheckSite, Checked},
};

pub struct Builder {
    pub source: Arc<dyn ContentSource>,
    pub renderer: Arc<dyn Renderer>,
    pub writer: Arc<dyn SiteWriter>,
}

impl BuildSite for Builder {
    fn build(&self) -> AppResult<Built> {
        let site = load(&*self.source)?;
        let mut files: Vec<_> = site
            .pages()
            .iter()
            .map(|page| SiteFile {
                path: page.file(),
                text: self.renderer.page(&site, page),
            })
            .collect();
        files.push(SiteFile {
            path: FEED.to_owned(),
            text: self.renderer.feed(&site),
        });
        // How GitHub Pages learns the site's own domain.
        if let Some(domain) = &site.config().domain {
            files.push(SiteFile {
                path: "CNAME".to_owned(),
                text: format!("{domain}\n"),
            });
        }
        self.writer.replace(&files)?;
        Ok(Built {
            files: files.into_iter().map(|file| file.path).collect(),
        })
    }
}

pub struct Checker {
    pub source: Arc<dyn ContentSource>,
}

impl CheckSite for Checker {
    fn check(&self) -> AppResult<Checked> {
        let site = load(&*self.source)?;
        Ok(Checked {
            projects: site.projects().len(),
            posts: site.posts().len(),
        })
    }
}

fn load(source: &dyn ContentSource) -> AppResult<Site> {
    Site::new(source.load()?).map_err(AppError::Invalid)
}

#[cfg(test)]
mod tests {
    use domain::Domain;
    use fakes::{FixedContent, MemoryWriter, PlainRenderer, content};

    use super::*;

    fn builder(content: domain::Content) -> (Builder, Arc<MemoryWriter>) {
        let writer = Arc::new(MemoryWriter::default());
        let builder = Builder {
            source: Arc::new(FixedContent(content)),
            renderer: Arc::new(PlainRenderer),
            writer: writer.clone(),
        };
        (builder, writer)
    }

    #[test]
    fn it_writes_every_page_and_the_feed() {
        let (builder, writer) = builder(content());
        let built = builder.build().unwrap();
        let expected = [
            "index.html",
            "projects/index.html",
            "writing/index.html",
            "about/index.html",
            "writing/first-post/index.html",
            "feed.xml",
        ];
        assert_eq!(built.files, expected);
        assert_eq!(writer.paths(), expected);
    }

    #[test]
    fn a_domain_adds_its_cname() {
        let mut content = content();
        content.config.domain = Some(Domain::parse("example.com").unwrap());
        let (builder, writer) = builder(content);
        builder.build().unwrap();
        assert_eq!(writer.text("CNAME").as_deref(), Some("example.com\n"));
    }

    #[test]
    fn a_draft_stops_the_check_and_the_build() {
        let mut content = content();
        content.posts[0].draft = true;
        let checker = Checker {
            source: Arc::new(FixedContent(content.clone())),
        };
        assert!(matches!(checker.check(), Err(AppError::Invalid(p)) if p.len() == 1));
        let (builder, writer) = builder(content);
        assert!(matches!(builder.build(), Err(AppError::Invalid(_))));
        assert!(writer.paths().is_empty());
    }

    #[test]
    fn the_check_counts_what_is_there() {
        let checker = Checker {
            source: Arc::new(FixedContent(content())),
        };
        let expected = Checked {
            projects: 1,
            posts: 1,
        };
        assert_eq!(checker.check().unwrap(), expected);
    }
}
