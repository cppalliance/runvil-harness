//! The one Pack over every configured server: its two static tools, the
//! listing `get_dynamic_tools` answers, and the call `call_dynamic_tool`
//! routes to one server's tool.

use std::collections::BTreeMap;
use std::sync::Arc;

use rmcp::model::JsonObject;
use rmcp::service::{Peer, RoleClient};
use runvil_plugin::{
    BoxFuture, Error, ErrorCode, Pack, PackId, ToolCaller, ToolContext, ToolId, ToolInfo,
    ToolOutput, make_tool_error,
};
use serde_json::{Map, Value, json};
use tokio::runtime::Handle;

use crate::server::{self, Ready, Server, State};

/// The listing tool's name under the Pack id.
const GET: &str = "get_dynamic_tools";

/// The calling tool's name under the Pack id.
const CALL: &str = "call_dynamic_tool";

const GET_DESCRIPTION: &str = "List the tools of the configured MCP servers. With no arguments, \
     list each server's namespace, status, and tool names; with namespace, that server's tools \
     and their input schemas; with namespace and toolName, one tool.";

const CALL_DESCRIPTION: &str = "Call a tool of a configured MCP server by namespace and \
     toolName, with arguments as a JSON object that matches the tool's input schema. List the \
     servers' tools first to see it.";

/// One configured server.
#[derive(Debug)]
pub(crate) enum Namespace {
    /// An entry that failed to parse, with the reason. It never connects.
    Refused(String),
    /// A parsed entry's connection.
    Server(Server),
}

/// A namespace's status now, borrowed from its state.
#[derive(Clone, Copy)]
enum Status<'a> {
    Ready(&'a Ready),
    Loading,
    Error(&'a str),
}

impl Namespace {
    /// Runs `f` on the namespace's status now. The server's state stays
    /// borrowed only while `f` runs.
    fn with_status<R>(&self, f: impl FnOnce(Status<'_>) -> R) -> R {
        match self {
            Namespace::Refused(reason) => f(Status::Error(reason)),
            Namespace::Server(server) => match &*server.state() {
                State::Starting => f(Status::Loading),
                State::Ready(ready) => f(Status::Ready(ready)),
                State::Failed(reason) => f(Status::Error(reason)),
            },
        }
    }
}

/// One run's instance: its two tools, every configured server under its
/// name, which every instance shares, and the Host's runtime its calls
/// are spawned on.
#[derive(Debug)]
pub(crate) struct Mcp {
    get: ToolInfo,
    call: ToolInfo,
    namespaces: Arc<BTreeMap<String, Namespace>>,
    runtime: Handle,
}

/// Marks `call_dynamic_tool` output by who called: the section's own script
/// receives it trusted, and every other caller, a model round included,
/// untrusted, because the text comes from the servers.
fn marked(caller: ToolCaller, text: String) -> ToolOutput {
    match caller {
        ToolCaller::Script => ToolOutput::trusted(text),
        _ => ToolOutput::untrusted(text),
    }
}

fn make_invalid_error(text: impl Into<String>) -> Error {
    make_tool_error(ErrorCode::ToolInvalidArguments, text)
}

/// The members of a tool's arguments, which must be a JSON object or
/// `null`.
fn members(args: Value, refusal: &str) -> Result<Map<String, Value>, Error> {
    match args {
        Value::Null => Ok(Map::new()),
        Value::Object(members) => Ok(members),
        _ => Err(make_invalid_error(refusal)),
    }
}

/// The string at `key`, or `None` when it is absent or `null`.
fn string<'a>(members: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>, Error> {
    match members.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(make_invalid_error(format!("`{key}` must be a string"))),
    }
}

/// A non-ready namespace as the listing shows it: its status, and the reason
/// when it is `error`.
fn status_entry(name: &str, status: Status<'_>) -> Value {
    match status {
        Status::Ready(ready) => ready.summary.clone(),
        Status::Loading => json!({ "namespace": name, "status": "loading" }),
        Status::Error(reason) => json!({ "namespace": name, "status": "error", "reason": reason }),
    }
}

impl Mcp {
    /// Makes one MCP Pack instance named `name` over the servers in
    /// `namespaces`, which every instance shares, with its two tools under
    /// `name`. Fails when `name` yields no valid tool ids.
    pub(crate) fn new(
        name: &PackId,
        namespaces: Arc<BTreeMap<String, Namespace>>,
        runtime: Handle,
    ) -> Result<Mcp, Error> {
        let id = |tool: &str| {
            ToolId::parse(&format!("{name}/{tool}")).map_err(|e| {
                make_tool_error(ErrorCode::ToolBackend, "MCP could not name its tools")
                    .with_cause(&e)
            })
        };
        let get = ToolInfo::new(
            id(GET)?,
            GET_DESCRIPTION,
            json!({
                "type": "object",
                "properties": {
                    "namespace": {
                        "type": "string",
                        "description": "One server's namespace, as the listing with no arguments names it."
                    },
                    "toolName": {
                        "type": "string",
                        "description": "One tool's name within the namespace. Requires namespace."
                    }
                }
            }),
        )
        .describes_tools(true);
        let call = ToolInfo::new(
            id(CALL)?,
            CALL_DESCRIPTION,
            json!({
                "type": "object",
                "properties": {
                    "namespace": {
                        "type": "string",
                        "description": "The namespace of the server the tool belongs to."
                    },
                    "toolName": {
                        "type": "string",
                        "description": "The tool's name, exactly as the listing shows it."
                    },
                    "arguments": {
                        "type": "object",
                        "description": "The tool's arguments, matching its input schema. Defaults to {}."
                    }
                },
                "required": ["namespace", "toolName"]
            }),
        );
        Ok(Mcp {
            get,
            call,
            namespaces,
            runtime,
        })
    }

    /// The server under `name`, or an error that says how to list them.
    fn namespace(&self, name: &str) -> Result<&Namespace, Error> {
        self.namespaces.get(name).ok_or_else(|| {
            make_invalid_error(format!(
                "no configured MCP server has the namespace `{name}`; call {} with no arguments \
                 to list the namespaces",
                self.get.id
            ))
        })
    }

    fn make_unknown_tool_error(&self, namespace: &str, tool: &str) -> Error {
        make_invalid_error(format!(
            "the MCP server `{namespace}` has no tool `{tool}`; call {} with namespace \
             `{namespace}` to list its tools",
            self.get.id
        ))
    }

    /// Answers `get_dynamic_tools` as JSON text without cloning or
    /// re-serializing tool schemas on the Harness poll thread.
    fn list(&self, args: Value) -> Result<String, Error> {
        let members = members(
            args,
            "get_dynamic_tools takes a JSON object with the optional strings `namespace` and `toolName`",
        )?;
        match (
            string(&members, "namespace")?,
            string(&members, "toolName")?,
        ) {
            (None, None) => {
                let namespaces: Vec<Value> = self
                    .namespaces
                    .iter()
                    .map(|(name, namespace)| {
                        namespace.with_status(|status| status_entry(name, status))
                    })
                    .collect();
                Ok(json!({ "namespaces": namespaces }).to_string())
            }
            (None, Some(_)) => Err(make_invalid_error(
                "`toolName` names a tool of one server, so it needs `namespace` too",
            )),
            (Some(name), None) => Ok(self.namespace(name)?.with_status(|status| match status {
                Status::Ready(ready) => ready.full_json.clone(),
                other => status_entry(name, other).to_string(),
            })),
            (Some(name), Some(tool)) => self.namespace(name)?.with_status(|status| {
                let Status::Ready(ready) = status else {
                    return Ok(status_entry(name, status).to_string());
                };
                let listed = ready
                    .tools
                    .iter()
                    .find(|listed| listed.name == tool)
                    .ok_or_else(|| self.make_unknown_tool_error(name, tool))?;
                Ok(listed.single_json.clone())
            }),
        }
    }

    /// The peer and tool name a `call_dynamic_tool` goes to, or why it
    /// cannot go out.
    fn target(&self, namespace: &str, tool: &str) -> Result<(Peer<RoleClient>, String), Error> {
        self.namespace(namespace)?.with_status(|status| match status {
            Status::Ready(ready) => ready
                .tools
                .iter()
                .find(|listed| listed.name == tool)
                .map(|listed| (ready.peer.clone(), listed.name.clone()))
                .ok_or_else(|| self.make_unknown_tool_error(namespace, tool)),
            Status::Loading => Err(make_tool_error(
                ErrorCode::ToolOther,
                format!(
                    "the MCP server `{namespace}` is still loading; call {} later to see when it is ready",
                    self.get.id
                ),
            )),
            Status::Error(reason) => Err(make_tool_error(
                ErrorCode::ToolOther,
                format!("the MCP server `{namespace}` is unavailable: {reason}"),
            )),
        })
    }

    /// Performs `call_dynamic_tool` and returns the result's text. Every
    /// argument is checked before anything is sent.
    async fn call_tool(&self, args: Value) -> Result<String, Error> {
        let mut members = members(
            args,
            "call_dynamic_tool takes a JSON object with the strings `namespace` and `toolName` \
             and an optional object `arguments`",
        )?;
        let arguments = match members.remove("arguments") {
            None | Some(Value::Null) => JsonObject::new(),
            Some(Value::Object(arguments)) => arguments,
            Some(_) => {
                return Err(make_invalid_error(
                    "MCP tool arguments must be a JSON object",
                ));
            }
        };
        let (Some(namespace), Some(tool)) = (
            string(&members, "namespace")?,
            string(&members, "toolName")?,
        ) else {
            return Err(make_invalid_error(
                "call_dynamic_tool needs the strings `namespace` and `toolName`",
            ));
        };
        let (peer, name) = self.target(namespace, tool)?;
        server::call(&self.runtime, peer, name, arguments).await
    }
}

impl Pack for Mcp {
    fn tools(&self) -> Vec<ToolInfo> {
        vec![self.get.clone(), self.call.clone()]
    }

    fn call<'a>(
        &'a self,
        cx: ToolContext<'a>,
        args: Value,
    ) -> BoxFuture<'a, Result<ToolOutput, Error>> {
        Box::pin(async move {
            let tool = cx.tool();
            let caller = cx.origin().caller;
            if *tool == self.get.id {
                self.list(args).map(ToolOutput::untrusted)
            } else if *tool == self.call.id {
                self.call_tool(args).await.map(|text| marked(caller, text))
            } else {
                Err(make_tool_error(
                    ErrorCode::ToolOther,
                    format!("MCP has no tool {tool}"),
                ))
            }
        })
    }
}

#[cfg(test)]
#[path = "dynamic-tests.rs"]
mod tests;
