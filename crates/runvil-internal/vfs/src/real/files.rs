//! Real-file helpers: the failure-atomic write, ancestor creation,
//! the glob walk, the UTF-8 check of real names, and the metadata
//! mapping.

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::{map_io, platform};
use crate::error::VfsError;
use crate::glob::{GlobToken, compile_glob, matches_tokens};
use crate::path::VfsPath;
use crate::stat::Stat;

/// Uniquifies failure-atomic temp file names within the process.
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Maximum collisions tolerated while allocating a sibling temp file.
const TEMP_ATTEMPTS: usize = 256;

/// Writes `contents` to `dest`, the real path of `path`,
/// failure-atomically: an exclusively created sibling temp file plus rename,
/// so a pre-planted symlink or file is never followed or clobbered, existing
/// Unix permissions are preserved, and a failed write leaves the destination
/// unchanged with no temp file behind.
pub(super) fn atomic_write(dest: &Path, path: &VfsPath, contents: &[u8]) -> Result<(), VfsError> {
    let Some(parent) = dest.parent() else {
        // A destination without a parent names only the filesystem root:
        // the write addresses nothing below the root. No canonical
        // virtual path produces this, so it is a backend impossibility,
        // not a path rule a caller broke; reporting a path reason here
        // would blame the path for the backend's own shape.
        return Err(VfsError::Backend {
            message: format!("write destination of {path} has no parent directory"),
        });
    };
    if dest.file_name().is_none() {
        return Err(VfsError::Backend {
            message: format!("write destination of {path} has no file name"),
        });
    }
    let failed = |err: std::io::Error| map_io(path.as_str(), &err);
    let (temp, mut file) = create_temp_file(parent, path, &failed)?;
    let outcome = (|| {
        platform::copy_permissions(dest, &file).map_err(failed)?;
        file.write_all(contents).map_err(failed)?;
        file.sync_all().map_err(failed)?;
        drop(file);
        fs::rename(&temp, dest).map_err(failed)
    })();
    if outcome.is_err() {
        let _ = fs::remove_file(&temp);
    }
    outcome
}

fn create_temp_file(
    parent: &Path,
    path: &VfsPath,
    failed: &impl Fn(std::io::Error) -> VfsError,
) -> Result<(std::path::PathBuf, fs::File), VfsError> {
    let pid = std::process::id();
    for _ in 0..TEMP_ATTEMPTS {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp = parent.join(format!(".vfs-tmp-{pid}-{seq}"));
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(failed(err)),
        }
    }
    Err(VfsError::Backend {
        message: format!("could not allocate temporary file for {path}"),
    })
}

/// Creates the destination's missing ancestor directories top-down, matching
/// the memory backend's materialize-on-write semantics, returning the created
/// paths so the caller can roll them back if the follow-up operation fails.
///
/// An existing non-directory ancestor fails with [`VfsError::NotADirectory`]
/// naming that ancestor's virtual path.
pub(super) fn create_parent(real: &Path, path: &VfsPath) -> Result<Vec<PathBuf>, VfsError> {
    let mut pairs: Vec<(String, PathBuf)> = Vec::new();
    let mut v_cur = path.as_str();
    let mut r_cur = real;
    while let Some((v_parent, _)) = v_cur.rsplit_once('/') {
        let Some(r_parent) = r_cur.parent() else {
            break;
        };
        if v_parent.is_empty() {
            break;
        }
        pairs.push((v_parent.to_owned(), r_parent.to_path_buf()));
        v_cur = v_parent;
        r_cur = r_parent;
    }
    pairs.reverse();

    let mut created = Vec::new();
    for (v_anc, r_anc) in pairs {
        match fs::metadata(&r_anc) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => {
                rollback_dirs(&created);
                return Err(VfsError::NotADirectory { path: v_anc });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                match fs::create_dir(&r_anc) {
                    Ok(()) => created.push(r_anc),
                    Err(create_err) if create_err.kind() == std::io::ErrorKind::AlreadyExists => {
                        if !fs::metadata(&r_anc).is_ok_and(|meta| meta.is_dir()) {
                            rollback_dirs(&created);
                            return Err(VfsError::NotADirectory { path: v_anc });
                        }
                    }
                    Err(create_err) => {
                        rollback_dirs(&created);
                        return Err(map_io(&v_anc, &create_err));
                    }
                }
            }
            Err(err) => {
                rollback_dirs(&created);
                return Err(map_io(&v_anc, &err));
            }
        }
    }
    Ok(created)
}

/// Removes directories newly created by [`create_parent`] in reverse order
/// when the following operation fails. `remove_dir` refuses non-empty
/// directories, so concurrent entries are never harmed.
pub(super) fn rollback_dirs(created: &[PathBuf]) {
    for dir in created.iter().rev() {
        let _ = fs::remove_dir(dir);
    }
}

/// The directory the walk must start from: the literal leading
/// segments of the pattern. A wildcard-free pattern can match only the
/// literal path itself, so the walk starts from its parent directory
/// for the literal file to be among the collected candidates, matching
/// the memory backend's parity.
pub(super) fn walk_root(pattern: &str) -> &str {
    let literal = match pattern.find('*') {
        Some(star) => &pattern[..star],
        None => pattern,
    };
    match literal.rfind('/') {
        Some(0) | None => "/",
        Some(slash) => &literal[..slash],
    }
}

/// `name`, a real file or directory name that `holder`, a virtual
/// directory, holds, as UTF-8 text. A name that is not UTF-8 has no
/// virtual spelling, so it is refused with the byte offset where it
/// stops being UTF-8.
pub(super) fn utf8_name<'a>(name: &'a OsStr, holder: &str) -> Result<&'a str, VfsError> {
    std::str::from_utf8(name.as_encoded_bytes()).map_err(|err| VfsError::NotUtf8 {
        path: holder.to_owned(),
        valid_up_to: err.valid_up_to(),
    })
}

/// Which entry types [`walk_glob`] keeps.
#[derive(Clone, Copy)]
pub(super) enum GlobFilter {
    Any,
    FilesOnly,
    DirsOnly,
}

enum PatSeg {
    DoubleStar,
    Single(Vec<GlobToken>),
}

struct WalkFrame {
    real_dir: PathBuf,
    virtual_dir: String,
    reachable: Vec<bool>,
    ancestors: Vec<PathBuf>,
}

/// Iteratively walks `root_dir` (virtual path `virtual_root`) matching the
/// canonical `pattern`, pruning any directory whose entries cannot match,
/// following symlinks whose canonical target stays under `rooted_base` (if
/// any), skipping dangling or escaping links, and breaking symlink cycles
/// deterministically by ancestor chain.
pub(super) fn walk_glob(
    root_dir: &Path,
    virtual_root: &str,
    pattern: &str,
    rooted_base: Option<&Path>,
    filter: GlobFilter,
) -> Result<Vec<String>, VfsError> {
    let pat_segs: Vec<&str> = split_segments(pattern);
    let base_depth = split_segments(virtual_root).len();
    if pat_segs.len() <= base_depth {
        return Ok(Vec::new());
    }
    let rem: Vec<PatSeg> = pat_segs[base_depth..]
        .iter()
        .map(|&seg| {
            if seg == "**" {
                PatSeg::DoubleStar
            } else {
                PatSeg::Single(compile_glob(seg.as_bytes()))
            }
        })
        .collect();
    let mut init = vec![false; rem.len() + 1];
    init[0] = true;
    propagate_double_stars(&rem, &mut init);
    let mut ancestors = Vec::new();
    if let Ok(canon) = fs::canonicalize(root_dir) {
        ancestors.push(canon);
    }

    let mut matches = Vec::new();
    let mut stack = vec![WalkFrame {
        real_dir: root_dir.to_path_buf(),
        virtual_dir: virtual_root.to_owned(),
        reachable: init,
        ancestors,
    }];

    while let Some(frame) = stack.pop() {
        let failed = |err: std::io::Error| map_io(&frame.virtual_dir, &err);
        for entry in fs::read_dir(&frame.real_dir).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            let file_name = entry.file_name();
            let name = utf8_name(&file_name, &frame.virtual_dir)?;
            let child_reachable = step_reachable(&rem, &frame.reachable, name.as_bytes());
            let is_match = child_reachable[rem.len()];
            let should_descend = child_reachable[..rem.len()].iter().any(|&b| b);
            if !is_match && !should_descend {
                continue;
            }
            let child_virtual = if frame.virtual_dir == "/" {
                format!("/{name}")
            } else {
                format!("{}/{name}", frame.virtual_dir)
            };
            let file_type = entry.file_type().map_err(failed)?;
            if file_type.is_symlink() {
                visit_symlink(
                    &entry.path(),
                    child_virtual,
                    is_match,
                    should_descend,
                    child_reachable,
                    &frame.ancestors,
                    rooted_base,
                    filter,
                    &mut matches,
                    &mut stack,
                );
            } else if file_type.is_dir() {
                if is_match && matches!(filter, GlobFilter::Any | GlobFilter::DirsOnly) {
                    matches.push(child_virtual.clone());
                }
                if should_descend {
                    let real_dir = entry.path();
                    let mut next_ancestors = frame.ancestors.clone();
                    if let Ok(canon) = fs::canonicalize(&real_dir) {
                        next_ancestors.push(canon);
                    }
                    stack.push(WalkFrame {
                        real_dir,
                        virtual_dir: child_virtual,
                        reachable: child_reachable,
                        ancestors: next_ancestors,
                    });
                }
            } else if file_type.is_file()
                && is_match
                && matches!(filter, GlobFilter::Any | GlobFilter::FilesOnly)
            {
                matches.push(child_virtual);
            }
        }
    }
    matches.sort_unstable();
    Ok(matches)
}

#[expect(
    clippy::too_many_arguments,
    reason = "private helper sharing the iterative walk state cleanly"
)]
fn visit_symlink(
    link_path: &Path,
    child_virtual: String,
    is_match: bool,
    should_descend: bool,
    child_reachable: Vec<bool>,
    ancestors: &[PathBuf],
    rooted_base: Option<&Path>,
    filter: GlobFilter,
    matches: &mut Vec<String>,
    stack: &mut Vec<WalkFrame>,
) {
    let Ok(canonical) = fs::canonicalize(link_path) else {
        return;
    };
    if let Some(root) = rooted_base
        && !canonical.starts_with(root)
    {
        return;
    }
    let Ok(meta) = fs::metadata(&canonical) else {
        return;
    };
    if meta.is_dir() {
        if is_match && matches!(filter, GlobFilter::Any | GlobFilter::DirsOnly) {
            matches.push(child_virtual.clone());
        }
        if should_descend && !ancestors.contains(&canonical) {
            let mut next_ancestors = ancestors.to_vec();
            next_ancestors.push(canonical.clone());
            stack.push(WalkFrame {
                real_dir: canonical,
                virtual_dir: child_virtual,
                reachable: child_reachable,
                ancestors: next_ancestors,
            });
        }
    } else if meta.is_file()
        && is_match
        && matches!(filter, GlobFilter::Any | GlobFilter::FilesOnly)
    {
        matches.push(child_virtual);
    }
}

fn split_segments(path: &str) -> Vec<&str> {
    let trimmed = path.trim_start_matches('/');
    if trimmed.is_empty() {
        Vec::new()
    } else {
        trimmed.split('/').collect()
    }
}

fn propagate_double_stars(rem: &[PatSeg], state: &mut [bool]) {
    for i in 0..rem.len() {
        if state[i] && matches!(rem[i], PatSeg::DoubleStar) {
            state[i + 1] = true;
        }
    }
}

fn step_reachable(rem: &[PatSeg], current: &[bool], name: &[u8]) -> Vec<bool> {
    let mut next = vec![false; rem.len() + 1];
    for i in 0..rem.len() {
        if !current[i] {
            continue;
        }
        match &rem[i] {
            PatSeg::DoubleStar => {
                next[i] = true;
                next[i + 1] = true;
            }
            PatSeg::Single(tokens) => {
                if matches_tokens(tokens, name) {
                    next[i + 1] = true;
                }
            }
        }
    }
    propagate_double_stars(rem, &mut next);
    next
}

/// Builds metadata from only the fields the operating system tracks.
pub(super) fn stat_of(metadata: &fs::Metadata) -> Stat {
    Stat::new(platform::file_type_of(metadata.file_type()), metadata.len())
        .with_mode(platform::mode_of(metadata))
        .with_modified(metadata.modified().ok())
        .with_created(metadata.created().ok())
}
