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
) -> Result<(PathBuf, fs::File), VfsError> {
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
    let mut pairs: Vec<(&str, &Path)> = Vec::new();
    let mut v_cur = path.as_str();
    let mut r_cur = real;
    while let Some((v_parent, _)) = v_cur.rsplit_once('/') {
        let Some(r_parent) = r_cur.parent() else {
            break;
        };
        if v_parent.is_empty() {
            break;
        }
        pairs.push((v_parent, r_parent));
        v_cur = v_parent;
        r_cur = r_parent;
    }

    let mut created = Vec::new();
    for (v_anc, r_anc) in pairs.into_iter().rev() {
        match fs::metadata(r_anc) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => {
                rollback_dirs(&created);
                return Err(VfsError::NotADirectory {
                    path: v_anc.to_owned(),
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => match fs::create_dir(r_anc) {
                Ok(()) => created.push(r_anc.to_path_buf()),
                Err(create_err) if create_err.kind() == std::io::ErrorKind::AlreadyExists => {
                    if !fs::metadata(r_anc).is_ok_and(|meta| meta.is_dir()) {
                        rollback_dirs(&created);
                        return Err(VfsError::NotADirectory {
                            path: v_anc.to_owned(),
                        });
                    }
                }
                Err(create_err) => {
                    rollback_dirs(&created);
                    return Err(map_io(v_anc, &create_err));
                }
            },
            Err(err) => {
                rollback_dirs(&created);
                return Err(map_io(v_anc, &err));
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
    is_canonical: bool,
}

enum WalkStep {
    Enter(WalkFrame),
    PopAncestor,
}

/// Stateful iterative glob walker maintaining one shared ancestor stack and
/// one reusable reachability scratch buffer across the entire traversal.
struct GlobWalker<'a> {
    rem: Vec<PatSeg>,
    rooted_base: Option<&'a Path>,
    filter: GlobFilter,
    matches: Vec<String>,
    stack: Vec<WalkStep>,
    active_ancestors: Vec<PathBuf>,
    next_reachable: Vec<bool>,
}

impl GlobWalker<'_> {
    fn run(&mut self) -> Result<(), VfsError> {
        while let Some(step) = self.stack.pop() {
            let frame = match step {
                WalkStep::PopAncestor => {
                    self.active_ancestors.pop();
                    continue;
                }
                WalkStep::Enter(frame) => frame,
            };
            let failed = |err: std::io::Error| map_io(&frame.virtual_dir, &err);
            let entries = fs::read_dir(&frame.real_dir).map_err(failed)?;
            // Push this directory's canonical path onto the shared DFS ancestor
            // stack and schedule a pop after all descendants finish.
            let canon = if frame.is_canonical {
                Some(frame.real_dir)
            } else {
                fs::canonicalize(&frame.real_dir).ok()
            };
            if let Some(canon) = canon {
                self.active_ancestors.push(canon);
                self.stack.push(WalkStep::PopAncestor);
            }
            for entry in entries {
                let entry = entry.map_err(failed)?;
                let file_name = entry.file_name();
                let name = utf8_name(&file_name, &frame.virtual_dir)?;
                step_reachable(
                    &self.rem,
                    &frame.reachable,
                    name.as_bytes(),
                    &mut self.next_reachable,
                );
                let is_match = self.next_reachable[self.rem.len()];
                let should_descend = self.next_reachable[..self.rem.len()].iter().any(|&b| b);
                if !is_match && !should_descend {
                    continue;
                }
                let file_type = entry.file_type().map_err(failed)?;
                if file_type.is_symlink() {
                    let child_virtual = format_child(&frame.virtual_dir, name);
                    self.visit_symlink(&entry.path(), child_virtual, is_match, should_descend);
                } else if file_type.is_dir() {
                    let record =
                        is_match && matches!(self.filter, GlobFilter::Any | GlobFilter::DirsOnly);
                    if record && !should_descend {
                        self.matches.push(format_child(&frame.virtual_dir, name));
                    } else if should_descend {
                        let child_virtual = format_child(&frame.virtual_dir, name);
                        if record {
                            self.matches.push(child_virtual.clone());
                        }
                        self.stack.push(WalkStep::Enter(WalkFrame {
                            real_dir: entry.path(),
                            virtual_dir: child_virtual,
                            reachable: self.next_reachable.clone(),
                            is_canonical: false,
                        }));
                    }
                } else if file_type.is_file()
                    && is_match
                    && matches!(self.filter, GlobFilter::Any | GlobFilter::FilesOnly)
                {
                    self.matches.push(format_child(&frame.virtual_dir, name));
                }
            }
        }
        Ok(())
    }

    fn visit_symlink(
        &mut self,
        link_path: &Path,
        child_virtual: String,
        is_match: bool,
        should_descend: bool,
    ) {
        let Ok(canonical) = fs::canonicalize(link_path) else {
            return;
        };
        if let Some(root) = self.rooted_base
            && !canonical.starts_with(root)
        {
            return;
        }
        let Ok(meta) = fs::metadata(&canonical) else {
            return;
        };
        if meta.is_dir() {
            let record = is_match && matches!(self.filter, GlobFilter::Any | GlobFilter::DirsOnly);
            let descend = should_descend && !self.active_ancestors.contains(&canonical);
            if record && !descend {
                self.matches.push(child_virtual);
            } else if descend {
                if record {
                    self.matches.push(child_virtual.clone());
                }
                self.stack.push(WalkStep::Enter(WalkFrame {
                    real_dir: canonical,
                    virtual_dir: child_virtual,
                    reachable: self.next_reachable.clone(),
                    is_canonical: true,
                }));
            }
        } else if meta.is_file()
            && is_match
            && matches!(self.filter, GlobFilter::Any | GlobFilter::FilesOnly)
        {
            self.matches.push(child_virtual);
        }
    }
}

fn format_child(parent: &str, name: &str) -> String {
    if parent == "/" {
        format!("/{name}")
    } else {
        format!("{parent}/{name}")
    }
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
    let base_depth = split_segments(virtual_root).count();
    let rem: Vec<PatSeg> = split_segments(pattern)
        .skip(base_depth)
        .map(|seg| {
            if seg == "**" {
                PatSeg::DoubleStar
            } else {
                PatSeg::Single(compile_glob(seg.as_bytes()))
            }
        })
        .collect();
    if rem.is_empty() {
        return Ok(Vec::new());
    }
    let state_len = rem.len() + 1;
    let mut init = vec![false; state_len];
    init[0] = true;
    propagate_double_stars(&rem, &mut init);

    let mut walker = GlobWalker {
        rem,
        rooted_base,
        filter,
        matches: Vec::new(),
        stack: vec![WalkStep::Enter(WalkFrame {
            real_dir: root_dir.to_path_buf(),
            virtual_dir: virtual_root.to_owned(),
            reachable: init,
            is_canonical: false,
        })],
        active_ancestors: Vec::new(),
        next_reachable: vec![false; state_len],
    };
    walker.run()?;
    walker.matches.sort_unstable();
    Ok(walker.matches)
}

fn split_segments(path: &str) -> impl Iterator<Item = &str> {
    let trimmed = path.trim_start_matches('/');
    (!trimmed.is_empty())
        .then(|| trimmed.split('/'))
        .into_iter()
        .flatten()
}

fn propagate_double_stars(rem: &[PatSeg], state: &mut [bool]) {
    for i in 0..rem.len() {
        if state[i] && matches!(rem[i], PatSeg::DoubleStar) {
            state[i + 1] = true;
        }
    }
}

fn step_reachable(rem: &[PatSeg], current: &[bool], name: &[u8], next: &mut [bool]) {
    next.fill(false);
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
    propagate_double_stars(rem, next);
}

/// Builds metadata from only the fields the operating system tracks.
pub(super) fn stat_of(metadata: &fs::Metadata) -> Stat {
    Stat::new(platform::file_type_of(metadata.file_type()), metadata.len())
        .with_mode(platform::mode_of(metadata))
        .with_modified(metadata.modified().ok())
        .with_created(metadata.created().ok())
}
