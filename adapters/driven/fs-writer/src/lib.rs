//! Writes the site to a folder.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use ports::driven::{SiteFile, SiteWriter, WriteError};

pub struct FsWriter {
    folder: PathBuf,
}

impl FsWriter {
    /// The folder belongs to the site: everything else in it is deleted.
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }
}

impl SiteWriter for FsWriter {
    /// Writes beside the old site first, so that a failure leaves it whole.
    fn replace(&self, files: &[SiteFile]) -> Result<(), WriteError> {
        let fresh = self.folder.with_extension("new");
        clear(&fresh)?;
        for file in files {
            let path = fresh.join(&file.path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| failed(parent, &e))?;
            }
            fs::write(&path, &file.text).map_err(|e| failed(&path, &e))?;
        }
        clear(&self.folder)?;
        fs::rename(&fresh, &self.folder).map_err(|e| failed(&self.folder, &e))
    }
}

fn clear(folder: &Path) -> Result<(), WriteError> {
    match fs::remove_dir_all(folder) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(failed(folder, &e)),
        _ => Ok(()),
    }
}

fn failed(path: &Path, error: &io::Error) -> WriteError {
    WriteError(format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, text: &str) -> SiteFile {
        SiteFile {
            path: path.to_owned(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_new_site_takes_the_place_of_the_old_one() {
        let root = tempfile::tempdir().unwrap();
        let dist = root.path().join("dist");
        let writer = FsWriter::new(&dist);
        writer
            .replace(&[file("CNAME", "old"), file("index.html", "old")])
            .unwrap();
        writer
            .replace(&[file("index.html", "new"), file("a/b/index.html", "deep")])
            .unwrap();
        let read = |path: &str| fs::read_to_string(dist.join(path)).unwrap();
        assert_eq!(read("index.html"), "new");
        assert_eq!(read("a/b/index.html"), "deep");
        assert!(!dist.join("CNAME").exists());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
