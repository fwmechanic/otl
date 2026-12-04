//! The outline's file: reading it, and saving it so that nothing is lost.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What a file looked like when otled last read or wrote it.
#[derive(Debug, PartialEq)]
struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = fs::metadata(path).ok()?;
    Some(Stamp {
        len: meta.len(),
        modified: meta.modified().ok(),
    })
}

pub struct OutlineFile {
    path: PathBuf,
    /// `None`: there was no such file.
    seen: Option<Stamp>,
    /// The file as it was before this session has been kept as NAME.BAK.
    backed_up: bool,
}

impl OutlineFile {
    /// The file's bytes, or `None` if there is no such file yet (a new outline).
    pub fn open(path: &str) -> io::Result<(OutlineFile, Option<Vec<u8>>)> {
        // A link is followed, so that a save replaces the file and not the link.
        let path = fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
        let bytes = match fs::read(&path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        let file = OutlineFile {
            seen: stamp(&path),
            path,
            backed_up: false,
        };
        Ok((file, bytes))
    }

    /// Someone else wrote, made or removed the file since otled read or saved it.
    pub fn changed_on_disk(&self) -> bool {
        stamp(&self.path) != self.seen
    }

    /// NAME.BAK beside the file, in the case of the file's own extension.
    fn backup_path(&self) -> PathBuf {
        let lower = self
            .path
            .extension()
            .is_some_and(|e| e.to_string_lossy().chars().any(|c| c.is_lowercase()));
        self.path.with_extension(if lower { "bak" } else { "BAK" })
    }

    /// Save: before the session's first save the file as it was is copied to
    /// NAME.BAK; the new contents are written beside the file and then moved over
    /// it, so that the file is at every moment either the old one or the new one.
    pub fn save(&mut self, bytes: &[u8]) -> io::Result<()> {
        let old = fs::metadata(&self.path).ok();
        if !self.backed_up && old.is_some() {
            fs::copy(&self.path, self.backup_path())?;
        }
        self.backed_up = true;

        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(".tmp");
        let tmp = self.path.with_file_name(name);
        let written = (|| {
            let mut f = File::create(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            if let Some(old) = &old {
                fs::set_permissions(&tmp, old.permissions())?;
            }
            fs::rename(&tmp, &self.path)
        })();
        if written.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        written?;
        self.seen = stamp(&self.path);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("otled-file-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_first_save_keeps_the_old_file_as_bak_and_later_saves_leave_it() {
        let dir = scratch("bak");
        let path = dir.join("OUTLINE.OTL");
        fs::write(&path, b"one").unwrap();
        let (mut file, bytes) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        assert_eq!(bytes.as_deref(), Some(&b"one"[..]));
        file.save(b"two").unwrap();
        file.save(b"three").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"three");
        assert_eq!(fs::read(dir.join("OUTLINE.BAK")).unwrap(), b"one");
        let mut left: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        left.sort();
        assert_eq!(left, ["OUTLINE.BAK", "OUTLINE.OTL"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_new_file_has_nothing_to_back_up() {
        let dir = scratch("new");
        let path = dir.join("fresh.otl");
        let (mut file, bytes) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        assert!(bytes.is_none());
        assert!(!file.changed_on_disk());
        file.save(b"made").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"made");
        assert!(!dir.join("fresh.bak").exists());
        assert!(!file.changed_on_disk());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_write_by_someone_else_is_noticed() {
        let dir = scratch("other");
        let path = dir.join("OUTLINE.OTL");
        fs::write(&path, b"one").unwrap();
        let (file, _) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        assert!(!file.changed_on_disk());
        fs::write(&path, b"longer than one").unwrap();
        assert!(file.changed_on_disk());
        fs::remove_file(&path).unwrap();
        assert!(file.changed_on_disk());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_save_goes_through_a_link_to_the_file() {
        let dir = scratch("link");
        let path = dir.join("real.OTL");
        fs::write(&path, b"one").unwrap();
        let link = dir.join("link.OTL");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        let (mut file, _) = OutlineFile::open(link.to_str().unwrap()).unwrap();
        file.save(b"two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert!(fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        fs::remove_dir_all(dir).unwrap();
    }
}
