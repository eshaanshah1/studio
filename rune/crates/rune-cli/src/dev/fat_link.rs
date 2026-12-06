//! Keeps `dx`'s fat link whole when hot-patch builds run from the mirror.
//!
//! On the first hot build `dx` links a "fat" binary: it packs the object files of every rlib under
//! the workspace it builds into `libdeps-<hash>.a` beside the binary and force-loads that archive,
//! so later patches can call any dependency function. It only packs rlibs whose paths start with
//! the workspace root, and `rune dev` builds from a mirror while Cargo writes to the real project's
//! `target/`. Every rlib was skipped, the archive came out empty, and because `dx` reuses an
//! existing archive whose rlibs haven't changed, the next launch force-loaded it and the linker
//! failed with "file is empty".

use std::fs;
use std::path::{Path, PathBuf};

/// An `ar` archive with no members is just its 8-byte magic.
const EMPTY_ARCHIVE_LEN: u64 = 8;

/// Points `<mirror workspace>/target` at `target_dir` and returns it for `CARGO_TARGET_DIR`, so
/// rlib paths sit under the workspace `dx` builds while the build cache stays where it was.
/// Returns `target_dir` unchanged when it is already inside the mirror or no link can be made.
pub fn target_in_mirror(mirror_workspace: &Path, target_dir: &Path) -> PathBuf {
    let target_dir = std::path::absolute(target_dir).unwrap_or_else(|_| target_dir.to_path_buf());
    if target_dir.starts_with(mirror_workspace) {
        return target_dir;
    }
    let link = mirror_workspace.join("target");
    if fs::read_link(&link).is_ok_and(|to| to == target_dir) {
        return link;
    }
    match fs::symlink_metadata(&link) {
        // A real folder there holds a build of its own; leave it.
        Ok(meta) if !meta.file_type().is_symlink() => return target_dir,
        Ok(_) => {
            if fs::remove_file(&link).is_err() {
                return target_dir;
            }
        }
        Err(_) => {}
    }
    if fs::create_dir_all(&target_dir).is_err() || make_link(&target_dir, &link).is_err() {
        return target_dir;
    }
    link
}

#[cfg(unix)]
fn make_link(to: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(to, link)
}

#[cfg(windows)]
fn make_link(to: &Path, link: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(to, link)
}

#[cfg(not(any(unix, windows)))]
fn make_link(_to: &Path, _link: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// Deletes empty `libdeps-*.a` fat archives under `target_dir` for `profile` (host and per-triple
/// folders), which `dx` would otherwise reuse and force-load. Returns how many went.
pub fn remove_empty_fat_archives(target_dir: &Path, profile: &str) -> usize {
    let mut dirs = vec![target_dir.join(profile)];
    if let Ok(entries) = fs::read_dir(target_dir) {
        dirs.extend(entries.flatten().map(|e| e.path().join(profile)));
    }
    let mut removed = 0;
    for dir in dirs {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for path in entries.flatten().map(|e| e.path()) {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            let empty = fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= EMPTY_ARCHIVE_LEN);
            if name.starts_with("libdeps-") && name.ends_with(".a") && empty && fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

#[cfg(test)]
#[path = "fat_link_tests.rs"]
mod tests;
