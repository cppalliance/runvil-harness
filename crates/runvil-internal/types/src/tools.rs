//! The runtime-agnostic Runvil tool vocabulary.
//!
//! Performing a tool call is the Harness's job. The Engine binds and
//! advertises tools as data and issues each call as an effect naming the
//! tool's stable identity ([`ToolId`]), whatever name the model saw the
//! tool under.
//!
//! This module holds vocabulary only: the implementation-free
//! [`ToolInfo`] and the caller-supplied [`ToolCatalog`] of `ToolInfo` values,
//! trusted output ([`ToolOutput`], [`OutputTrust`]), [`make_tool_error`],
//! which builds the `Error` a failed call returns, and a call's
//! [`ToolCallOrigin`]. The implementation
//! trait behind a tool info (`Pack`) is the Plugin contract's, in
//! `runvil-plugin`, which the `plugin-*` crates implement; the prompt
//! parser and the executor sit in their own crates and depend on
//! `runvil-types`.

use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::names::{GlobalName, make_invalid_id_error};
use crate::packs::PackId;

/// Identifies a tool by its Pack's local name and the Pack's own segments.
///
/// A tool id is a [`GlobalName`] of two or more segments, such as
/// `web/fetch`. The first segment is a Pack's id, or `adhoc` or `dynamic` for
/// a tool the Engine holds, which are the reserved Pack ids no Pack may
/// take. The last segment is the tool's own name. For example, `web/fetch`
/// comes from `web`.
///
/// The tool id stays its identity under whatever wire name a model request
/// uses for it. A model calls a tool by its wire name, which the Pack or a
/// render sets and which otherwise comes from the id, and a call under any
/// wire name reaches the tool this id names.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub struct ToolId(GlobalName);

impl ToolId {
    /// Parses a tool id of two or more segments (`pack/name`).
    ///
    /// # Errors
    /// Returns an [`InvalidValue`](crate::error::ErrorCode::InvalidValue)
    /// error when the id has fewer than two segments, is empty or has an
    /// empty segment, a segment contains a control byte, or a segment
    /// contains any other character outside the set of lowercase ASCII
    /// letters, digits, `-`, `_`, and `.`.
    pub fn parse(id: &str) -> Result<ToolId, Error> {
        let invalid =
            |reason: &str| make_invalid_id_error(format!("invalid tool id: {reason}"), id);
        let name = GlobalName::validate(id).map_err(invalid)?;
        if name.segments().len() < 2 {
            return Err(invalid(
                "a tool id has two or more segments, its Pack's name first, such as `web/fetch`",
            ));
        }
        Ok(ToolId(name))
    }

    /// Returns the tool's name: the last segment, such as `fetch` in
    /// `web/fetch`.
    #[must_use]
    pub fn name(&self) -> &str {
        let segments = self.0.segments();
        &segments[segments.len() - 1]
    }

    /// Returns the id of the Pack that contributed this tool, or the
    /// `adhoc` or `dynamic` id of a tool the Engine holds.
    ///
    /// It is the tool id's first segment, validated when the tool id was
    /// parsed. This method reuses that validation and builds the
    /// [`PackId`] directly.
    #[must_use]
    pub fn pack(&self) -> PackId {
        PackId::from_segment(&self.0.segments()[0])
    }
}

impl PackId {
    /// Returns whether `tool` belongs to this Pack.
    ///
    /// A tool belongs to a Pack when the tool id's first segment is the
    /// Pack's id, so `web/fetch` belongs to `web`. Every tool a Pack
    /// contributes belongs to it. The caller must check this when it
    /// assembles the run's catalog.
    #[must_use]
    pub fn contains(&self, tool: &ToolId) -> bool {
        tool.0.segments()[0] == *self.0
    }
}

impl FromStr for ToolId {
    type Err = Error;

    fn from_str(id: &str) -> Result<ToolId, Error> {
        ToolId::parse(id)
    }
}

impl fmt::Display for ToolId {
    /// Formats the id in its canonical slash-separated form, such as
    /// `web/fetch`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Serialize for ToolId {
    /// Serializes the id as a single slash-separated string.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ToolId {
    /// Deserializes the id from its slash-separated string.
    ///
    /// The string is validated with the same rules as `ToolId::parse`. An
    /// invalid string is a deserialization error.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <String as Deserialize>::deserialize(deserializer)?;
        ToolId::parse(&text).map_err(serde::de::Error::custom)
    }
}

/// A tool described as data.
///
/// A `ToolInfo` holds the tool's stable id, the name the model calls it by
/// when one is set, the description the model reads, its parameter schema,
/// whether its output is structured, whether a stop leaves its calls
/// running, whether its output lists tools, whether only a model may
/// call it, and whether it changes files.
///
/// The caller collects the `ToolInfo` values of every Pack it can serve
/// into a `ToolCatalog`. The implementations stay with
/// the caller, keyed by [`ToolId`]. Every catalog tool is available to the
/// prompt's Lua, which calls one by id unless the tool is model-only, and a
/// section offers one to its
/// model with `tools.offer`. The Engine issues each tool call as an effect
/// that names the tool's id. The caller resolves that id to the
/// implementation.
///
/// A catalog tool's wire name, the name the model calls it by, is its
/// `wire_name` when set, which a Pack may set in `Pack::tools()` as well as
/// in a render (`Pack::render`), or else its id with `/` and `.` turned
/// into `_`, such as `web_fetch` for `web/fetch`. A catalog tool's
/// `wire_name` stays its wire name wherever a render passes it through. A
/// tool that appears only in a render's answer is model-only, which Lua
/// cannot see or call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the five flags are independent: each answers a different question about one tool, so no state machine or enum expresses them"
)]
pub struct ToolInfo {
    /// The tool's stable identity. The catalog uses it as the key.
    pub id: ToolId,
    /// The name the model calls the tool by, or `None` for the default
    /// derived from the id. A `None` is left out when serializing and
    /// reads back as `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wire_name: Option<String>,
    /// The one-sentence description the model reads.
    pub description: String,
    /// The JSON-Schema `object` the tool's arguments must match.
    pub parameters_schema: Value,
    /// Whether the tool's output text is a single JSON value. When it is, a
    /// script that calls the tool receives the output as data. Otherwise the
    /// script receives it as a string.
    pub structured_output: bool,
    /// Whether a stop leaves the tool's calls in flight. A stop cancels
    /// every other call in flight and lets the run go on; the run's end
    /// and the early end of the task that made the call still end this
    /// one. A tool whose calls must outlast a stop sets it. Since a stop
    /// cannot cut such a call short, a message to the calling chain waits
    /// for it to finish.
    pub survives_stop: bool,
    /// Whether the tool's output lists tools, such as the tools of the
    /// servers a Pack reaches. A script that calls such a tool receives
    /// its untrusted output as plain text, so the script can read the
    /// listing, while a model's call still receives the untrusted
    /// envelope.
    pub describes_tools: bool,
    /// Whether only a model may call the tool, so a script's `tools.call`
    /// refuses it.
    ///
    /// A Pack sets it for a catalog tool whose calls a script has no
    /// business making. The tool stays in the catalog, so Lua names it and
    /// a section offers it with `tools.offer`; only the call is refused.
    ///
    /// It is not the way to show a model other parameters than the
    /// catalog's. A render cannot give a catalog tool other parameters, so
    /// the arguments of a call to it always fit the schema the catalog
    /// lists. A tool with other parameters is a tool only the model sees,
    /// which a render lists under a name of its own.
    pub model_only_call: bool,
    /// Whether a call to the tool changes files.
    ///
    /// The calls one model reply asks for run together, except a call to
    /// a tool that sets this: the Engine issues it once every call the
    /// reply lists before it has its answer, and issues the calls listed
    /// after it once it has its own. So the changes of one reply apply
    /// one at a time, in the order the model listed them, and a call
    /// listed before a change never sees it. A tool that only reads
    /// files leaves the flag clear.
    pub changes_files: bool,
}

impl ToolInfo {
    /// Builds a `ToolInfo` under the default wire name, with plain-text
    /// output that a stop reaches and that lists no tools, for a tool
    /// that a script may call and that changes no file.
    #[must_use]
    pub fn new(id: ToolId, description: impl Into<String>, parameters_schema: Value) -> ToolInfo {
        ToolInfo {
            id,
            wire_name: None,
            description: description.into(),
            parameters_schema,
            structured_output: false,
            survives_stop: false,
            describes_tools: false,
            model_only_call: false,
            changes_files: false,
        }
    }

    /// Sets the name the model calls the tool by.
    #[must_use]
    pub fn wire_name(mut self, wire_name: impl Into<String>) -> ToolInfo {
        self.wire_name = Some(wire_name.into());
        self
    }

    /// Sets whether the tool's output is structured JSON (`true`) or plain
    /// text (`false`).
    #[must_use]
    pub fn structured(mut self, structured: bool) -> ToolInfo {
        self.structured_output = structured;
        self
    }

    /// Sets whether a stop leaves the tool's calls in flight (`true`) or
    /// drops them (`false`).
    #[must_use]
    pub fn survives_stop(mut self, survives: bool) -> ToolInfo {
        self.survives_stop = survives;
        self
    }

    /// Sets whether the tool's output lists tools (`true`) or not
    /// (`false`).
    #[must_use]
    pub fn describes_tools(mut self, describes: bool) -> ToolInfo {
        self.describes_tools = describes;
        self
    }

    /// Sets whether only a model may call the tool (`true`), so a script's
    /// `tools.call` refuses it, or a script may call it too (`false`).
    #[must_use]
    pub fn model_only_call(mut self, model_only: bool) -> ToolInfo {
        self.model_only_call = model_only;
        self
    }

    /// Sets whether a call to the tool changes files (`true`), so the
    /// calls of one model reply run it alone and in the listed order, or
    /// changes none (`false`).
    #[must_use]
    pub fn changes_files(mut self, changes: bool) -> ToolInfo {
        self.changes_files = changes;
        self
    }
}

/// A catalog of the tools a run may offer, given as `ToolInfo` values.
///
/// The caller builds the catalog from every Pack it can serve, declared
/// by the prompt or not, and keeps the tool implementations itself. The
/// catalog lists the tools of those Packs: the prompt's Lua calls one by
/// its [`ToolId`] unless the tool sets `model_only_call`, and a section
/// offers one to its model with `tools.offer`.
///
/// A run also uses tools outside the catalog: a section's adhoc tools, the
/// Engine's two discovery tools, and the model-only tools a Pack's render
/// adds.
///
/// Every tool in a catalog has a unique [`ToolId`]. Construction checks it,
/// and the [`get`](Self::get) lookup relies on that check.
///
/// Cloning is cheap, because all clones share one reference-counted list of
/// `ToolInfo` values.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ToolCatalog {
    tools: Arc<[ToolInfo]>,
}

impl fmt::Debug for ToolCatalog {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct Ids<'a>(&'a [ToolInfo]);
        impl fmt::Debug for Ids<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_list()
                    .entries(self.0.iter().map(|tool| &tool.id))
                    .finish()
            }
        }
        formatter
            .debug_struct("ToolCatalog")
            .field("ids", &Ids(&self.tools))
            .finish()
    }
}

impl ToolCatalog {
    /// Builds a catalog from `ToolInfo` values, keeping the order they are
    /// given in.
    ///
    /// This is the only place the catalog checks identities.
    ///
    /// # Errors
    /// Returns an [`InvalidValue`](crate::error::ErrorCode::InvalidValue)
    /// error if two `ToolInfo` values share a [`ToolId`].
    pub fn new(tools: impl IntoIterator<Item = ToolInfo>) -> Result<Self, Error> {
        let tools: Vec<ToolInfo> = tools.into_iter().collect();
        let mut seen = std::collections::BTreeSet::new();
        for tool in &tools {
            if !seen.insert(&tool.id) {
                let id = tool.id.to_string();
                return Err(make_invalid_id_error(
                    format!("duplicate tool identity `{id}` in the tool catalog"),
                    &id,
                ));
            }
        }
        Ok(Self {
            tools: Arc::from(tools),
        })
    }

    /// Returns the tool info for `id`, if one is in the catalog.
    ///
    /// The lookup scans the `ToolInfo` values one by one.
    #[must_use]
    pub fn get(&self, id: &ToolId) -> Option<&ToolInfo> {
        self.tools.iter().find(|tool| tool.id == *id)
    }

    /// Returns the catalog's `ToolInfo` values in supplied order.
    #[must_use]
    pub fn tools(&self) -> &[ToolInfo] {
        &self.tools
    }
}

/// Whether a tool's output is trusted or must be treated as untrusted data.
///
/// Every [`ToolOutput`] carries a trust level, so it cannot be forgotten. An
/// [`OutputTrust::Untrusted`] result is nonce-wrapped before it can reach
/// model input. A run log records the level as `trusted` or `untrusted`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum OutputTrust {
    /// The output was produced by trusted, first-party code.
    Trusted,
    /// The output contains external data that an attacker could influence.
    Untrusted,
}

/// Holds the text a successful tool call returns, with its trust level.
///
/// Build one with [`ToolOutput::trusted`] or [`ToolOutput::untrusted`]. The
/// trust level travels with the text, so code that handles the output reads
/// the level from the output itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ToolOutput {
    text: String,
    trust: OutputTrust,
}

impl ToolOutput {
    /// Builds a trusted output whose text is added to model input verbatim.
    #[must_use]
    pub fn trusted(text: impl Into<String>) -> ToolOutput {
        ToolOutput {
            text: text.into(),
            trust: OutputTrust::Trusted,
        }
    }

    /// Builds an untrusted output that is nonce-wrapped before reaching a model.
    #[must_use]
    pub fn untrusted(text: impl Into<String>) -> ToolOutput {
        ToolOutput {
            text: text.into(),
            trust: OutputTrust::Untrusted,
        }
    }

    /// Borrows the output text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns whether the output is trusted or untrusted.
    #[must_use]
    pub fn trust(&self) -> OutputTrust {
        self.trust
    }
}

/// Builds a tool call's failure: `code` is one of the tool codes, such as
/// [`ToolInvalidArguments`](ErrorCode::ToolInvalidArguments), and `text` is
/// both the message and the prose the model reads, so it must be safe to
/// show the model. A cause goes in the message only, through
/// [`Error::with_cause`].
#[must_use]
pub fn make_tool_error(code: ErrorCode, text: impl Into<String>) -> Error {
    let text = text.into();
    Error::new(code, text.clone(), text)
}

/// Records who made one tool call and where.
///
/// It names the section whose Lua was running and the entry of that
/// section that made the call, and whether the section's
/// script or a model round asked for the call, with that round's model. A
/// log uses it to attribute the call. The application can use it to
/// apply different policy to the same tool depending on who called it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ToolCallOrigin {
    /// The name of the section that made the call.
    pub section: String,
    /// Which kind of code asked for the call.
    pub caller: ToolCaller,
    /// The section entry that made the call: the value its Lua reads as
    /// `sys.id`, which differs between two entries of one section. An
    /// origin serialized without the field reads as `None`, and a `None` is
    /// left out when serializing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    /// The name of the model whose round requested the call, without the
    /// server namespace its id also holds; `None` for a script call. It
    /// serializes as `entry` does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

impl ToolCallOrigin {
    /// The origin of a call made by `caller` in the section named
    /// `section`, naming no entry and no model.
    #[must_use]
    pub fn new(section: impl Into<String>, caller: ToolCaller) -> ToolCallOrigin {
        ToolCallOrigin {
            section: section.into(),
            caller,
            entry: None,
            model: None,
        }
    }

    /// Names `entry` as the section entry that made the call.
    #[must_use]
    pub fn with_entry(mut self, entry: impl Into<String>) -> ToolCallOrigin {
        self.entry = Some(entry.into());
        self
    }

    /// Names `model` as the model whose round requested the call.
    #[must_use]
    pub fn with_model(mut self, model: impl Into<String>) -> ToolCallOrigin {
        self.model = Some(model.into());
        self
    }
}

/// Which kind of code asked for one tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ToolCaller {
    /// The section's own Lua called the tool through `tools.call`.
    Script,
    /// A model round requested the call.
    Model,
}

#[cfg(test)]
#[path = "tools-tests.rs"]
mod tests;
