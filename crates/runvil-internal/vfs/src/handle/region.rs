//! Region geometry: the parent, the created ancestors, the subtree
//! cover, and the pattern overlap that the claims checks compare
//! regions by.

use crate::glob::{GlobToken, compile_glob, matches_tokens, validate_glob_grammar};
use crate::path::VfsPath;

/// The parent directory of `path`, or `None` at the namespace root.
pub(super) fn parent_of(path: &VfsPath) -> Option<VfsPath> {
    if path.as_str() == "/" {
        return None;
    }
    let (parent, _) = path.as_str().rsplit_once('/')?;
    if parent.is_empty() {
        Some(VfsPath::root())
    } else {
        Some(VfsPath::from_canonical(parent))
    }
}

/// The ancestors a write to `path` may create, nearest first, excluding
/// the namespace root: creating the file may create its parent
/// directories.
pub(super) fn may_create(path: &VfsPath) -> Vec<VfsPath> {
    let mut ancestors = Vec::new();
    let mut rest = path.as_str();
    while let Some((parent, _)) = rest.rsplit_once('/') {
        if parent.is_empty() {
            break;
        }
        rest = parent;
        ancestors.push(VfsPath::from_canonical(parent));
    }
    ancestors
}

/// Whether `subtree` covers `path`: the subtree is the path itself or
/// everything under it.
pub(super) fn subtree_covers(subtree: &VfsPath, path: &VfsPath) -> bool {
    subtree.as_str() == "/"
        || path.as_str() == subtree.as_str()
        || path
            .as_str()
            .strip_prefix(subtree.as_str())
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Compiles a canonical glob `pattern` once for repeated matching, or
/// returns `None` when its grammar is invalid (treated conservatively as
/// matching every path).
pub(super) fn compile_pattern(pattern: &VfsPath) -> Option<Vec<GlobToken>> {
    validate_glob_grammar(pattern.as_str())
        .ok()
        .map(|()| compile_glob(pattern.as_str().as_bytes()))
}

/// Whether a compiled pattern (from [`compile_pattern`]) matches `path`.
pub(super) fn tokens_match_path(tokens: Option<&[GlobToken]>, path: &VfsPath) -> bool {
    tokens.is_none_or(|compiled| matches_tokens(compiled, path.as_str().as_bytes()))
}

/// Whether `pattern` matches `path`, as the glob grammar reads it. A
/// pattern whose grammar did not pass validation matches conservatively.
pub(super) fn pattern_matches_path(pattern: &VfsPath, path: &VfsPath) -> bool {
    tokens_match_path(compile_pattern(pattern).as_deref(), path)
}

/// Splits a canonical path into its non-empty `/`-separated segments.
fn path_segments(path: &str) -> Vec<&str> {
    let trimmed = path.trim_start_matches('/');
    if trimmed.is_empty() {
        Vec::new()
    } else {
        trimmed.split('/').collect()
    }
}

/// Whether `pattern` can match `subtree` itself or any descendant under
/// `subtree`, evaluated by segment-level glob DP so partial-segment
/// wildcards and `**` stay symmetric across `claim_glob` and `check_subtree`.
pub(super) fn pattern_overlaps_subtree(pattern: &VfsPath, subtree: &VfsPath) -> bool {
    if validate_glob_grammar(pattern.as_str()).is_err() {
        return true;
    }
    let pat_segs = path_segments(pattern.as_str());
    let sub_segs = path_segments(subtree.as_str());
    if pat_segs.is_empty() {
        return sub_segs.is_empty();
    }
    if sub_segs.is_empty() {
        return true;
    }
    let m = pat_segs.len();
    let mut reach = vec![false; m + 1];
    reach[0] = true;
    for i in 0..m {
        if reach[i] && pat_segs[i] == "**" {
            reach[i + 1] = true;
        }
    }
    for sub in sub_segs {
        let mut next = vec![false; m + 1];
        for i in 0..m {
            if !reach[i] {
                continue;
            }
            if pat_segs[i] == "**" {
                next[i] = true;
                next[i + 1] = true;
            } else if matches_tokens(&compile_glob(pat_segs[i].as_bytes()), sub.as_bytes()) {
                next[i + 1] = true;
            }
        }
        for i in 0..m {
            if next[i] && pat_segs[i] == "**" {
                next[i + 1] = true;
            }
        }
        reach = next;
    }
    reach.into_iter().any(|matched| matched)
}
