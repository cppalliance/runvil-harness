//! The claims ledger: the tables of who touched what, shared by every
//! scope of one storage view, and the checks and records of a single
//! path's reads and writes.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use super::region::{compile_pattern, may_create, parent_of, subtree_covers, tokens_match_path};
use super::scope::{Clock, Scope, ScopeId, View};
use crate::error::VfsError;
use crate::path::VfsPath;
use crate::traits::ExecId;

/// Whether an operation claims read or write intent on its region.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ClaimKind {
    Read,
    Write,
}

impl fmt::Display for ClaimKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read => f.write_str("read"),
            Self::Write => f.write_str("write"),
        }
    }
}

/// One recorded access: the identity, its deterministic per-scope ordinal,
/// and its own clock entry at that moment.
#[derive(Clone, Copy)]
pub(super) struct Epoch {
    pub(super) id: ExecId,
    pub(super) ordinal: u64,
    pub(super) clock: Clock,
}

/// The bookkeeping of who touched what, shared by every scope of one
/// storage view. A claim holds for its scope's whole life - a prune only
/// collapses the epochs its own scope has ordered - and is ignored once
/// its scope ends and purged lazily.
pub(super) struct Claims {
    inner: Mutex<ClaimsTables>,
}

/// How large the tables must grow before a prune runs.
pub(super) const PRUNE_AT: usize = 4096;

/// One region's claims: the last write as a single epoch, reads as the
/// latest epoch per identity, and may-create writes the same way - the
/// FastTrack representation, which never stores a full vector clock per
/// claim. Every claim is tagged with its scope and per-scope ordinal.
#[derive(Default)]
pub(super) struct RegionClaims {
    /// The last write epoch and its scope.
    pub(super) write: Option<(ScopeId, Epoch)>,
    /// Read epochs: the latest per identity, tagged by scope and ordinal.
    pub(super) reads: HashMap<ExecId, (ScopeId, u64, Clock)>,
    /// May-create write epochs: the latest per identity, tagged by scope and ordinal.
    pub(super) created: HashMap<ExecId, (ScopeId, u64, Clock)>,
}

pub(super) struct ClaimsTables {
    /// Path-keyed regions, one map per kind, so the conservative scans
    /// (patterns matching paths, subtrees covering paths) walk only the
    /// regions that can overlap them. Keyed by `Arc<str>` so `&str` lookups
    /// work via `Borrow<str>` with zero allocation.
    pub(super) paths: HashMap<Arc<str>, RegionClaims>,
    pub(super) children: HashMap<Arc<str>, RegionClaims>,
    pub(super) patterns: HashMap<Arc<str>, RegionClaims>,
    pub(super) subtrees: HashMap<Arc<str>, RegionClaims>,
    pub(super) ancestors: HashMap<Arc<str>, RegionClaims>,
    /// The scopes with claims in these tables, for the liveness check.
    pub(super) scopes: HashMap<ScopeId, Weak<Scope>>,
    /// The approximate claim count, for the prune trigger.
    pub(super) entries: usize,
    /// The count past which the next prune runs: at least [`PRUNE_AT`],
    /// and twice what survived the last prune, so a table of live claims
    /// does not prune on every claim.
    pub(super) prune_at: usize,
}

impl ClaimsTables {
    fn new() -> Self {
        Self {
            paths: HashMap::new(),
            children: HashMap::new(),
            patterns: HashMap::new(),
            subtrees: HashMap::new(),
            ancestors: HashMap::new(),
            scopes: HashMap::new(),
            entries: 0,
            prune_at: PRUNE_AT,
        }
    }

    /// Whether `other`'s claim conflicts with an access by `view` of
    /// `scope`. Within one scope the claim is ordered before the access
    /// exactly when the access's view has seen it; claims from another
    /// live scope always conflict, and an ended scope's are ignored.
    pub(super) fn conflicts(
        &self,
        scope: &Scope,
        view: &View,
        other_scope: ScopeId,
        other: ExecId,
        other_clock: Clock,
    ) -> bool {
        if other_scope == scope.id {
            return other_clock > view.seen_clock(other);
        }
        self.scopes
            .get(&other_scope)
            .and_then(Weak::upgrade)
            .is_some_and(|other| !other.ended())
    }
}

impl Claims {
    pub(super) fn new() -> Self {
        Self {
            inner: Mutex::new(ClaimsTables::new()),
        }
    }

    /// Poison-safe lock: each guard scope is one complete table mutation,
    /// so a panicking claimant cannot leave the tables half-updated.
    pub(super) fn tables(&self) -> MutexGuard<'_, ClaimsTables> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Registers `scope` in these tables' registry: claims tagged with
    /// the scope's id stay checkable for liveness.
    pub(super) fn register_scope(&self, scope: &Arc<Scope>) {
        self.tables()
            .scopes
            .entry(scope.id)
            .or_insert_with(|| Arc::downgrade(scope));
    }

    /// Checks and records a write of `path` by `id` of `scope`: every
    /// check of [`Claims::check_write`] first, then the record, so a
    /// refused write leaves no claim behind.
    pub(super) fn claim_write(
        &self,
        scope: &Scope,
        id: ExecId,
        path: &VfsPath,
    ) -> Result<(), VfsError> {
        let mut tables = self.tables();
        let view = scope.view(id, path)?;
        Self::check_write(&tables, scope, &view, path)?;
        Self::record_write(&mut tables, scope, &view, path);
        Self::finish_claim(scope, id, &mut tables, view.own, 1);
        Ok(())
    }

    /// The checks of a write of `path` by `view` of `scope` against the
    /// regions it overlaps - the path's own reads and writes, the writes
    /// that may create the path as a directory, its parent's children,
    /// every pattern that matches it, and every subtree that covers it -
    /// and of the ancestors it may create against their reads and
    /// writes, their parents' children, and the patterns that match
    /// them. Records nothing.
    pub(super) fn check_write(
        tables: &ClaimsTables,
        scope: &Scope,
        view: &View,
        path: &VfsPath,
    ) -> Result<(), VfsError> {
        let path_str = path.as_str();
        let mut search = ConflictSearch::new(tables, scope, view);
        if let Some(region) = tables.paths.get(path_str) {
            search.check_epoch(region.write, ClaimKind::Write);
            search.check_map(&region.reads, ClaimKind::Read);
        }
        if let Some(region) = tables.ancestors.get(path_str) {
            search.check_map(&region.created, ClaimKind::Write);
        }
        if let Some(parent) = parent_of(path_str)
            && let Some(region) = tables.children.get(parent)
        {
            search.check_map(&region.reads, ClaimKind::Read);
        }
        for (subtree, region) in &tables.subtrees {
            if subtree_covers(subtree, path_str) {
                search.check_epoch(region.write, ClaimKind::Write);
            }
        }
        for ancestor in may_create(path_str) {
            // An ancestor it may create is checked, like the leaf,
            // against its parent's listings and the patterns that match
            // it, since creating it changes what those observe. It is
            // also checked against its own reads and writes: a read
            // observes the entry this write may create under it, and a
            // write or remove of the ancestor itself races with the
            // creation, while another write may create alongside.
            if let Some(parent) = parent_of(ancestor)
                && let Some(region) = tables.children.get(parent)
            {
                search.check_map(&region.reads, ClaimKind::Read);
            }
            if let Some(region) = tables.paths.get(ancestor) {
                search.check_epoch(region.write, ClaimKind::Write);
                search.check_map(&region.reads, ClaimKind::Read);
            }
        }
        // Compile each pattern once and test both `path` and every ancestor
        // this write may create.
        for (pattern, region) in &tables.patterns {
            let tokens = compile_pattern(pattern);
            let matches_any = tokens_match_path(tokens.as_deref(), path_str)
                || may_create(path_str)
                    .any(|ancestor| tokens_match_path(tokens.as_deref(), ancestor));
            if matches_any {
                search.check_map(&region.reads, ClaimKind::Read);
            }
        }
        search.finish(path, ClaimKind::Write)
    }

    /// Records a checked write of `path` by `view` of `scope`: the last
    /// write replaces the standing one, reads ordered before it clear (an
    /// access racing with one of them races with the write instead), and
    /// each ancestor it may create gains a may-create claim.
    pub(super) fn record_write(
        tables: &mut ClaimsTables,
        scope: &Scope,
        view: &View,
        path: &VfsPath,
    ) {
        let region = tables.paths.entry(path.as_arc()).or_default();
        region.write = Some((
            scope.id,
            Epoch {
                id: view.id,
                ordinal: view.ordinal,
                clock: view.own,
            },
        ));
        region
            .reads
            .retain(|&other, &mut (other_scope, _, other_clock)| {
                other_scope != scope.id || other_clock > view.seen_clock(other)
            });
        for ancestor in may_create(path.as_str()) {
            let region = if let Some(region) = tables.ancestors.get_mut(ancestor) {
                region
            } else {
                tables.ancestors.entry(Arc::from(ancestor)).or_default()
            };
            region
                .created
                .insert(view.id, (scope.id, view.ordinal, view.own));
        }
    }

    /// Checks and records a read of `path` by `id` of `scope`: every
    /// check of [`Claims::check_read`] first, then the record.
    pub(super) fn claim_read(
        &self,
        scope: &Scope,
        id: ExecId,
        path: &VfsPath,
    ) -> Result<(), VfsError> {
        let mut tables = self.tables();
        let view = scope.view(id, path)?;
        Self::check_read(&tables, scope, &view, path)?;
        Self::record_read(&mut tables, scope, &view, path);
        Self::finish_claim(scope, id, &mut tables, view.own, 1);
        Ok(())
    }

    /// The checks of a read of `path` by `view` of `scope`: the path's
    /// last write, the may-create writes on the path itself, and every
    /// subtree that covers it. Reads never conflict with reads. Records
    /// nothing.
    pub(super) fn check_read(
        tables: &ClaimsTables,
        scope: &Scope,
        view: &View,
        path: &VfsPath,
    ) -> Result<(), VfsError> {
        let path_str = path.as_str();
        let mut search = ConflictSearch::new(tables, scope, view);
        if let Some(region) = tables.paths.get(path_str) {
            search.check_epoch(region.write, ClaimKind::Write);
        }
        if let Some(region) = tables.ancestors.get(path_str) {
            search.check_map(&region.created, ClaimKind::Write);
        }
        for (subtree, region) in &tables.subtrees {
            if subtree_covers(subtree, path_str) {
                search.check_epoch(region.write, ClaimKind::Write);
            }
        }
        search.finish(path, ClaimKind::Read)
    }

    /// Records a checked read of `path` by `view` of `scope`.
    pub(super) fn record_read(
        tables: &mut ClaimsTables,
        scope: &Scope,
        view: &View,
        path: &VfsPath,
    ) {
        let region = tables.paths.entry(path.as_arc()).or_default();
        region
            .reads
            .insert(view.id, (scope.id, view.ordinal, view.own));
    }
}

/// Deterministic winner selected across all conflicting claims checked for
/// one operation: same-scope conflicts sort ahead of cross-scope ones, then
/// by smallest per-scope ordinal, clock, and claim kind.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ConflictPick {
    cross_scope: bool,
    other_ordinal: u64,
    other_clock: Clock,
    other_kind: ClaimKind,
}

/// Accumulates conflicting claims across unordered `HashMap` scans so the
/// reported conflict is independent of map iteration order and process-wide
/// `ExecId` values.
pub(super) struct ConflictSearch<'a> {
    tables: &'a ClaimsTables,
    scope: &'a Scope,
    view: &'a View,
    best: Option<ConflictPick>,
}

impl<'a> ConflictSearch<'a> {
    pub(super) fn new(tables: &'a ClaimsTables, scope: &'a Scope, view: &'a View) -> Self {
        Self {
            tables,
            scope,
            view,
            best: None,
        }
    }

    pub(super) fn check_epoch(&mut self, claim: Option<(ScopeId, Epoch)>, kind: ClaimKind) {
        if let Some((other_scope, epoch)) = claim {
            self.check(other_scope, epoch.id, epoch.ordinal, epoch.clock, kind);
        }
    }

    pub(super) fn check_map(
        &mut self,
        claims: &HashMap<ExecId, (ScopeId, u64, Clock)>,
        kind: ClaimKind,
    ) {
        for (&other, &(other_scope, other_ordinal, other_clock)) in claims {
            self.check(other_scope, other, other_ordinal, other_clock, kind);
        }
    }

    fn check(
        &mut self,
        other_scope: ScopeId,
        other: ExecId,
        other_ordinal: u64,
        other_clock: Clock,
        other_kind: ClaimKind,
    ) {
        if !self
            .tables
            .conflicts(self.scope, self.view, other_scope, other, other_clock)
        {
            return;
        }
        let pick = ConflictPick {
            cross_scope: other_scope != self.scope.id,
            other_ordinal,
            other_clock,
            other_kind,
        };
        if self.best.is_none_or(|current| pick < current) {
            self.best = Some(pick);
        }
    }

    pub(super) fn finish(self, path: &VfsPath, kind: ClaimKind) -> Result<(), VfsError> {
        match self.best {
            Some(pick) => Err(conflict(path, self.view.ordinal, kind, pick)),
            None => Ok(()),
        }
    }
}

/// The conflict error names the path, deterministic per-scope ordinals (or
/// another scope), and both claim kinds so two identical runs in one process
/// produce identical diagnostics and answer records.
fn conflict(path: &VfsPath, ordinal: u64, kind: ClaimKind, pick: ConflictPick) -> VfsError {
    let detail = if pick.cross_scope {
        format!(
            "{kind} on {path} by identity #{ordinal} conflicts with a {} claim from another scope",
            pick.other_kind
        )
    } else {
        format!(
            "{kind} on {path} by identity #{ordinal} conflicts with a {} claim by identity #{}",
            pick.other_kind, pick.other_ordinal
        )
    };
    VfsError::Conflict {
        path: path.to_string(),
        detail,
    }
}
