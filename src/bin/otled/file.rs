//! The outline's file: reading it, and saving it so that nothing is lost.

use otl::versions::{self, stamp as local_stamp, KEPT_DIR};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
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

/// An error in keeping the old version, saying that this is what failed.
fn not_kept(dir: &Path, e: io::Error) -> io::Error {
    io::Error::new(e.kind(), format!("no backup in {}: {e}", dir.display()))
}

/// A new file for writing, which nobody may read who may not read the file it
/// stands for (`None`: there is none, and the file is as any new file).
fn create(path: &Path, like: Option<&fs::Metadata>, new: bool) -> io::Result<File> {
    let mut how = OpenOptions::new();
    how.write(true).truncate(!new).create(!new).create_new(new);
    if let Some(like) = like {
        how.mode(like.permissions().mode());
    }
    let file = how.open(path)?;
    if let Some(like) = like {
        file.set_permissions(like.permissions())?;
    }
    Ok(file)
}

pub struct OutlineFile {
    path: PathBuf,
    /// `None`: there was no such file.
    seen: Option<Stamp>,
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
        };
        Ok((file, bytes))
    }

    /// Someone else wrote, made or removed the file since otled read or saved it.
    pub fn changed_on_disk(&self) -> bool {
        stamp(&self.path) != self.seen
    }

    /// The file is itself a version that a save kept: it is in a folder of
    /// kept versions. Such a file is looked at and not saved over.
    pub fn is_kept(&self) -> bool {
        let folder = self.path.parent().and_then(Path::file_name);
        folder.is_some_and(|folder| folder == KEPT_DIR)
    }

    /// The versions of the file, oldest first, each with its name and its
    /// bytes: those that the saves kept, and then the file as it is on disk,
    /// named by when it was written. One that cannot be read is left out.
    pub fn versions(&self) -> io::Result<Vec<(String, Vec<u8>)>> {
        let mut all = Vec::new();
        for version in versions::kept(&self.path)? {
            if let Ok(bytes) = fs::read(&version.path) {
                all.push((version.name, bytes));
            }
        }
        let written = fs::metadata(&self.path).and_then(|meta| meta.modified());
        if let (Ok(written), Ok(bytes)) = (written, fs::read(&self.path)) {
            all.push((local_stamp(written), bytes));
        }
        Ok(all)
    }

    /// Keep the file as it was on disk (`old`: its bytes and what it was),
    /// which a save is about to replace: `.kbackup/NAME.YYYYMMDD_HHMMSS` beside
    /// it, the time being when that version was written, which the kept file
    /// has for its own time too. Nothing in the folder is ever written over: a
    /// name that is taken by other contents (two saves within a second) gets
    /// `-2`, `-3`.
    fn keep(&self, old: &[u8], was: &fs::Metadata) -> io::Result<()> {
        let dir = self.path.with_file_name(KEPT_DIR);
        match fs::create_dir(&dir) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
            _ => {}
        }
        let modified = was.modified()?;
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".{}", local_stamp(modified)));
        for n in 1.. {
            let mut name = name.clone();
            if n > 1 {
                name.push(format!("-{n}"));
            }
            let kept = dir.join(name);
            match create(&kept, Some(was), true) {
                Ok(mut file) => {
                    let written = (|| {
                        file.write_all(old)?;
                        file.set_modified(modified)?;
                        file.sync_all()
                    })();
                    if written.is_err() {
                        let _ = fs::remove_file(&kept);
                    }
                    return written;
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    if fs::read(&kept).is_ok_and(|there| there == old) {
                        break; // this version is kept already
                    }
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// The file that a name given for a new file stands for: in the home
    /// folder (`home`) if the name starts with `~/`, where the name says if
    /// it starts at the root, and else beside the outline's file. A name
    /// without an extension gets `.OTL`.
    pub fn beside(&self, name: &str, home: &str) -> PathBuf {
        let name = name.trim();
        let path = match name.strip_prefix("~/") {
            Some(rest) => Path::new(home).join(rest),
            None => self.folder().join(name),
        };
        match path.extension().is_none() && !name.ends_with('/') {
            true => {
                let mut with = path.into_os_string();
                with.push(".OTL");
                PathBuf::from(with)
            }
            false => path,
        }
    }

    /// The folder that the outline's file is in.
    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new(""))
    }

    /// Write a new file. One that is there already is not written over: that
    /// is the error `AlreadyExists`, and the file stays as it is. Nobody may
    /// read the new file who may not read the outline's.
    pub fn write_new(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let like = fs::metadata(&self.path).ok();
        let mut file = create(path, like.as_ref(), true)?;
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        if written.is_err() {
            let _ = fs::remove_file(path);
        }
        written
    }

    /// Save. A save of what the file already holds does nothing: there is then
    /// no new version, and none to keep. Otherwise the new contents are written
    /// beside the file; the file as it was, if there was one, is kept as an old
    /// version (`keep`); then the new file is moved over it, so that the file is
    /// at every moment either the old one or the new one.
    pub fn save(&mut self, bytes: &[u8]) -> io::Result<()> {
        let was = fs::metadata(&self.path).ok();
        let old = match &was {
            Some(_) => Some(fs::read(&self.path)?),
            None => None,
        };
        if old.as_deref() == Some(bytes) {
            self.seen = stamp(&self.path);
            return Ok(());
        }

        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(".tmp");
        let tmp = self.path.with_file_name(name);
        let written = (|| {
            let mut f = create(&tmp, was.as_ref(), false)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            if let (Some(old), Some(was)) = (&old, &was) {
                self.keep(old, was)
                    .map_err(|e| not_kept(&self.path.with_file_name(KEPT_DIR), e))?;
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
    use std::time::{Duration, UNIX_EPOCH};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("otled-file-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    }

    /// A time some whole seconds after the start of 2026 (UTC).
    fn at(secs: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(1_767_225_600 + secs)
    }

    fn written_at(path: &Path, time: SystemTime) {
        let file = OpenOptions::new().write(true).open(path).unwrap();
        file.set_modified(time).unwrap();
    }

    #[test]
    fn every_save_keeps_the_version_it_replaces() {
        let dir = scratch("kept");
        let path = dir.join("OUTLINE.OTL");
        fs::write(&path, b"one").unwrap();
        written_at(&path, at(0));
        let (mut file, bytes) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        assert_eq!(bytes.as_deref(), Some(&b"one"[..]));
        file.save(b"two").unwrap();
        assert!(!file.changed_on_disk());
        written_at(&path, at(3600));
        file.save(b"three").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"three");
        // Beside the file there is the folder and nothing else.
        assert_eq!(names(&dir), [".kbackup", "OUTLINE.OTL"]);
        let (one, two) = (
            format!("OUTLINE.OTL.{}", local_stamp(at(0))),
            format!("OUTLINE.OTL.{}", local_stamp(at(3600))),
        );
        let kept = dir.join(".kbackup");
        assert_eq!(names(&kept), [one.clone(), two.clone()]);
        assert_eq!(fs::read(kept.join(&one)).unwrap(), b"one");
        assert_eq!(fs::read(kept.join(&two)).unwrap(), b"two");
        // An old version has the time it was written, as its name says.
        let written = fs::metadata(kept.join(&one)).unwrap().modified().unwrap();
        assert_eq!(written, at(0));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_save_of_what_the_file_holds_writes_and_keeps_nothing() {
        let dir = scratch("same");
        let path = dir.join("OUTLINE.OTL");
        fs::write(&path, b"one").unwrap();
        written_at(&path, at(0));
        let (mut file, _) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        file.save(b"one").unwrap();
        assert_eq!(names(&dir), ["OUTLINE.OTL"]);
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), at(0));
        assert!(!file.changed_on_disk());
        // Nor after a save that did write.
        file.save(b"two").unwrap();
        file.save(b"two").unwrap();
        assert_eq!(names(&dir.join(".kbackup")).len(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn versions_written_in_the_same_second_are_all_kept() {
        let dir = scratch("second");
        let path = dir.join("OUTLINE.OTL");
        let (mut file, _) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        for contents in [&b"one"[..], b"two", b"three", b"four"] {
            file.save(contents).unwrap();
            written_at(&path, at(0));
        }
        let stamp = local_stamp(at(0));
        let kept = dir.join(".kbackup");
        let all = [
            format!("OUTLINE.OTL.{stamp}"),
            format!("OUTLINE.OTL.{stamp}-2"),
            format!("OUTLINE.OTL.{stamp}-3"),
        ];
        assert_eq!(names(&kept), all);
        assert_eq!(fs::read(kept.join(&all[0])).unwrap(), b"one");
        assert_eq!(fs::read(kept.join(&all[1])).unwrap(), b"two");
        assert_eq!(fs::read(kept.join(&all[2])).unwrap(), b"three");
        // A version that is there already, under its name, is not kept twice:
        // an old version put back in the file's place with its time, and saved over.
        fs::copy(kept.join(&all[1]), &path).unwrap();
        written_at(&path, at(0));
        file.save(b"five").unwrap();
        assert_eq!(names(&kept), all);
        assert_eq!(fs::read(&path).unwrap(), b"five");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_new_file_has_nothing_to_keep() {
        let dir = scratch("new");
        let path = dir.join("fresh.otl");
        let (mut file, bytes) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        assert!(bytes.is_none());
        assert!(!file.changed_on_disk());
        file.save(b"made").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"made");
        assert_eq!(names(&dir), ["fresh.otl"]);
        assert!(!file.changed_on_disk());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_version_that_cannot_be_kept_is_not_replaced() {
        let dir = scratch("unkept");
        let path = dir.join("OUTLINE.OTL");
        fs::write(&path, b"one").unwrap();
        fs::write(dir.join(".kbackup"), b"a file where the folder is to be").unwrap();
        let (mut file, _) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        let why = file.save(b"two").unwrap_err().to_string();
        assert!(why.starts_with("no backup in "), "{why}");
        assert!(why.contains(".kbackup: "), "{why}");
        assert_eq!(fs::read(&path).unwrap(), b"one");
        assert_eq!(names(&dir), [".kbackup", "OUTLINE.OTL"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nobody_reads_a_kept_version_who_may_not_read_the_file() {
        let dir = scratch("private");
        let path = dir.join("OUTLINE.OTL");
        fs::write(&path, b"one").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let (mut file, _) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        file.save(b"two").unwrap();
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        let kept = dir.join(".kbackup");
        assert_eq!(mode(&kept.join(&names(&kept)[0])), 0o600);
        fs::remove_dir_all(dir).unwrap();
    }

    /// A new file goes beside the outline's unless its name says where, with
    /// `.OTL` if the name has no extension.
    #[test]
    fn a_new_file_is_beside_the_outline() {
        let dir = scratch("beside");
        let path = dir.join("T.OTL");
        fs::write(&path, b"outline").unwrap();
        let (file, _) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        let dir = fs::canonicalize(&dir).unwrap();
        let beside = |name: &str| file.beside(name, "/home/me");
        assert_eq!(beside("part"), dir.join("part.OTL"));
        assert_eq!(beside(" part.otl "), dir.join("part.otl"));
        assert_eq!(beside("notes.txt"), dir.join("notes.txt"));
        assert_eq!(beside("sub/part"), dir.join("sub/part.OTL"));
        assert_eq!(beside("/else/part"), Path::new("/else/part.OTL"));
        assert_eq!(beside("~/part"), Path::new("/home/me/part.OTL"));
        assert_eq!(beside("~/a.b/part"), Path::new("/home/me/a.b/part.OTL"));
        // A folder is no file to write.
        assert_eq!(beside("sub/"), dir.join("sub/"));
        let _ = fs::remove_dir_all(dir);
    }

    /// A new file is written only where no file is: one that is there stays
    /// as it is. Nobody may read the new one who may not read the outline's.
    #[test]
    fn a_new_file_is_never_written_over_another() {
        let dir = scratch("write-new");
        let path = dir.join("T.OTL");
        fs::write(&path, b"outline").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let (file, _) = OutlineFile::open(path.to_str().unwrap()).unwrap();
        let new = file.beside("part", "");
        file.write_new(&new, b"a part").unwrap();
        assert_eq!(fs::read(&new).unwrap(), b"a part");
        assert_eq!(
            fs::metadata(&new).unwrap().permissions().mode() & 0o777,
            0o600
        );
        // Not over it, not over the outline's file, and not into a folder
        // that is not there.
        let again = file.write_new(&new, b"another").unwrap_err();
        assert_eq!(again.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&new).unwrap(), b"a part");
        let own = file
            .write_new(&file.beside("T", ""), b"another")
            .unwrap_err();
        assert_eq!(own.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"outline");
        let nowhere = file
            .write_new(&file.beside("sub/part", ""), b"x")
            .unwrap_err();
        assert_eq!(nowhere.kind(), io::ErrorKind::NotFound);
        assert_eq!(names(&dir), ["T.OTL", "part.OTL"]);
        let _ = fs::remove_dir_all(dir);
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
        // The old version is kept under the file's name, not the link's.
        let kept = names(&dir.join(".kbackup"));
        assert_eq!(kept.len(), 1);
        assert!(kept[0].starts_with("real.OTL."), "{kept:?}");
        fs::remove_dir_all(dir).unwrap();
    }
}
