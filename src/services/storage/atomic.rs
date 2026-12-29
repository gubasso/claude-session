//! The lock-free half of the atomic-write sequence, steps 4 through 8.
//!
//! This module is for a write whose bytes are a pure function of the files it
//! read: composed settings, composition provenance, the last-used marker. It is
//! not for a lock scope, of which exactly one exists —
//! `accounts/<account>/.credentials.lock` — and which belongs with the account
//! subsystem that writes the pair it guards.
//!
//! Steps 1 through 3 and step 9 of `docs/reference/xdg-storage.md#the-sequence`
//! are that scope's and nothing else's. There is no scope to acquire here, so
//! there is nothing to release.

use std::{
    ffi::{OsStr, OsString},
    fs,
    io::Write as _,
    os::unix::{ffi::OsStrExt, fs::OpenOptionsExt as _},
    path::Path,
    time::{Duration, SystemTime},
};

use crate::{
    adapters::filesystem::SystemFileSystem,
    error::{AppError, Diagnostic, ErrorKind},
};

/// How long a temporary is left alone before the sweep takes it for abandoned.
///
/// A write lasts milliseconds, so an hour leaves room for a slow disk and a
/// stopped process, and costs only a stale file that nothing reads.
const ABANDONED_AFTER: Duration = Duration::from_hours(1);

/// Writes `bytes` to `path` by the lock-free atomic sequence, at `mode`.
pub(crate) fn write(path: &Path, bytes: &[u8], mode: u32) -> Result<(), AppError> {
    write_after(path, bytes, mode, || {})
}

/// The whole of [`write`], with a step between the create and the first byte.
///
/// Only a test passes a step that does something. It holds two writers at the
/// point where both temporaries exist, which no timing can force.
fn write_after(
    path: &Path,
    bytes: &[u8],
    mode: u32,
    created: impl FnOnce(),
) -> Result<(), AppError> {
    let (parent, name) = parts(path)?;
    let temporary = parent.join(temporary_name(
        name,
        random().map_err(|error| io_error(parent, &error))?,
    ));
    let handle = open_exclusive(&temporary, mode)?;
    created();
    let result = commit(&handle, &temporary, path, parent, bytes, mode);
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn commit(
    handle: &fs::File,
    temporary: &Path,
    path: &Path,
    parent: &Path,
    bytes: &[u8],
    mode: u32,
) -> Result<(), AppError> {
    let mut writer = handle;
    writer
        .write_all(bytes)
        .map_err(|error| io_error(temporary, &error))?;
    // The two syncs promise different things. Without this one the bytes are
    // not on the disk; without the directory sync below, a crash can resurrect
    // the old file or leave a zero-length one at the final name.
    handle
        .sync_all()
        .map_err(|error| io_error(temporary, &error))?;
    // Through the descriptor, so the final name is never briefly world-readable
    // and no path-based chmod can follow a link.
    SystemFileSystem::set_mode_at(handle, mode).map_err(|error| io_error(temporary, &error))?;
    fs::rename(temporary, path).map_err(|error| io_error(path, &error))?;
    let directory = fs::File::open(parent).map_err(|error| io_error(parent, &error))?;
    directory
        .sync_all()
        .map_err(|error| io_error(parent, &error))
}

/// Creates the temporary with `O_CREAT | O_EXCL`.
///
/// The name is random, so one that exists is a real error. Nobody can call it
/// an orphan: it may be the live temporary of a writer this process cannot see.
fn open_exclusive(temporary: &Path, mode: u32) -> Result<fs::File, AppError> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(temporary)
        .map_err(|error| io_error(temporary, &error))
}

/// Reports whether a path is an abandoned temporary this user owns.
///
/// Read without following, so "is it a link" is answerable at all. An age that
/// cannot be read, or a time in the future, means the file is kept.
fn is_abandoned(path: &Path, now: SystemTime) -> bool {
    matches!(
        SystemFileSystem::look(path),
        Ok(Some(facts))
            if !facts.symlink
                && facts.regular
                && facts.uid == rustix::process::getuid().as_raw()
                && facts
                    .modified
                    .and_then(|modified| now.duration_since(modified).ok())
                    .is_some_and(|age| age > ABANDONED_AFTER)
    )
}

fn parts(path: &Path) -> Result<(&Path, &OsStr), AppError> {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => Ok((parent, name)),
        _ => Err(AppError::new(
            ErrorKind::Internal,
            Diagnostic::new(
                "an atomic write has no destination",
                path.display().to_string(),
                "the path has no parent directory or no file name",
                "report this: an atomic write target is always a named file",
            ),
        )),
    }
}

/// Draws the random part of one temporary name from the kernel.
fn random() -> std::io::Result<u64> {
    let mut bytes = [0_u8; 8];
    // The kernel never shortens a request this small, so a short read is a
    // fault rather than a case to loop over.
    let filled = rustix::io::retry_on_intr(|| {
        rustix::rand::getrandom(&mut bytes, rustix::rand::GetRandomFlags::empty())
    })?;
    if filled != bytes.len() {
        return Err(std::io::ErrorKind::UnexpectedEof.into());
    }
    Ok(u64::from_ne_bytes(bytes))
}

/// Renders the atomic temporary name for a final name and a random value.
///
/// The name carries no process id, because writers in separate process
/// namespaces can share both an id and this directory. The leading `r` keeps
/// the field from being all digits: a release that still names temporaries by
/// process id sweeps every all-digit name whose process it cannot see.
fn temporary_name(final_name: &OsStr, random: u64) -> OsString {
    let mut name = OsString::from(".");
    name.push(final_name);
    name.push(format!(".r{random:016x}.tmp"));
    name
}

/// Reports whether a name is an atomic temporary's, in either form.
///
/// The forms are `.<name>.r<16 hex digits>.tmp` and the earlier
/// `.<name>.<digits>.tmp`, which an older release can still leave behind. In
/// particular `.credentials.lock` is neither: a lock file must never be swept,
/// and a grammar that cannot match one is a surer guarantee than a name to skip.
fn is_temporary_name(name: &OsStr) -> bool {
    let Some(rest) = name
        .as_bytes()
        .strip_prefix(b".")
        .and_then(|rest| rest.strip_suffix(b".tmp"))
    else {
        return false;
    };
    let Some(dot) = rest.iter().rposition(|byte| *byte == b'.') else {
        return false;
    };
    let (stem, field) = (&rest[..dot], &rest[dot + 1..]);
    if stem.is_empty() {
        return false;
    }
    field.strip_prefix(b"r").map_or_else(
        || !field.is_empty() && field.iter().all(u8::is_ascii_digit),
        |hex| {
            hex.len() == 16
                && hex
                    .iter()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        },
    )
}

/// Removes abandoned atomic temporaries from one already-walked directory.
///
/// Returns nothing and fails nothing: this is a courtesy over a directory the
/// invocation already walked for its security checks, and a failed unlink is no
/// reason to fail a run. Age decides, never a process id: a writer in another
/// process namespace shares this directory and is invisible from here, so "no
/// such process" would condemn its live temporary.
pub(crate) fn sweep(directory: &Path) {
    let Ok(entries) = SystemFileSystem::dir_entries(directory) else {
        return;
    };
    let now = SystemTime::now();
    for name in entries {
        if !is_temporary_name(&name) {
            continue;
        }
        let path = directory.join(&name);
        // The name grammar alone does not make a path the wrapper's to unlink.
        // A link or a foreign artifact wearing a temporary's name is left where
        // it is: the sweep is a courtesy and skipping costs a stale file, while
        // removing costs someone else's.
        if !is_abandoned(&path, now) {
            continue;
        }
        if fs::remove_file(&path).is_ok() {
            tracing::debug!(
                op = "storage_sweep",
                path = %path.display(),
                status = "ok",
                "removed an abandoned atomic temporary"
            );
        }
    }
}

fn io_error(path: &Path, error: &std::io::Error) -> AppError {
    AppError::new(
        ErrorKind::Io,
        Diagnostic::new(
            "wrapper-managed storage could not be written",
            path.display().to_string(),
            error.to_string(),
            "check the path and the filesystem",
        ),
    )
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    fn os(value: &str) -> OsString {
        OsString::from(value)
    }

    /// Threads of one process share its process id, which is what two processes
    /// in separate process namespaces can do too. Neither writer sends a byte
    /// before both temporaries exist, so the overlap is forced, not likely.
    #[test]
    fn two_writers_with_one_process_id_both_succeed() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("profile-work-abc.json");
        let bodies = [vec![b'a'; 64 * 1024], vec![b'b'; 64 * 1024]];
        let both_created = std::sync::Barrier::new(bodies.len());

        let results: Vec<Result<(), AppError>> = std::thread::scope(|scope| {
            let writers: Vec<_> = bodies
                .iter()
                .map(|body| {
                    scope.spawn(|| {
                        write_after(&path, body, 0o600, || {
                            both_created.wait();
                        })
                    })
                })
                .collect();
            writers
                .into_iter()
                .map(|writer| writer.join().expect("writer thread"))
                .collect()
        });

        for result in &results {
            assert!(result.is_ok(), "a concurrent writer failed: {results:?}");
        }
        let written = fs::read(&path).expect("final file");
        assert!(bodies.contains(&written), "the final file is not whole");
        let names = SystemFileSystem::dir_entries(directory.path()).expect("entries");
        assert_eq!(names, [os("profile-work-abc.json")], "a temporary is left");
    }

    #[test]
    fn a_temporary_name_is_random_and_recognized() {
        let name = temporary_name(OsStr::new("profile-work-abc.json"), 0x2a);
        assert_eq!(name, os(".profile-work-abc.json.r000000000000002a.tmp"));
        assert!(is_temporary_name(&name));
    }

    /// A final name carrying dots is the ordinary case here — the sidecar is
    /// `.compose.json` — so the last dotted field decides, not the second.
    #[test]
    fn a_temporary_of_a_dotted_final_name_is_recognized_in_both_forms() {
        for value in [
            ".profile-work-abc.compose.json.r0123456789abcdef.tmp",
            ".profile-work-abc.compose.json.7.tmp",
        ] {
            assert!(is_temporary_name(&os(value)), "{value} did not match");
        }
    }

    /// The grammar cannot match a lock file. Unlinking one lets a holder
    /// destroy the file another is about to lock.
    #[test]
    fn a_lock_file_is_never_a_temporary() {
        assert!(!is_temporary_name(&os(".credentials.lock")));
        assert!(!is_temporary_name(&os(".accounts.lock")));
    }

    #[test]
    fn an_ordinary_or_malformed_name_is_not_a_temporary() {
        for value in [
            "profile-work-abc.json",
            ".x.notanumber.tmp",
            ".x.r.tmp",
            ".x.r0123456789abcde.tmp",
            ".x.r0123456789abcdef0.tmp",
            ".x.r0123456789ABCDEF.tmp",
            ".x.0123456789abcdef.tmp",
            ".x..tmp",
            "..7.tmp",
            "..tmp",
            ".tmp",
            ".x.12.tmp.bak",
        ] {
            assert!(!is_temporary_name(&os(value)), "{value} matched");
        }
    }
}
