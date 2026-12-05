//! The versions of an outline that saves have replaced: where they are kept
//! and what they are named. `otled` keeps one at each save
//! (`src/bin/otled/file.rs`).

use std::mem::MaybeUninit;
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
}
