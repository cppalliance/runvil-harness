//! Region geometry: the parent, the created ancestors, the subtree
//! cover, and the pattern overlap that the claims checks compare
//! regions by.

use crate::glob::{GlobToken, compile_glob, matches_tokens, validate_glob_grammar};

/// The parent directory of `path`, or `None` at the namespace root.
pub(super) fn parent_of(path: &str) -> Option<&str> {
    if path == "/" {
        return None;
    }
    let (parent, _) = path.rsplit_once('/')?;
    Some(if parent.is_empty() { "/" } else { parent })
}

/// The ancestors a write to `path` may create, nearest first, excluding
/// the namespace root: creating the file may create its parent
/// directories.
pub(super) fn may_create(path: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(
        path.rsplit_once('/')
            .map(|(parent, _)| parent)
            .filter(|parent| !parent.is_empty()),
        |rest| {
            rest.rsplit_once('/')
                .map(|(parent, _)| parent)
                .filter(|parent| !parent.is_empty())
        },
    )
}

/// Whether `subtree` covers `path`: the subtree is the path itself or
/// everything under it.
pub(super) fn subtree_covers(subtree: &str, path: &str) -> bool {
    subtree == "/"
        || path == subtree
        || path
            .strip_prefix(subtree)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Compiles a canonical glob `pattern` once for repeated matching, or
/// returns `None` when its grammar is invalid (treated conservatively as
/// matching every path).
pub(super) fn compile_pattern(pattern: &str) -> Option<Vec<GlobToken>> {
    validate_glob_grammar(pattern)
        .ok()
        .map(|()| compile_glob(pattern.as_bytes()))
}

/// Whether a compiled pattern (from [`compile_pattern`]) matches `path`.
pub(super) fn tokens_match_path(tokens: Option<&[GlobToken]>, path: &str) -> bool {
    tokens.is_none_or(|compiled| matches_tokens(compiled, path.as_bytes()))
}

/// Splits a canonical path into its non-empty `/`-separated segments.
fn path_segments(path: &str) -> impl Iterator<Item = &str> {
    let trimmed = path.trim_start_matches('/');
    (!trimmed.is_empty())
        .then(|| trimmed.split('/'))
        .into_iter()
        .flatten()
}

/// One compiled segment of a pattern for [`pattern_overlaps_subtree`].
enum PatternSegment<'a> {
    DoubleStar,
    Literal(&'a str),
    Wildcard(Vec<GlobToken>),
}

/// Whether `pattern` can match `subtree` itself or any descendant under
/// `subtree`, evaluated by segment-level glob DP so partial-segment
/// wildcards and `**` stay symmetric across `claim_glob` and `check_subtree`.
pub(super) fn pattern_overlaps_subtree(pattern: &str, subtree: &str) -> bool {
    if validate_glob_grammar(pattern).is_err() {
        return true;
    }
    let pat_segs: Vec<PatternSegment<'_>> = path_segments(pattern)
        .map(|seg| {
            if seg == "**" {
                PatternSegment::DoubleStar
            } else if seg.contains('*') {
                PatternSegment::Wildcard(compile_glob(seg.as_bytes()))
            } else {
                PatternSegment::Literal(seg)
            }
        })
        .collect();
    let mut sub_segs = path_segments(subtree).peekable();
    if pat_segs.is_empty() {
        return sub_segs.peek().is_none();
    }
    if sub_segs.peek().is_none() {
        return true;
    }
    let m = pat_segs.len();
    let mut reach = vec![false; m + 1];
    let mut next = vec![false; m + 1];
    reach[0] = true;
    for i in 0..m {
        if reach[i] && matches!(pat_segs[i], PatternSegment::DoubleStar) {
            reach[i + 1] = true;
        }
    }
    for sub in sub_segs {
        next.fill(false);
        for i in 0..m {
            if !reach[i] {
                continue;
            }
            match &pat_segs[i] {
                PatternSegment::DoubleStar => {
                    next[i] = true;
                    next[i + 1] = true;
                }
                PatternSegment::Literal(lit) if *lit == sub => {
                    next[i + 1] = true;
                }
                PatternSegment::Wildcard(tokens) if matches_tokens(tokens, sub.as_bytes()) => {
                    next[i + 1] = true;
                }
                _ => {}
            }
        }
        for i in 0..m {
            if next[i] && matches!(pat_segs[i], PatternSegment::DoubleStar) {
                next[i + 1] = true;
            }
        }
        std::mem::swap(&mut reach, &mut next);
    }
    reach.into_iter().any(|matched| matched)
}
