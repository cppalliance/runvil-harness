//! Task admission: the slots a task chain takes at its owner and every
//! enclosing ancestor before it runs, and gives back while it waits.
//!
//! Admission bounds the run: every task chain takes a slot at its owner
//! and at every enclosing ancestor, held until the task ends - except
//! while it, or a `call` chain it is blocked on, is parked on a task wait
//! or an inbox wait, which gives the slot back so other tasks under the
//! same limits can run, such as its descendants while it waits on them -
//! and a chain admits at most its effective limit at once. Each chain's
//! limit is its [`Chain::concurrency`](super::Chain::concurrency). Queue
//! order puts resumptions first, then fresh spawns deepest-first with
//! spawn order breaking ties among equal-depth spawns, so a nested fanout
//! finishes an outer arm's descendants before starting more outer arms. The
//! task's start event fires at admission, when the task first runs, and the
//! messages its owner sent it before then are reported right after it.
//!
//! [`Admission`] owns the admission state and enforces these rules. It
//! reads the chain tree only through [`ChainTree`], a read-only view of
//! the chain arena and the task arena, and writes neither: the scheduler
//! applies each admission it plans - the chain's parked state, the ready
//! queue, the start event, and the messages reported after it.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};
use std::num::NonZeroUsize;

use runvil_types::event::Event;

use crate::lua::Answer;
use crate::{Result, error};

use super::chain_record::{ChainArena, ChainKind, Parked};
use super::tasks::TaskArena;
use super::{ChainIndex, Scheduler};

/// A queued task chain's spawn record, held from spawn until its
/// admission: the chain's own arguments and the spawning section the start
/// event reports. The `var` snapshot is not in the record: it moves out of the
/// yield into the chain's `var` slot at spawn, the start event reports a
/// copy of it at admission, and the chain's first section entry seeds from
/// the slot.
#[derive(Debug)]
pub(super) struct SpawnRecord {
    /// Whether `opts.args` gave the chain its own `args`, so the start event
    /// reports the chain's `args` at admission without duplicating the JSON
    /// payload while queued.
    pub(super) has_own_args: bool,
    /// The spawner's section at spawn, reported as the start event's
    /// section: a task admitted after its spawner moved on still reports
    /// where it was spawned, not where the spawner is now.
    pub(super) section: String,
}

/// One chain an admission pass admitted, for the scheduler to apply.
#[derive(Debug)]
enum Admit {
    /// A chain parked on a task wait or an inbox wait took its slots back:
    /// it resumes with the answer its wake delivered.
    Resumed(ChainIndex),
    /// A queued task chain took its slots for the first time, with the
    /// spawn record its start event reports.
    Started(ChainIndex, SpawnRecord),
}

/// A read-only view of the chain tree, as admission reads it: each chain's
/// kind and limit from the chain arena, and each task chain's owner from
/// its task entry, so nothing mirrors the owner. Built inline from the
/// scheduler's two fields, so admission can be mutated while they're
/// borrowed.
#[derive(Clone, Copy)]
pub(super) struct ChainTree<'a> {
    /// The chain arena.
    pub(super) chains: &'a ChainArena,
    /// The task arena, which records each task chain's owner.
    pub(super) tasks: &'a TaskArena,
}

impl ChainTree<'_> {
    /// What kind of chain `id` is.
    fn kind(&self, id: ChainIndex) -> &ChainKind {
        &self.chains[id].kind
    }

    /// The most tasks `id` may have admitted at once.
    pub(super) fn limit(&self, id: ChainIndex) -> NonZeroUsize {
        self.chains[id].concurrency
    }

    /// The call parent blocked on `id`, when it is a `call` child.
    fn call_parent(&self, id: ChainIndex) -> Option<ChainIndex> {
        self.chains[id].kind.parent()
    }

    /// The chain enclosing `id` in the task tree: its owner, read from its
    /// task entry, for a task chain, its call parent for a call chain, and
    /// `None` for the root walk.
    pub(super) fn enclosing(&self, id: ChainIndex) -> Option<ChainIndex> {
        let chain = &self.chains[id];
        match chain.kind {
            ChainKind::Task => self.tasks.owner_of(&chain.task),
            ChainKind::Call { parent } => Some(parent),
            ChainKind::Root => None,
        }
    }

    /// The chains a slot the task chain `id` holds counts against: its
    /// owner and every enclosing ancestor.
    fn ancestors(&self, id: ChainIndex) -> impl Iterator<Item = ChainIndex> + '_ {
        std::iter::successors(self.enclosing(id), |at| self.enclosing(*at))
    }
}

/// The run's admission state: the chains waiting for slots and the chains
/// holding them.
///
/// Slot counts are computed from the holders, never stored, so no count
/// can drift from them.
#[derive(Debug, Default)]
pub(super) struct Admission {
    /// Chains parked on a task wait or an inbox wait that gave their
    /// admission slots back, waiting to take them again: a task chain, or
    /// a call chain that gave back its nearest holding ancestor's slots.
    /// Each keeps its Lua VM and holds its delivered answer. Admitted ahead
    /// of every fresh spawn.
    resuming: VecDeque<ChainIndex>,
    /// Freshly spawned task chains waiting for admission, in spawn order,
    /// each with its spawn record; admitted after every resuming chain. A
    /// queued spawn holds no Lua VM yet: admission is what starts it.
    spawned: VecDeque<(ChainIndex, SpawnRecord)>,
    /// The task chains holding their admission slots now: from admission
    /// until they end or park on a task wait or an inbox wait. A task
    /// blocked on a `call` child gives them back while that child parks on
    /// either.
    holding: HashSet<ChainIndex>,
    /// Each call chain parked on a task wait or an inbox wait that gave
    /// back its nearest holding ancestor's slots, with that ancestor: the
    /// map of chains that gave slots back, not of the slots, so the chain's
    /// wake takes the ancestor's slots back before the chain continues.
    gave_back: HashMap<ChainIndex, ChainIndex>,
}

impl Admission {
    /// Queues the freshly spawned task chain `id` with its spawn record.
    pub(super) fn enqueue_spawn(&mut self, id: ChainIndex, record: SpawnRecord) {
        self.spawned.push_back((id, record));
    }

    /// Whether `id` is a spawn waiting for its first admission. A task
    /// chain that isn't queued has been admitted, so its start event has
    /// fired and its terminal event may fire too.
    pub(super) fn is_queued(&self, id: ChainIndex) -> bool {
        self.spawned.iter().any(|(queued, _)| *queued == id)
    }

    /// Plans one admission pass over every queued chain that can take a
    /// slot now: resumptions first (a task resumed from a join takes its
    /// slots back ahead of tasks that have not started, so a resume cannot
    /// starve behind a long queue), then fresh spawns deepest-first with
    /// spawn order breaking ties at equal depth so nested fanouts drain
    /// started subtrees before admitting new outer arms. The slots in use
    /// are counted once per pass, and each admission adds its own. Every
    /// admitted chain's slot holder holds its slots from here; the scheduler
    /// applies the rest. This is where both ordering and counting live,
    /// which is what makes an admission count against the next admission in
    /// the same pass.
    ///
    /// # Errors
    /// Returns an `Internal` failure when a resumed chain's slots belong to
    /// no admitted task, or a queued spawn is not a task chain. A failed
    /// pass leaves admission as it found it: both queues, the holders, and
    /// the given-back slots.
    fn plan(&mut self, tree: &ChainTree<'_>) -> Result<Vec<Admit>> {
        if self.resuming.is_empty() && self.spawned.is_empty() {
            return Ok(Vec::new());
        }
        // Phase 1: plan and validate without mutating `self`, so a failure
        // leaves admission untouched without cloning `holding` or `gave_back`.
        let mut used = slots_in_use(&self.holding, tree);
        let mut resumed: Vec<(ChainIndex, ChainIndex)> = Vec::new();
        let mut kept_resuming: VecDeque<ChainIndex> = VecDeque::new();
        for &id in &self.resuming {
            let holder = slot_holder(&self.gave_back, id);
            if !can_admit(&used, tree, holder) {
                kept_resuming.push_back(id);
                continue;
            }
            if !matches!(tree.kind(holder), ChainKind::Task) || self.is_queued(holder) {
                return Err(error::make_internal_error(
                    "a resumed chain's slots belong to an admitted task",
                ));
            }
            count_slot(&mut used, tree, holder);
            resumed.push((id, holder));
        }
        let mut started_order: Vec<usize> = Vec::new();
        if !self.spawned.is_empty() {
            let mut ranked: Vec<(Reverse<usize>, usize)> = self
                .spawned
                .iter()
                .enumerate()
                .map(|(queue_index, (id, _))| (Reverse(tree.ancestors(*id).count()), queue_index))
                .collect();
            ranked.sort_unstable();
            for (_, queue_index) in ranked {
                let id = self.spawned[queue_index].0;
                if !can_admit(&used, tree, id) {
                    continue;
                }
                if !matches!(tree.kind(id), ChainKind::Task) {
                    return Err(error::make_internal_error("a queued chain backs a task"));
                }
                count_slot(&mut used, tree, id);
                started_order.push(queue_index);
            }
        }
        if resumed.is_empty() && started_order.is_empty() {
            return Ok(Vec::new());
        }
        // Phase 2: commit atomically (infallible).
        let mut admitted = Vec::with_capacity(resumed.len() + started_order.len());
        for (id, holder) in resumed {
            self.holding.insert(holder);
            self.gave_back.remove(&id);
            admitted.push(Admit::Resumed(id));
        }
        self.resuming = kept_resuming;
        if !started_order.is_empty() {
            let mut remaining: Vec<Option<(ChainIndex, SpawnRecord)>> =
                std::mem::take(&mut self.spawned)
                    .into_iter()
                    .map(Some)
                    .collect();
            for queue_index in started_order {
                if let Some((id, record)) = remaining[queue_index].take() {
                    self.holding.insert(id);
                    admitted.push(Admit::Started(id, record));
                }
            }
            self.spawned = remaining.into_iter().flatten().collect();
        }
        Ok(admitted)
    }

    /// Parks `id` on a task wait or an inbox wait. An inbox wait gives
    /// admission slots back, and so does a task wait that holds real
    /// tasks, so other tasks under the same limits can run, such as the
    /// chain's descendants while it waits on them; a timer-only wait keeps
    /// them, since nothing it waits for needs a slot, and is the one park
    /// with `waits_on_tasks` unset. A task chain gives back its own. A call
    /// chain holds no slots of its own, so it gives back those of its
    /// nearest holding ancestor through its call parents (the task it runs
    /// inside, blocked on the call) and records which chain gave them. A
    /// call chain in the main walk finds no holding ancestor, and the main
    /// walk holds no slots to give.
    pub(super) fn park(&mut self, id: ChainIndex, tree: &ChainTree<'_>, waits_on_tasks: bool) {
        if !waits_on_tasks {
            return;
        }
        if self.holding.remove(&id) {
            return;
        }
        let mut at = tree.call_parent(id);
        while let Some(ancestor) = at {
            if self.holding.remove(&ancestor) {
                self.gave_back.insert(id, ancestor);
                return;
            }
            at = tree.call_parent(ancestor);
        }
    }

    /// Wakes `id` from a task wait or an inbox wait, and reports whether it
    /// was queued to take its slots back: a task chain that gave its slots
    /// back, and a call chain that gave back its ancestor's, are admitted
    /// again ahead of fresh starts, while the main walk and a chain that
    /// kept its slots (a timer-only wait) resume at once.
    fn wake(&mut self, id: ChainIndex, tree: &ChainTree<'_>) -> bool {
        let requeue = match tree.kind(id) {
            ChainKind::Call { .. } => self.gave_back.contains_key(&id),
            ChainKind::Task => !self.holding.contains(&id),
            ChainKind::Root => false,
        };
        if requeue {
            self.resuming.push_back(id);
        }
        requeue
    }

    /// Reclaims `id`'s admission slots unconditionally for a timer firing or
    /// drop, bypassing [`can_admit`] so a timed waiter under a saturated
    /// concurrency limit can wake, observe the timeout or cancel, and stop
    /// its slow children.
    pub(super) fn reclaim_for_timer(&mut self, id: ChainIndex, tree: &ChainTree<'_>) {
        self.resuming.retain(|queued| *queued != id);
        self.reclaim_slots_for_timer(id, tree);
    }

    /// Removes `id` from `resuming` and reclaims its slots unconditionally
    /// when a timer fires or drops while `id` is `Parked::Queued` between
    /// wait rounds. Returns `true` when `id` was waiting in `resuming`.
    pub(super) fn reclaim_resuming_for_timer(
        &mut self,
        id: ChainIndex,
        tree: &ChainTree<'_>,
    ) -> bool {
        let Some(pos) = self.resuming.iter().position(|queued| *queued == id) else {
            return false;
        };
        self.resuming.remove(pos);
        self.reclaim_slots_for_timer(id, tree);
        true
    }

    /// Restores `id`'s slot holding (or its call-chain ancestor's) without
    /// touching `resuming`.
    fn reclaim_slots_for_timer(&mut self, id: ChainIndex, tree: &ChainTree<'_>) {
        match tree.kind(id) {
            ChainKind::Root => {}
            ChainKind::Task => {
                if !self.is_queued(id) {
                    self.holding.insert(id);
                }
            }
            ChainKind::Call { .. } => {
                if let Some(holder) = self.gave_back.remove(&id) {
                    self.holding.insert(holder);
                }
            }
        }
    }

    /// Releases `id`'s slots at its chain end, so a queued sibling or a
    /// resumption can have them. A chain that holds none, or whose slots
    /// are given back while it is parked, changes nothing.
    pub(super) fn release(&mut self, id: ChainIndex) {
        self.holding.remove(&id);
    }

    /// Drops an aborted chain: it leaves both queues - no admission can
    /// start it, and no wake can requeue it - and the slots it still holds
    /// are released. The chain's own `gave_back` record goes too, since
    /// no resumption will read it.
    pub(super) fn drop_aborted(&mut self, id: ChainIndex) {
        self.resuming.retain(|queued| *queued != id);
        self.spawned.retain(|(queued, _)| *queued != id);
        self.holding.remove(&id);
        self.gave_back.remove(&id);
    }

    /// Drops every queued chain and every held slot: the run's teardown.
    pub(super) fn clear(&mut self) {
        self.resuming.clear();
        self.spawned.clear();
        self.holding.clear();
        self.gave_back.clear();
    }

    /// Marks the task chain `id` holding its slots, so a test can fill a
    /// chain's slots with tasks that never run.
    #[cfg(test)]
    pub(super) fn hold_for_test(&mut self, id: ChainIndex) {
        self.holding.insert(id);
    }
}

/// The chain whose slots `id`'s resumption takes back: the holding
/// ancestor a parked call chain gave back, as `gave_back` records it, or
/// the resumed task itself.
fn slot_holder(gave_back: &HashMap<ChainIndex, ChainIndex>, id: ChainIndex) -> ChainIndex {
    gave_back.get(&id).copied().unwrap_or(id)
}

/// The admission slots in use at each chain, by arena index, counted
/// from the task chains in `holding`: a chain's count is its own
/// children's and, transitively, every descendant's.
fn slots_in_use(holding: &HashSet<ChainIndex>, tree: &ChainTree<'_>) -> Vec<usize> {
    let mut used = vec![0; tree.chains.len()];
    for holder in holding {
        count_slot(&mut used, tree, *holder);
    }
    used
}

/// Counts one slot the task chain `id` holds into `used`, at its owner
/// and every enclosing ancestor.
fn count_slot(used: &mut [usize], tree: &ChainTree<'_>, id: ChainIndex) {
    for ancestor in tree.ancestors(id) {
        used[ancestor.index()] += 1;
    }
}

/// Whether `id` can take its slots with the slots `used`: a free slot at
/// its owner and at every enclosing ancestor, so the task counts against
/// each chain's limit on the way up.
fn can_admit(used: &[usize], tree: &ChainTree<'_>, id: ChainIndex) -> bool {
    tree.ancestors(id)
        .all(|ancestor| used[ancestor.index()] < tree.limit(ancestor).get())
}

impl Scheduler {
    /// Admits every queued task that can take a slot now, applying each
    /// admission [`Admission::plan`] made, in its order.
    ///
    /// # Errors
    /// Returns an `Internal` failure when the plan does, or when a started
    /// task has no entry.
    pub(super) fn admit(&mut self) -> Result<()> {
        let tree = ChainTree {
            chains: &self.chains,
            tasks: &self.tasks,
        };
        for admit in self.admission.plan(&tree)? {
            match admit {
                Admit::Resumed(id) => {
                    self.chains[id].parked = None;
                    self.ready.push_back(id);
                }
                Admit::Started(id, record) => self.admit_chain(id, &record)?,
            }
        }
        Ok(())
    }

    /// Starts one admitted task chain: enqueues it and fires its start
    /// event with the spawn record on its owner's sequence under the spawning
    /// section (the spawn-time capture, so a task admitted after its
    /// spawner moved on still reports where it was spawned). Right after
    /// it, each message the owner sent while the task waited for admission
    /// is reported, oldest first, as an `InboxMessage` on the task's own
    /// sequence under the section it starts at.
    ///
    /// # Errors
    /// Returns an `Internal` failure when its task has no entry: a spawn
    /// registers the entry before it queues the chain.
    fn admit_chain(&mut self, id: ChainIndex, record: &SpawnRecord) -> Result<()> {
        let chain = &mut self.chains[id];
        chain.parked = None;
        let task = chain.task.clone();
        let args = record
            .has_own_args
            .then(|| serde_json::Value::clone(chain.ctx.args()));
        let item = chain.seed.item.clone();
        let index = chain.seed.index;
        let var = (*chain.var).clone();
        let (Some(owner), Some(target)) = (self.tasks.owner_of(&task), self.tasks.target_of(&task))
        else {
            return Err(error::make_internal_error("a task chain has an entry"));
        };
        let target = target.to_owned();
        // The start event fires at admission, on its owner's sequence:
        // the task first runs now, and the payload's seeds are enough to
        // start the same chain again under the same id.
        self.chains[owner]
            .ctx
            .emitter()
            .emit(&record.section, |section, provenance| Event::TaskStarted {
                section,
                provenance,
                task,
                target,
                args,
                item,
                index,
                var,
            });
        let chain = &self.chains[id];
        for text in self.inboxes.queued(&chain.task) {
            chain
                .ctx
                .emitter()
                .emit(chain.section_name(), |section, provenance| {
                    Event::InboxMessage {
                        section,
                        provenance,
                        text: text.to_owned(),
                    }
                });
        }
        self.ready.push_back(id);
        Ok(())
    }

    /// Delivers its answer to a chain parked on a task wait or an inbox
    /// wait: the chain is parked on [`Parked::Queued`] when
    /// [`Admission::wake`] requeues it for its slots, else pushed onto the
    /// ready queue at once.
    ///
    /// # Errors
    /// Returns an `Internal` failure when the chain has no suspended block
    /// to take the answer, or one that already holds an answer.
    pub(super) fn wake_from_wait(&mut self, id: ChainIndex, answer: Result<Answer>) -> Result<()> {
        self.chains[id].deliver(answer)?;
        let tree = ChainTree {
            chains: &self.chains,
            tasks: &self.tasks,
        };
        if self.admission.wake(id, &tree) {
            self.chains[id].parked = Some(Parked::Queued);
        } else {
            self.ready.push_back(id);
        }
        Ok(())
    }
}

/// Delivers a timer firing or drop to `id` immediately, reclaiming its
/// admission slots past [`can_admit`] so a timed wait never deadlocks
/// behind a slow child holding the run's last slot.
///
/// # Errors
/// Returns an `Internal` failure when the chain has no suspended block
/// to take the answer, or one that already holds an answer.
pub(super) fn wake_from_timer(
    scheduler: &mut Scheduler,
    id: ChainIndex,
    answer: Result<Answer>,
) -> Result<()> {
    scheduler.chains[id].deliver(answer)?;
    let tree = ChainTree {
        chains: &scheduler.chains,
        tasks: &scheduler.tasks,
    };
    scheduler.admission.reclaim_for_timer(id, &tree);
    scheduler.ready.push_back(id);
    Ok(())
}

/// Moves `id` out of `Parked::Queued` straight onto `ready` when its
/// internal timer fires or drops between `tasks.join` rounds, bypassing
/// [`can_admit`] so the next round sees the fired or canceled timer.
pub(super) fn wake_queued_for_timer(scheduler: &mut Scheduler, id: ChainIndex) {
    let tree = ChainTree {
        chains: &scheduler.chains,
        tasks: &scheduler.tasks,
    };
    if scheduler.admission.reclaim_resuming_for_timer(id, &tree) {
        scheduler.chains[id].parked = None;
        scheduler.ready.push_back(id);
    }
}

#[cfg(test)]
#[path = "admission-tests.rs"]
mod tests;
