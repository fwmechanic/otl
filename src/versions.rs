//! The versions of an outline that saves have replaced: where they are kept,
//! what they are named, and the list of them. `otled` keeps one at each save
//! (`src/bin/otled/file.rs`); `otl --history` and the editor read them.

use std::fs;
use std::io;
use std::mem::MaybeUninit;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The folder beside the file that takes each version a save replaces. The name
/// and what goes into it are k_edit's, so that the two programs keep their old
/// versions alike.
pub const KEPT_DIR: &str = ".kbackup";

/// A time by this machine's clock, in its parts.
pub fn local(time: SystemTime) -> libc::tm {
    let secs = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_secs() as libc::time_t,
        Err(before) => -(before.duration().as_secs() as libc::time_t),
    };
    let mut tm = MaybeUninit::<libc::tm>::zeroed();
    // SAFETY: `localtime_r` reads the seconds and writes the `tm` it is given,
    // both of which live here; a `tm` of zeros is a valid one if it fails.
    unsafe {
        libc::localtime_r(&secs, tm.as_mut_ptr());
        tm.assume_init()
    }
}

/// A time by this machine's clock as `YYYYMMDD_HHMMSS`, the end of a kept
/// version's name.
pub fn stamp(time: SystemTime) -> String {
    let tm = local(time);
    format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

/// One version of an outline's file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    /// What it is called in a list: for a kept version the end of its name,
    /// which is when it was written (`20261205_130411`, or `20261205_130411-2`
    /// for the second of two written within a second).
    pub name: String,
    pub path: PathBuf,
}

/// The kept versions of `file`, oldest first: what `.kbackup` beside it holds
/// under the file's name. None if there is no such folder.
pub fn kept(file: &Path) -> io::Result<Vec<Version>> {
    let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
        return Ok(Vec::new());
    };
    let entries = match fs::read_dir(file.with_file_name(KEPT_DIR)) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut versions = Vec::new();
    for entry in entries {
        let entry = entry?;
        let full = entry.file_name();
        let when = full
            .to_str()
            .and_then(|full| full.strip_prefix(name))
            .and_then(|rest| rest.strip_prefix('.'));
        if let Some((when, key)) = when.and_then(|when| Some((when, written(when)?))) {
            let name = when.to_string();
            let path = entry.path();
            versions.push((key, Version { name, path }));
        }
    }
    versions.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(versions.into_iter().map(|(_, version)| version).collect())
}

/// The end of a kept version's name as what to sort by: `YYYYMMDD_HHMMSS`, and
/// the number behind it if there is one (`-2`).
fn written(when: &str) -> Option<(String, u32)> {
    let (stamp, n) = match when.split_once('-') {
        Some((stamp, n)) => (stamp, n.parse().ok()?),
        None => (when, 1),
    };
    let shaped = stamp.len() == 15
        && stamp.bytes().enumerate().all(|(at, b)| {
            if at == 8 {
                b == b'_'
            } else {
                b.is_ascii_digit()
            }
        });
    shaped.then(|| (stamp.to_string(), n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use std::time::Duration;

    #[test]
    fn a_stamp_is_the_local_time() {
        // `date` knows this machine's clock by another road.
        for secs in [0u64, 86_400 * 200 + 12_345, 86_400 * 364 + 86_399] {
            let unix = 1_767_225_600 + secs;
            let date = Command::new("date")
                .args([format!("--date=@{unix}"), "+%Y%m%d_%H%M%S".to_string()])
                .output()
                .unwrap();
            let date = String::from_utf8(date.stdout).unwrap();
            let time = UNIX_EPOCH + Duration::from_secs(unix);
            assert_eq!(stamp(time), date.trim());
            assert_eq!(stamp(time).len(), 15);
        }
    }

    #[test]
    fn the_kept_versions_of_a_file_oldest_first() {
        let dir = std::env::temp_dir().join(format!("otl-versions-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let file = dir.join("OUTLINE.OTL");
        // No folder: none.
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(kept(&file).unwrap(), []);
        let kept_dir = dir.join(KEPT_DIR);
        fs::create_dir(&kept_dir).unwrap();
        for name in [
            "OUTLINE.OTL.20261205_130411",
            "OUTLINE.OTL.20261205_130411-2",
            "OUTLINE.OTL.20261205_130411-10",
            "OUTLINE.OTL.20251231_235959",
            "OUTLINE.OTL.20261205_090000",
            // Not this file's, and not a version's name.
            "OTHER.OTL.20261205_130411",
            "OUTLINE.OTL.20261205",
            "OUTLINE.OTL.2026120x_130411",
            "OUTLINE.OTL.20261205_130411-x",
            "OUTLINE.OTL",
        ] {
            fs::write(kept_dir.join(name), b"x").unwrap();
        }
        let versions = kept(&file).unwrap();
        let names: Vec<&str> = versions.iter().map(|v| v.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "20251231_235959",
                "20261205_090000",
                "20261205_130411",
                "20261205_130411-2",
                "20261205_130411-10",
            ]
        );
        assert_eq!(
            versions[0].path,
            kept_dir.join("OUTLINE.OTL.20251231_235959")
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
