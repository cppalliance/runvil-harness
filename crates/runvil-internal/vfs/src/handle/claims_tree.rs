//! The claims that cover more than one path - a directory listing, a
//! glob, a whole subtree, and a rename's or a copy's two paths - and the
//! tail every successful claim ends on.

use super::claims::{ClaimKind, Claims, ClaimsTables, ConflictSearch, Epoch};
use super::prune::prune;
use super::region::{
    compile_pattern, parent_of, pattern_overlaps_subtree, subtree_covers, tokens_match_path,
};
use super::scope::{Clock, Scope, View};
use crate::error::VfsError;
use crate::path::VfsPath;
use crate::traits::ExecId;

impl Claims {
    /// Checks and records a list of `dir`'s children by `id` of `scope`:
    /// direct-child writes, may-create writes whose created directory is a
    /// direct child of `dir`, every subtree that covers `dir`, and every
    /// subtree rooted at one of its direct children. A subtree rooted deeper
    /// leaves the listing unchanged, so it is not a conflict.
    pub(super) fn claim_list(
        &self,
        scope: &Scope,
        id: ExecId,
        dir: &VfsPath,
    ) -> Result<(), VfsError> {
        let dir_str = dir.as_str();
        let mut tables = self.tables();
        let view = &scope.view(id, dir)?;
        let mut search = ConflictSearch::new(&tables, scope, view);
        for (path, region) in &tables.paths {
            if parent_of(path) == Some(dir_str) {
                search.check_epoch(region.write, ClaimKind::Write);
            }
        }
        for (ancestor, region) in &tables.ancestors {
            if parent_of(ancestor) == Some(dir_str) {
                search.check_map(&region.created, ClaimKind::Write);
            }
        }
        for (subtree, region) in &tables.subtrees {
            if subtree_covers(subtree, dir_str) || parent_of(subtree) == Some(dir_str) {
                search.check_epoch(region.write, ClaimKind::Write);
            }
        }
        search.finish(dir, ClaimKind::Read)?;
        let region = tables.children.entry(dir.as_arc()).or_default();
        region.reads.insert(id, (scope.id, view.ordinal, view.own));
        Self::finish_claim(scope, id, &mut tables, view.own, 1);
        Ok(())
    }

    /// Checks and records a glob of `pattern` by `id` of `scope`: every
    /// path the pattern matches, every may-create ancestor the pattern
    /// matches, and every subtree it overlaps. The pattern itself is the
    /// claim, not each match.
    pub(super) fn claim_glob(
        &self,
        scope: &Scope,
        id: ExecId,
        pattern: &VfsPath,
    ) -> Result<(), VfsError> {
        let pattern_str = pattern.as_str();
        let mut tables = self.tables();
        let view = &scope.view(id, pattern)?;
        let mut search = ConflictSearch::new(&tables, scope, view);
        let tokens = compile_pattern(pattern_str);
        for (path, region) in &tables.paths {
            if tokens_match_path(tokens.as_deref(), path) {
                search.check_epoch(region.write, ClaimKind::Write);
            }
        }
        for (ancestor, region) in &tables.ancestors {
            if tokens_match_path(tokens.as_deref(), ancestor) {
                search.check_map(&region.created, ClaimKind::Write);
            }
        }
        for (subtree, region) in &tables.subtrees {
            if pattern_overlaps_subtree(pattern_str, subtree) {
                search.check_epoch(region.write, ClaimKind::Write);
            }
        }
        search.finish(pattern, ClaimKind::Read)?;
        let region = tables.patterns.entry(pattern.as_arc()).or_default();
        region.reads.insert(id, (scope.id, view.ordinal, view.own));
        Self::finish_claim(scope, id, &mut tables, view.own, 1);
        Ok(())
    }

    /// Checks and records a whole-subtree claim on `path` by `id` of
    /// `scope` (a recursive remove): every check of
    /// [`Claims::check_subtree`] first, then the record.
    pub(super) fn claim_subtree(
        &self,
        scope: &Scope,
        id: ExecId,
        path: &VfsPath,
    ) -> Result<(), VfsError> {
        let mut tables = self.tables();
        let view = scope.view(id, path)?;
        Self::check_subtree(&tables, scope, &view, path)?;
        Self::record_subtree(&mut tables, scope, &view, path);
        Self::finish_claim(scope, id, &mut tables, view.own, 1);
        Ok(())
    }

    /// Checks and records a rename's two claims by `id` of `scope`: the
    /// source as the whole subtree it moves and the destination as a
    /// write. Both are checked under one tables lock before either is
    /// recorded, so a refusal of either leaves neither behind.
    pub(super) fn claim_rename(
        &self,
        scope: &Scope,
        id: ExecId,
        from: &VfsPath,
        to: &VfsPath,
    ) -> Result<(), VfsError> {
        let mut tables = self.tables();
        let view = scope.view(id, from)?;
        Self::check_subtree(&tables, scope, &view, from)?;
        Self::check_write(&tables, scope, &view, to)?;
        Self::record_subtree(&mut tables, scope, &view, from);
        Self::record_write(&mut tables, scope, &view, to);
        Self::finish_claim(scope, id, &mut tables, view.own, 2);
        Ok(())
    }

    /// Checks and records a copy's two claims by `id` of `scope`: the
    /// source as a read and the destination as a write, both checked
    /// under one tables lock before either is recorded.
    pub(super) fn claim_copy(
        &self,
        scope: &Scope,
        id: ExecId,
        from: &VfsPath,
        to: &VfsPath,
    ) -> Result<(), VfsError> {
        let mut tables = self.tables();
        let view = scope.view(id, from)?;
        Self::check_read(&tables, scope, &view, from)?;
        Self::check_write(&tables, scope, &view, to)?;
        Self::record_read(&mut tables, scope, &view, from);
        Self::record_write(&mut tables, scope, &view, to);
        Self::finish_claim(scope, id, &mut tables, view.own, 2);
        Ok(())
    }

    /// The checks of a whole-subtree claim on `path` by `view` of
    /// `scope`: every subtree that covers it or that it covers, every
    /// path and listing under it, the listing of its parent, and every
    /// pattern that overlaps it. Records nothing.
    fn check_subtree(
        tables: &ClaimsTables,
        scope: &Scope,
        view: &View,
        path: &VfsPath,
    ) -> Result<(), VfsError> {
        let path_str = path.as_str();
        let mut search = ConflictSearch::new(tables, scope, view);
        for (other, region) in &tables.subtrees {
            if subtree_covers(path_str, other) || subtree_covers(other, path_str) {
                search.check_epoch(region.write, ClaimKind::Write);
            }
        }
        if let Some(parent) = parent_of(path_str)
            && let Some(region) = tables.children.get(parent)
        {
            search.check_map(&region.reads, ClaimKind::Read);
        }
        for (other, region) in &tables.paths {
            if subtree_covers(path_str, other) {
                search.check_epoch(region.write, ClaimKind::Write);
                search.check_map(&region.reads, ClaimKind::Read);
            }
        }
        for (dir, region) in &tables.children {
            if subtree_covers(path_str, dir) {
                search.check_map(&region.reads, ClaimKind::Read);
            }
        }
        for (pattern, region) in &tables.patterns {
            if pattern_overlaps_subtree(pattern, path_str) {
                search.check_map(&region.reads, ClaimKind::Read);
            }
        }
        search.finish(path, ClaimKind::Write)
    }

    /// Records a checked whole-subtree claim on `path` by `view` of
    /// `scope`.
    fn record_subtree(tables: &mut ClaimsTables, scope: &Scope, view: &View, path: &VfsPath) {
        let region = tables.subtrees.entry(path.as_arc()).or_default();
        region.write = Some((
            scope.id,
            Epoch {
                id: view.id,
                ordinal: view.ordinal,
                clock: view.own,
            },
        ));
    }

    /// The shared tail of a successful operation's `recorded` claims: the
    /// identity's clock advances past its recorded epoch, and a table
    /// that has grown past its threshold prunes.
    pub(super) fn finish_claim(
        scope: &Scope,
        id: ExecId,
        tables: &mut ClaimsTables,
        tick: Clock,
        recorded: usize,
    ) {
        scope.advance(id, tick);
        tables.entries += recorded;
        if tables.entries > tables.prune_at {
            prune(tables);
        }
    }
}
