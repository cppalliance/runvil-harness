//! [`ScopeHandle`], the authority over one scope: forking, joining, and
//! ending its identities, and ending the scope itself.

use std::fmt;
use std::sync::{Arc, Weak};

#[cfg(doc)]
use super::VfsRef;
use super::{Access, ClockSnapshot, Scope};
use crate::error::VfsError;
use crate::observe::Origin;
use crate::traits::ExecId;

/// The authority over one scope, which [`VfsRef::acquire_scope`] returns
/// beside the scope's root [`Access`].
///
/// No other call makes one, and an `Access` never yields one. So code
/// that holds only accesses, such as a caller given the access of a tool
/// call or a store view, cannot fork, join, or end an identity, or end
/// the scope.
/// Every method that takes an `Access` panics on one from another scope,
/// so a scope handle acts on its own scope alone.
/// A scope handle never keeps its scope alive.
#[derive(Clone)]
pub struct ScopeHandle(Weak<Scope>);

impl fmt::Debug for ScopeHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ScopeHandle").finish_non_exhaustive()
    }
}

impl ScopeHandle {
    /// The scope handle on `scope`, for the acquisition that started it.
    pub(super) fn new(scope: &Arc<Scope>) -> ScopeHandle {
        ScopeHandle(Arc::downgrade(scope))
    }

    /// Returns the capability for a new concurrent thread of execution,
    /// forked from `parent`.
    ///
    /// The child gets a fresh [`ExecId`] in this scope, and the spawn is
    /// the fork: the child shares a snapshot of the parent's vector clock
    /// plus its own entry, while the parent's entry advances, so the
    /// parent's later accesses are not ordered before the child's.
    /// Everything the parent did before the spawn happens before the
    /// child's first step. `origin` labels the child's operation events,
    /// as in [`VfsRef::acquire`].
    ///
    /// # Errors
    /// Returns [`VfsError::ScopeEnded`] when the scope or `parent`'s tool
    /// call has ended, or an error when the backend refuses to acquire the
    /// child's identity. A refused acquire still advances `parent`'s own
    /// clock entry, which orders nothing new.
    ///
    /// # Panics
    /// Panics when `parent` belongs to another scope.
    #[track_caller]
    pub fn spawn(&self, parent: &Access, origin: Origin) -> Result<Access, VfsError> {
        self.assert_governs(parent);
        parent.spawn(origin)
    }

    /// Merges `child`'s final clock into `owner`'s: the join, the matching
    /// edge of [`ScopeHandle::spawn`]'s fork. Everything `child` did - its
    /// writes included - happens before `owner`'s next step, so where
    /// claims are checked the owner then reads what the child wrote
    /// without a conflict. A child whose identity
    /// is still live contributes its current clock; a child whose last
    /// access dropped contributes its final clock, which the scope keeps for
    /// exactly this. A child ended through [`ScopeHandle::end_access`] keeps
    /// no seen snapshot, so joining it again contributes only its own entry
    /// and fork chain. An identity this scope never held - a timer's, or
    /// another scope's - joins nothing.
    pub fn join(&self, owner: ExecId, child: ExecId) {
        if let Some(scope) = self.0.upgrade() {
            scope.join(owner, child);
        }
    }

    pub(crate) fn snapshot(&self, id: ExecId) -> Option<ClockSnapshot> {
        self.0.upgrade().and_then(|scope| scope.snapshot(id))
    }

    pub(crate) fn join_snapshot(&self, owner: ExecId, snapshot: &ClockSnapshot) {
        if let Some(scope) = self.0.upgrade() {
            scope.join_snapshot(owner, snapshot);
        }
    }

    /// Ends `child`, the identity of one tool call: merges its clock into
    /// `owner`'s, as [`ScopeHandle::join`] does, when `owner` is `Some`, and
    /// drops its seen snapshot. Every access still holding `child` - the
    /// tool's own, a store view derived from it - refuses its next
    /// operation, spawn, or store view with [`VfsError::ScopeEnded`] while
    /// the scope stays open. An identity this scope never held is left
    /// alone, and the call is a no-op once every access in the scope has
    /// dropped.
    pub fn end_access(&self, owner: Option<ExecId>, child: ExecId) {
        if let Some(scope) = self.0.upgrade() {
            scope.end(owner, child);
        }
    }

    /// Ends the scope: its claims stop conflicting at once, and every
    /// access still held in it - a store view the caller kept past the run,
    /// a forwarded mount session - refuses its next operation, spawn, or
    /// store view with [`VfsError::ScopeEnded`]. Idempotent, and a no-op
    /// once every access in the scope has dropped.
    pub fn end(&self) {
        if let Some(scope) = self.0.upgrade() {
            scope.close();
        }
    }

    /// Asserts that `access` belongs to this scope handle's scope.
    #[track_caller]
    fn assert_governs(&self, access: &Access) {
        assert!(
            self.0
                .upgrade()
                .is_some_and(|scope| Arc::ptr_eq(&scope, &access.scope)),
            "the access belongs to another scope than this scope handle's"
        );
    }
}

#[cfg(test)]
#[path = "scope_handle-tests.rs"]
mod tests;
