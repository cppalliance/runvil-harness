//! Tests for the Host's Packs and each run's snapshot: `new` makes no
//! Pack, and each snapshot makes its own instance of each Pack the run
//! holds and of no other, a factory's refusal or panic leaving that Pack
//! unavailable to that run alone and never waited on, and a run with no
//! user holding `runvil/user` unavailable; and the snapshot's roster,
//! catalog, preludes, and calls. The pick of each run's Packs and
//! the ready wait over them sit in the `pick` child module, what a run
//! reads of the prompts its prompt links in the `linked` child module,
//! and the snapshot's renders and its routing of a call the catalog lacks
//! in the `render` child module.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use futures_util::FutureExt as _;
use runvil_engine::cancel::CancelHandle;
use runvil_engine::effect::{ToolCallOrigin, ToolCaller};
use runvil_engine::make_tool_error;
use runvil_engine::packs::RosterEntry;
use runvil_engine::vfs::{VfsError, VfsOp, VfsOutcome};
use runvil_engine::{Error, ErrorCode, ErrorFact};
use runvil_engine::{Prompt, Run, RunParams, RunSeed, Step, Timestamp};
use runvil_plugin::{
    BoxFuture, Pack, PackId, PackInfo, PackRegistry, ToolContext, ToolFiles, ToolId, ToolInfo,
    ToolOutput,
};
use serde_json::{Value, json};

use super::{BUILTIN, Builtin, Packs, RunPacks};

#[path = "packs-tests-linked.rs"]
mod linked;
#[path = "packs-tests-pick.rs"]
mod pick;
#[path = "packs-tests-render.rs"]
mod render;

/// Offers the tools its configuration lists and answers each call with
/// its Pack id and the called tool's id. Its `ready` answers as its
/// configuration's `ready` says: `"fails"` fails, `"pends"` never
/// resolves, and anything else is ready at once.
struct Listed {
    name: PackId,
    tools: Vec<ToolInfo>,
    ready: Option<String>,
}

impl Pack for Listed {
    fn tools(&self) -> Vec<ToolInfo> {
        self.tools.clone()
    }

    fn ready(&self) -> BoxFuture<'_, Result<(), Error>> {
        match self.ready.as_deref() {
            Some("fails") => {
                let reason = format!("{} will not be ready", self.name);
                Box::pin(async move { Err(make_tool_error(ErrorCode::ToolOther, reason)) })
            }
            Some("pends") => Box::pin(std::future::pending()),
            _ => Box::pin(async { Ok(()) }),
        }
    }

    fn call<'a>(
        &'a self,
        cx: ToolContext<'a>,
        _args: Value,
    ) -> BoxFuture<'a, Result<ToolOutput, Error>> {
        Box::pin(async move { Ok(ToolOutput::trusted(format!("{}:{}", self.name, cx.tool()))) })
    }
}

/// A fixture's factory: makes a run's instance from the Pack id, and
/// holds what its test handed it, as a Plugin's factory holds what the
/// Host handed the Plugin.
type Factory = Box<dyn Fn(&PackId) -> Result<Arc<dyn Pack>, Error> + Send + Sync>;

/// A [`Listed`] Pack named `name`, from a configuration whose `tools` is
/// a list of `{ id }` tool entries, taking each id as given.
fn new_listed(name: &PackId, config: &Value) -> Arc<dyn Pack> {
    let tools = config["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| listed_tool(entry["id"].as_str().unwrap()))
        .collect();
    Arc::new(Listed {
        name: name.clone(),
        tools,
        ready: config["ready"].as_str().map(str::to_owned),
    })
}

/// The factory of a [`Listed`] Pack made from `config`.
fn listed(config: Value) -> Factory {
    Box::new(move |name: &PackId| -> Result<Arc<dyn Pack>, Error> { Ok(new_listed(name, &config)) })
}

/// The factory of a [`Listed`] Pack made from `config`, which records
/// the Pack id of each instance it makes in `built`, so a test sees
/// which Packs were built.
fn recorded(config: Value, built: Arc<Mutex<Vec<String>>>) -> Factory {
    Box::new(move |name: &PackId| -> Result<Arc<dyn Pack>, Error> {
        built.lock().unwrap().push(name.to_string());
        Ok(new_listed(name, &config))
    })
}

/// The tool `id` as a [`Listed`] Pack lists it.
fn listed_tool(id: &str) -> ToolInfo {
    ToolInfo::new(
        ToolId::parse(id).unwrap(),
        "A listed tool.",
        json!({ "type": "object", "properties": {} }),
    )
}

/// The factory of a [`Listed`] Pack with one `<name>/use` tool, which
/// refuses each run when its test handed it no `backend`.
fn backed(backend: Option<&'static str>) -> Factory {
    Box::new(move |name: &PackId| -> Result<Arc<dyn Pack>, Error> {
        if backend.is_none() {
            return Err(make_tool_error(
                ErrorCode::ToolOther,
                "backed needs a backend, and it was handed none",
            ));
        }
        Ok(new_listed(
            name,
            &json!({ "tools": [tool(&format!("{name}/use"))] }),
        ))
    })
}

/// A Pack with the FQN `fqn`, which [`host`] makes as a [`Listed`] Pack
/// that offers the configured tools.
const fn info(fqn: &'static str) -> PackInfo {
    PackInfo::new(fqn)
}

/// One tool entry of a [`listed`] configuration.
fn tool(id: &str) -> Value {
    json!({ "id": id })
}

/// A [`listed`] configuration offering `ids`.
fn offering(ids: &[&str]) -> Value {
    let tools: Vec<Value> = ids.iter().map(|id| tool(id)).collect();
    json!({ "tools": tools })
}

fn name(text: &str) -> PackId {
    PackId::parse(text).unwrap()
}

/// A Host over a registry holding each of `packs` as a [`Listed`] Pack
/// made from its config.
fn host(packs: &[(PackInfo, Value)]) -> Packs {
    host_with(
        packs
            .iter()
            .map(|(info, config)| (*info, listed(config.clone())))
            .collect(),
    )
}

/// A Host over a registry holding each of `packs` with its factory.
fn host_with(packs: Vec<(PackInfo, Factory)>) -> Packs {
    let mut registry = PackRegistry::new();
    for (info, factory) in packs {
        registry.insert(info, factory).unwrap();
    }
    Packs::new(registry)
}

/// The source of a prompt with the given frontmatter lines after its
/// fixed ones, so the first of them is file line 5.
fn source(frontmatter: &str) -> String {
    format!(
        "---\nname: host-test\ndescription: d\nrunvil: 0\n{frontmatter}---\n\n\
         ## Only\n\nDone.\n"
    )
}

/// A prompt with the given `uses:` and `tools:` frontmatter lines.
fn prompt(frontmatter: &str) -> Prompt {
    let source = source(frontmatter);
    let prompt = Prompt::parse(&|_: &str| Ok(source.clone()), "prompt");
    prompt.unwrap()
}

/// The prompt `prompt` with the frontmatter lines `own`, which lists each
/// of `linked`, a name beside the frontmatter lines of the prompt found
/// under it.
fn linking(own: &str, linked: &[(&str, &str)]) -> Prompt {
    let names: Vec<&str> = linked.iter().map(|(name, _)| *name).collect();
    let main = source(&format!("{own}prompts: [{}]\n", names.join(", ")));
    let sources: BTreeMap<String, String> = linked
        .iter()
        .map(|(name, frontmatter)| ((*name).to_owned(), source(frontmatter)))
        .collect();
    let finder = move |name: &str| -> Result<String, Error> {
        Ok(sources.get(name).unwrap_or(&main).clone())
    };
    Prompt::parse(&finder, "prompt").unwrap()
}

/// Picks `prompt`'s Packs, makes them for a run with no user, applies
/// `failures` as the Packs whose `ready` failed, and takes the run's
/// snapshot without waiting on any `ready`.
fn begin(host: &Packs, mut failures: BTreeMap<&'static str, String>, prompt: &Prompt) -> RunPacks {
    let (mut made, unresolved) = host.make(prompt, false);
    for item in &mut made {
        if let Some(reason) = failures.remove(item.fqn) {
            item.pack = Err(reason);
        }
    }
    RunPacks::snapshot(prompt, made, unresolved)
}

/// The snapshot of a run with no user of `prompt`'s Packs, or `None` when
/// it waits on a Pack's `ready`.
fn snapshot(host: &Packs, prompt: &Prompt) -> Option<RunPacks> {
    host.snapshot(prompt, false, &CancelHandle::new())
        .now_or_never()
        .flatten()
}

/// The ids in `run`'s catalog, in catalog order.
fn snapshot_ids(run: &RunPacks) -> Vec<String> {
    run.catalog
        .tools()
        .iter()
        .map(|tool| tool.id.to_string())
        .collect()
}

/// The ids in a run's catalog, in catalog order.
fn catalog_ids(host: &Packs, prompt: &Prompt) -> Vec<String> {
    snapshot_ids(&begin(host, BTreeMap::new(), prompt))
}

/// The run's usable Pack ids, in id order.
fn usable(host: &Packs, prompt: &Prompt) -> Vec<String> {
    let run = begin(host, BTreeMap::new(), prompt);
    run.roster
        .into_iter()
        .filter(|(_, entry)| matches!(entry, RosterEntry::Usable { .. }))
        .map(|(name, _)| name.to_string())
        .collect()
}

/// The roster entry of a Pack usable from `vendor`.
fn usable_from(vendor: &str) -> RosterEntry {
    RosterEntry::Usable {
        vendor: vendor.to_owned(),
    }
}

/// The roster entry of a Pack unavailable for `reason`.
fn unavailable_for(reason: &str) -> RosterEntry {
    RosterEntry::Unavailable {
        reason: reason.to_owned(),
    }
}

/// The refusal notice the first step of a run of `prompt` over `run`'s
/// roster fails with.
fn refusal(run: &RunPacks, prompt: &Prompt) -> String {
    let ctx = RunParams::new(RunSeed::from_bytes([0; 32]), Timestamp::UNIX_EPOCH)
        .with_packs(run.roster.clone());
    match Run::new(Arc::new(prompt.clone()), "{}", ctx).step() {
        Step::Done {
            result: Err(error), ..
        } => error.located_message(),
        other => panic!("the run's first step refuses it: {other:?}"),
    }
}

#[test]
fn no_builtin_takes_a_reserved_pack_id() {
    for info in BUILTIN {
        let (_, id) = info.fqn.split_once('/').unwrap();
        let id = PackId::parse(id).unwrap();
        assert!(!id.is_reserved(), "{} takes a reserved Pack id", info.fqn);
    }
}

#[test]
fn builtins_offer_no_tools_or_prelude() {
    for info in BUILTIN {
        assert!(info.prelude.is_none(), "{} has a prelude", info.fqn);
        assert!(Builtin.tools().is_empty(), "{} offers tools", info.fqn);
    }
}

#[test]
fn each_builtin_has_a_description() {
    for info in BUILTIN {
        assert!(
            !info.description.is_empty(),
            "a Host listing Packs can say what {} does",
            info.fqn
        );
    }
}

#[test]
fn the_registry_refuses_the_name_and_the_pack_id_of_each_builtin() {
    for info in BUILTIN {
        let (_, id) = info.fqn.split_once('/').unwrap();
        let other_vendor: &'static str = String::leak(format!("acme/{id}"));
        for fqn in [info.fqn, other_vendor] {
            let refusal = PackRegistry::new()
                .insert(
                    PackInfo::new(fqn),
                    |_: &PackId| -> Result<Arc<dyn Pack>, Error> { Ok(Arc::new(Builtin)) },
                )
                .expect_err("the registry refuses a built-in's name and its Pack id");
            assert_eq!(
                refusal.facts.get(&ErrorFact::Reason),
                Some(&json!("pack_id_taken")),
                "{fqn}: {refusal:?}"
            );
        }
    }
}

#[test]
fn the_roster_hands_each_usable_pack_with_the_vendor_of_its_fqn() {
    let host = host(&[
        (info("acme/kit"), offering(&["kit/b"])),
        (info("runvil/web"), offering(&["web/fetch"])),
        (info("acme/poop"), Value::Null),
    ]);
    let run = begin(&host, BTreeMap::new(), &prompt("uses:\n  - acme/kit\n"));
    assert_eq!(
        run.roster,
        BTreeMap::from([
            (name("kit"), usable_from("acme")),
            (name("poop"), usable_from("acme")),
            (name("subagents"), usable_from("runvil")),
            (name("user"), unavailable_for("this run has no user")),
            (name("web"), usable_from("runvil")),
        ]),
        "each usable Pack reports its own vendor, declared or not, and a run with no user \
         cannot use runvil/user"
    );
}

#[test]
fn each_snapshot_makes_each_pack_the_run_holds_once_and_each_run_gets_its_own_instance() {
    let built = Arc::new(Mutex::new(Vec::new()));
    let host = host_with(vec![
        (
            info("acme/kit"),
            recorded(offering(&["kit/a"]), Arc::clone(&built)),
        ),
        (
            info("runvil/web"),
            recorded(offering(&["web/fetch"]), Arc::clone(&built)),
        ),
    ]);
    assert!(
        built.lock().unwrap().is_empty(),
        "installing the Packs makes none of them"
    );
    let plain = prompt("");
    let first = snapshot(&host, &plain).unwrap();
    assert_eq!(
        *built.lock().unwrap(),
        ["kit", "web"],
        "the snapshot makes each installed Pack once, though the prompt declares none"
    );
    let second = snapshot(&host, &plain).unwrap();
    assert_eq!(
        *built.lock().unwrap(),
        ["kit", "web", "kit", "web"],
        "the next run makes them again"
    );
    for id in ["kit", "web"] {
        let mine = first.usable.get(&name(id)).unwrap();
        let theirs = second.usable.get(&name(id)).unwrap();
        assert!(
            !Arc::ptr_eq(mine, theirs),
            "each run gets its own {id} instance"
        );
    }
    assert_eq!(snapshot_ids(&first), ["kit/a", "web/fetch"]);
    let shown = format!("{host:?}");
    for fqn in ["acme/kit", "runvil/subagents", "runvil/user", "runvil/web"] {
        assert!(shown.contains(fqn), "{fqn} is installed: {shown}");
    }
}

#[test]
fn a_pack_whose_id_an_unresolved_entry_names_is_never_made() {
    let built = Arc::new(Mutex::new(Vec::new()));
    let host = host_with(vec![
        (
            info("runvil/kit"),
            recorded(offering(&["kit/a"]), Arc::clone(&built)),
        ),
        (
            info("acme/poop"),
            recorded(offering(&["poop/b"]), Arc::clone(&built)),
        ),
    ]);
    let run = snapshot(&host, &prompt("uses:\n  - acme/kit\n")).unwrap();
    assert_eq!(
        *built.lock().unwrap(),
        ["poop"],
        "the run holds no kit Pack, so runvil/kit is not made, and the undeclared acme/poop is"
    );
    assert_eq!(
        run.roster.get(&name("kit")),
        Some(&unavailable_for("acme/kit is not installed"))
    );
    assert_eq!(
        snapshot_ids(&run),
        ["poop/b"],
        "the catalog holds no tool of the Pack id the roster calls unavailable"
    );
}

#[test]
fn a_refusing_factory_leaves_its_pack_unavailable_to_that_run_only_and_the_next_run_makes_it_again()
{
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&calls);
    let mut registry = PackRegistry::new();
    registry
        .insert(
            info("acme/flaky"),
            move |id: &PackId| -> Result<Arc<dyn Pack>, Error> {
                if counted.fetch_add(1, Ordering::SeqCst) == 0 {
                    return Err(make_tool_error(
                        ErrorCode::ToolOther,
                        "flaky is down for its first run",
                    ));
                }
                Ok(Arc::new(Listed {
                    name: id.clone(),
                    tools: vec![listed_tool("flaky/use")],
                    ready: None,
                }))
            },
        )
        .unwrap();
    let host = Packs::new(registry);
    let declares = prompt("uses:\n  - acme/flaky\n");
    assert!(
        host.check_declared(&declares).is_ok(),
        "no run has made the Pack yet, so the Host refuses nothing at parse"
    );

    let first = snapshot(&host, &declares).unwrap();
    assert_eq!(
        first.roster.get(&name("flaky")),
        Some(&unavailable_for("flaky is down for its first run"))
    );
    let second = snapshot(&host, &declares).unwrap();
    assert_eq!(
        second.roster.get(&name("flaky")),
        Some(&usable_from("acme")),
        "the next run made it again"
    );
    assert_eq!(snapshot_ids(&second), ["flaky/use"]);
    assert_eq!(calls.load(Ordering::SeqCst), 2, "one factory call per run");
}

#[test]
fn a_panicking_factory_leaves_its_pack_unavailable_naming_the_panic() {
    let mut registry = PackRegistry::new();
    registry
        .insert(
            info("acme/brittle"),
            |_id: &PackId| -> Result<Arc<dyn Pack>, Error> { panic!("the brittle factory breaks") },
        )
        .unwrap();
    let host = Packs::new(registry);
    let declares = prompt("uses:\n  - acme/brittle\n");
    let run = snapshot(&host, &declares).unwrap();
    assert_eq!(
        run.roster.get(&name("brittle")),
        Some(&unavailable_for("the Pack's factory panicked"))
    );
    assert_eq!(
        refusal(&run, &declares),
        "the environment cannot satisfy this prompt:\n\
         - brittle is unavailable: the Pack's factory panicked (at prompt:5)"
    );
}

#[test]
fn a_pack_its_factory_refused_never_has_its_ready_polled() {
    let calls = AtomicUsize::new(0);
    let mut registry = PackRegistry::new();
    registry
        .insert(
            info("acme/pending"),
            move |id: &PackId| -> Result<Arc<dyn Pack>, Error> {
                if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                    return Err(make_tool_error(
                        ErrorCode::ToolOther,
                        "pending is down for its first run",
                    ));
                }
                Ok(Arc::new(Listed {
                    name: id.clone(),
                    tools: Vec::new(),
                    ready: Some("pends".to_owned()),
                }))
            },
        )
        .unwrap();
    let host = Packs::new(registry);
    let declares = prompt("uses:\n  - acme/pending\n");

    let run = snapshot(&host, &declares).expect("a Pack its factory refused is never waited on");
    assert_eq!(
        run.roster.get(&name("pending")),
        Some(&unavailable_for("pending is down for its first run"))
    );
    assert!(
        snapshot(&host, &declares).is_none(),
        "the next run makes the Pack and waits on its ready, which never resolves"
    );
}

#[test]
fn a_run_over_a_fresh_registry_holds_a_usable_subagents_pack_with_no_tools() {
    let host = host(&[]);
    assert_eq!(usable(&host, &prompt("")), ["subagents"]);
    assert!(catalog_ids(&host, &prompt("")).is_empty());
}

#[test]
fn a_factory_refusal_is_reported_as_unavailable_with_its_reason() {
    let bare = host_with(vec![(PackInfo::new("acme/backed"), backed(None))]);
    let declares = prompt("uses:\n  - acme/backed\n");
    let run = begin(&bare, BTreeMap::new(), &declares);
    assert_eq!(
        run.roster.get(&name("backed")),
        Some(&unavailable_for(
            "backed needs a backend, and it was handed none"
        ))
    );
    assert_eq!(
        refusal(&run, &declares),
        "the environment cannot satisfy this prompt:\n\
         - backed is unavailable: backed needs a backend, and it was handed none \
         (at prompt:5)",
        "the run names the reason, and never calls the installed Pack missing"
    );

    let served = host_with(vec![(PackInfo::new("acme/backed"), backed(Some("up")))]);
    let run = begin(&served, BTreeMap::new(), &declares);
    assert_eq!(
        run.roster.get(&name("backed")),
        Some(&usable_from("acme")),
        "the factory makes the Pack from the backend it holds"
    );
}

#[test]
fn a_declared_builtin_is_met_over_a_fresh_registry() {
    let host = host(&[]);
    let run = begin(&host, BTreeMap::new(), &prompt("uses:\n  - subagents\n"));
    assert_eq!(
        run.roster.get(&name("subagents")),
        Some(&usable_from("runvil"))
    );
}

#[test]
fn the_builtin_adds_no_catalog_tool_and_no_prelude() {
    let host = host(&[]);
    let declares = prompt("uses:\n  - subagents\n");
    assert!(catalog_ids(&host, &declares).is_empty());
    let run = begin(&host, BTreeMap::new(), &declares);
    assert!(run.preludes.is_empty());
}

#[test]
fn the_roster_lists_the_builtin_stub_as_usable_and_each_pack_that_cannot_serve_with_its_reason() {
    let host = host_with(vec![
        (info("acme/kit"), listed(Value::Null)),
        (info("acme/backed"), backed(None)),
    ]);
    let failures = BTreeMap::from([("acme/kit", "the kit server is down".to_owned())]);
    let run = begin(
        &host,
        failures,
        &prompt("uses:\n  - acme/kit\n  - acme/backed\n"),
    );
    assert_eq!(
        run.roster,
        BTreeMap::from([
            (
                name("backed"),
                unavailable_for("backed needs a backend, and it was handed none"),
            ),
            (name("kit"), unavailable_for("the kit server is down")),
            (name("subagents"), usable_from("runvil")),
            (name("user"), unavailable_for("this run has no user")),
        ]),
        "the undeclared stub with no tools is on the roster, and a failed ready, a factory's \
         refusal, and a run with no user each carry their reason"
    );
}

#[test]
fn only_a_run_with_a_user_holds_runvil_user_usable() {
    let host = host(&[]);
    let roster = |prompt: &Prompt, has_user: bool| {
        let (made, unresolved) = host.make(prompt, has_user);
        RunPacks::snapshot(prompt, made, unresolved).roster
    };
    for prompt in [prompt(""), prompt("uses:\n  - user\n")] {
        assert_eq!(
            roster(&prompt, true).get(&name("user")),
            Some(&usable_from("runvil")),
            "a run with a user holds runvil/user, declared or not"
        );
        assert_eq!(
            roster(&prompt, false).get(&name("user")),
            Some(&unavailable_for("this run has no user")),
            "a run with no user holds it unavailable, declared or not"
        );
    }
    let declares = prompt("uses:\n  - user\n");
    let (made, unresolved) = host.make(&declares, true);
    let run = RunPacks::snapshot(&declares, made, unresolved);
    assert!(
        run.catalog.tools().is_empty() && run.preludes.is_empty(),
        "runvil/user adds no catalog tool and no prelude"
    );
}

#[test]
fn begin_run_drops_a_tool_outside_its_pack_and_a_repeated_id() {
    let host = host(&[(
        info("runvil/kit"),
        offering(&["kit/good", "other/escape", "kit/good"]),
    )]);
    assert_eq!(catalog_ids(&host, &prompt("")), ["kit/good"]);
}

/// A Host holding `runvil/backed`, whose factory offers `backed/use` to
/// each run when it holds `backend` and refuses each run when it holds
/// none.
fn backed_host(backend: Option<&'static str>) -> Packs {
    host_with(vec![(info("runvil/backed"), backed(backend))])
}

#[test]
fn a_pack_whose_factory_refuses_the_run_offers_it_no_tools() {
    assert!(catalog_ids(&backed_host(None), &prompt("")).is_empty());

    assert_eq!(
        catalog_ids(&backed_host(Some("up")), &prompt("")),
        ["backed/use"]
    );
}

#[test]
fn an_undeclared_packs_tools_reach_the_catalog_but_its_prelude_does_not() {
    let declared = info("runvil/declared").prelude("declared = {}\n");
    let extra = info("runvil/extra").prelude("extra = {}\n");
    let other = info("acme/other").prelude("other = {}\n");
    let host = host(&[
        (declared, offering(&["declared/a"])),
        (extra, offering(&["extra/b"])),
        (other, offering(&["other/c"])),
    ]);
    let prompt = prompt("uses:\n  - declared\n");
    assert_eq!(
        catalog_ids(&host, &prompt),
        ["declared/a", "extra/b", "other/c"],
        "the catalog holds the tools of each undeclared Pack, whatever its vendor"
    );
    let run = begin(&host, BTreeMap::new(), &prompt);
    let preludes: Vec<String> = run
        .preludes
        .iter()
        .map(|prelude| prelude.pack().to_string())
        .collect();
    assert_eq!(preludes, ["declared"]);
}

#[test]
fn preludes_follow_the_prompts_declaration_order_and_carry_the_pack_id() {
    let with_prelude = |fqn: &'static str| (info(fqn).prelude("local pack = ...\n"), Value::Null);
    let host = host(&[
        with_prelude("runvil/first"),
        with_prelude("acme/second"),
        with_prelude("runvil/third"),
    ]);
    let prompt = prompt("uses:\n  - third\n  - acme/second\n  - first\n");
    let run = begin(&host, BTreeMap::new(), &prompt);
    let order: Vec<String> = run
        .preludes
        .iter()
        .map(|prelude| prelude.pack().to_string())
        .collect();
    assert_eq!(order, ["third", "second", "first"]);
}

/// The files of a call whose tool asks for no file operation.
struct NoFiles;

impl ToolFiles for NoFiles {
    fn request(&self, op: VfsOp) -> BoxFuture<'_, Result<VfsOutcome, VfsError>> {
        unreachable!("no tool of this call asks for a file operation: {op:?}")
    }
}

/// Files that note each operation asked of them and answer it at once
/// with `true`.
#[derive(Default)]
struct NotedFiles {
    asked: Mutex<Vec<VfsOp>>,
}

impl ToolFiles for NotedFiles {
    fn request(&self, op: VfsOp) -> BoxFuture<'_, Result<VfsOutcome, VfsError>> {
        self.asked.lock().unwrap().push(op);
        Box::pin(async { Ok(VfsOutcome::Bool(true)) })
    }
}

/// Asks its call's files whether `/probe` exists and answers with what
/// they said.
struct Asks;

impl Pack for Asks {
    fn tools(&self) -> Vec<ToolInfo> {
        vec![listed_tool("asks/probe")]
    }

    fn call<'a>(
        &'a self,
        cx: ToolContext<'a>,
        _args: Value,
    ) -> BoxFuture<'a, Result<ToolOutput, Error>> {
        Box::pin(async move {
            let probe = VfsOp::Exists {
                path: "/probe".to_owned(),
            };
            let outcome = cx.files().request(probe).await;
            Ok(ToolOutput::trusted(format!("{outcome:?}")))
        })
    }
}

/// The factory of an [`Asks`] Pack.
fn asks() -> Factory {
    Box::new(|_name: &PackId| -> Result<Arc<dyn Pack>, Error> { Ok(Arc::new(Asks)) })
}

/// Calls `tool` through `run` from a script, lending the call no files
/// to ask, and returns its result.
async fn call(run: &RunPacks, tool: &str) -> Result<ToolOutput, Error> {
    call_with(run, tool, Arc::new(NoFiles)).await
}

/// Calls `tool` through `run` from a script, lending the call `files`,
/// and returns its result.
async fn call_with(
    run: &RunPacks,
    tool: &str,
    files: Arc<dyn ToolFiles>,
) -> Result<ToolOutput, Error> {
    let origin = ToolCallOrigin::new("Only", ToolCaller::Script);
    let tool = ToolId::parse(tool).unwrap();
    run.call(tool, "alias".to_owned(), origin, json!({}), files)
        .await
}

#[tokio::test]
async fn a_call_is_lent_the_files_the_caller_gave_for_it() {
    let host = host_with(vec![(info("runvil/asks"), asks())]);
    let run = begin(&host, BTreeMap::new(), &prompt(""));
    let files = Arc::new(NotedFiles::default());

    let output = call_with(&run, "asks/probe", Arc::clone(&files) as _)
        .await
        .expect("the call answers");

    assert_eq!(
        output.text(),
        "Ok(Bool(true))",
        "the tool got the files' answer"
    );
    assert_eq!(
        *files.asked.lock().unwrap(),
        [VfsOp::Exists {
            path: "/probe".to_owned(),
        }],
        "the tool's request reached the files of its own call"
    );
}

#[tokio::test]
async fn a_call_goes_to_the_pack_its_tool_ids_first_segment_names() {
    let host = host(&[
        (info("runvil/one"), offering(&["one/echo"])),
        (info("runvil/two"), offering(&["two/echo"])),
    ]);
    let run = begin(&host, BTreeMap::new(), &prompt(""));

    let answer = |result: Result<ToolOutput, Error>| result.unwrap().text().to_owned();
    assert_eq!(answer(call(&run, "one/echo").await), "one:one/echo");
    assert_eq!(answer(call(&run, "two/echo").await), "two:two/echo");
    let error = call(&run, "three/echo")
        .await
        .expect_err("no Pack of the run has the id three");
    assert!(error.to_string().contains("three/echo"), "{error}");
}

#[tokio::test]
async fn a_call_to_a_pack_the_run_cannot_use_fails_naming_the_tool() {
    let host = backed_host(None);
    let run = begin(&host, BTreeMap::new(), &prompt(""));
    let error = call(&run, "backed/use")
        .await
        .expect_err("the Pack's factory refused the run");
    assert_eq!(
        error.code,
        ErrorCode::Internal,
        "calling a tool of an unusable Pack is an Internal error, got: {error:?}"
    );
    assert!(error.to_string().contains("backed/use"), "{error}");
}

/// A Pack whose `tools` or `ready` panics, so a test can prove the Harness
/// contains a panicking Pack method the way it contains a panicking
/// factory.
struct Panicking {
    /// Which method panics: `"tools"`, `"ready"` when `ready` is called,
    /// or `"ready-polled"` when the future `ready` returned is polled.
    method: &'static str,
}

impl Pack for Panicking {
    fn tools(&self) -> Vec<ToolInfo> {
        assert_ne!(self.method, "tools", "the tools method breaks");
        Vec::new()
    }

    fn ready(&self) -> BoxFuture<'_, Result<(), Error>> {
        if self.method == "ready-polled" {
            // A panic while the future is polled, after `ready` returned it.
            return Box::pin(async { panic!("the ready future breaks") });
        }
        assert_ne!(self.method, "ready", "the ready method breaks");
        Box::pin(async { Ok(()) })
    }

    fn call<'a>(
        &'a self,
        _cx: ToolContext<'a>,
        _args: Value,
    ) -> BoxFuture<'a, Result<ToolOutput, Error>> {
        Box::pin(async move { Ok(ToolOutput::trusted("unused")) })
    }
}

#[test]
fn a_panicking_tools_leaves_its_pack_unavailable_rather_than_unwinding() {
    let mut registry = PackRegistry::new();
    registry
        .insert(info("acme/broken"), {
            |_id: &PackId| -> Result<Arc<dyn Pack>, Error> {
                Ok(Arc::new(Panicking { method: "tools" }))
            }
        })
        .unwrap();
    let host = Packs::new(registry);
    let declares = prompt("uses:\n  - acme/broken\n");
    // The snapshot must return, with the Pack unavailable, rather than
    // unwinding out of the run's setup future.
    let run = snapshot(&host, &declares).expect("the snapshot returns");
    assert_eq!(
        run.roster.get(&name("broken")),
        Some(&unavailable_for("the Pack panicked in tools")),
        "the panicking Pack is unavailable for its own reason"
    );
}

#[test]
fn a_panicking_ready_leaves_its_pack_unavailable_rather_than_unwinding() {
    for method in ["ready", "ready-polled"] {
        let mut registry = PackRegistry::new();
        registry
            .insert(info("acme/broken"), {
                move |_id: &PackId| -> Result<Arc<dyn Pack>, Error> {
                    Ok(Arc::new(Panicking { method }))
                }
            })
            .unwrap();
        let host = Packs::new(registry);
        let declares = prompt("uses:\n  - acme/broken\n");
        let run = snapshot(&host, &declares).expect("the snapshot returns");
        assert_eq!(
            run.roster.get(&name("broken")),
            Some(&unavailable_for("the Pack panicked in ready")),
            "{method}: the panicking Pack is unavailable for its own reason"
        );
    }
}
