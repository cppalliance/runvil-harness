//! One configured server: its state, the tools it listed, and the calls
//! that go to it.

use std::fmt::Write as _;
use std::sync::Arc;
use std::time::Duration;

use rmcp::ServiceError;
use rmcp::model::{
    CallToolRequest, CallToolRequestParams, CancelledNotificationParam, ClientRequest, JsonObject,
    RequestId, Tool,
};
use rmcp::service::{Peer, PeerRequestOptions, RoleClient};
use runvil_plugin::{Error, ErrorCode, make_tool_error};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::result;

/// How long a call may take before it fails as a transport error.
pub(crate) const CALL_DEADLINE: Duration = Duration::from_mins(5);

/// Maximum serialized size in bytes of one server's full tool listing.
pub(crate) const MAX_CATALOG_BYTES: usize = 2 * 1024 * 1024;

/// Where a server is. It leaves `Starting` when the first attempt settles
/// and never returns to it. A `Failed` server moves to `Ready` when a later
/// attempt succeeds, and a `Ready` one stays `Ready`.
#[derive(Debug)]
pub(crate) enum State {
    Starting,
    Ready(Ready),
    Failed(String),
}

/// A connected server: the peer calls go through, the tools it listed, and
/// pre-serialized listing views built off the Harness effect loop.
#[derive(Debug)]
pub(crate) struct Ready {
    pub(crate) peer: Peer<RoleClient>,
    pub(crate) tools: Vec<Listed>,
    /// Pre-serialized JSON for `get_dynamic_tools(namespace)`.
    pub(crate) full_json: String,
    /// Pre-built summary entry (without schemas) for `get_dynamic_tools()`.
    pub(crate) summary: Value,
}

/// One tool the server listed.
#[derive(Debug)]
pub(crate) struct Listed {
    /// The name the server lists the tool under, which a call sends.
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) input_schema: Arc<JsonObject>,
    /// Pre-serialized JSON for `get_dynamic_tools(namespace, toolName)`.
    pub(crate) single_json: String,
}

/// Serializes a string or schema object as compact JSON.
fn json_str(text: &str) -> Result<String, String> {
    serde_json::to_string(text)
        .map_err(|_| "the MCP server's tool catalog could not be serialized".to_owned())
}

fn json_object(object: &JsonObject) -> Result<String, String> {
    serde_json::to_string(object)
        .map_err(|_| "the MCP server's tool catalog could not be serialized".to_owned())
}

/// Keeps every tool the server listed, under the name it listed. A tool's
/// description is its `description`, else its `title`, else its name.
pub(crate) fn catalog(tools: Vec<Tool>) -> Vec<Listed> {
    tools
        .into_iter()
        .map(|tool| {
            let name = tool.name.to_string();
            let description = tool
                .description
                .as_deref()
                .or(tool.title.as_deref())
                .unwrap_or(&name)
                .to_owned();
            Listed {
                description,
                input_schema: tool.input_schema,
                name,
                single_json: String::new(),
            }
        })
        .collect()
}

/// Builds a [`Ready`] snapshot on the background connection task, checking
/// [`MAX_CATALOG_BYTES`] and pre-serializing every listing view so
/// `Mcp::list` never clones or serializes tool schemas on the Harness poll
/// thread.
pub(crate) fn build_ready(
    namespace: &str,
    peer: Peer<RoleClient>,
    mut tools: Vec<Listed>,
) -> Result<Ready, String> {
    let ns_json = json_str(namespace)?;
    let mut full_json = String::new();
    let _ = write!(
        full_json,
        r#"{{"namespace":{ns_json},"status":"ready","tools":["#
    );
    let mut summary_tools = Vec::with_capacity(tools.len());

    for (index, tool) in tools.iter_mut().enumerate() {
        let name_json = json_str(&tool.name)?;
        let desc_json = json_str(&tool.description)?;
        let schema_json = json_object(&tool.input_schema)?;

        if index > 0 {
            full_json.push(',');
        }
        let _ = write!(
            full_json,
            r#"{{"description":{desc_json},"inputSchema":{schema_json},"tool":{name_json}}}"#
        );
        if full_json.len() + 2 > MAX_CATALOG_BYTES {
            return Err(format!(
                "the MCP server's tool catalog exceeded the {MAX_CATALOG_BYTES}-byte size limit"
            ));
        }

        tool.single_json = format!(
            r#"{{"description":{desc_json},"inputSchema":{schema_json},"namespace":{ns_json},"tool":{name_json}}}"#
        );
        summary_tools.push(json!({
            "description": tool.description,
            "tool": tool.name,
        }));
    }
    full_json.push_str("]}");

    let summary = json!({
        "namespace": namespace,
        "status": "ready",
        "tools": summary_tools,
    });
    Ok(Ready {
        peer,
        tools,
        full_json,
        summary,
    })
}

/// A server's connection: a watch on the connection task's state, and the
/// task.
#[derive(Debug)]
pub(crate) struct Server {
    state: watch::Receiver<State>,
    connection: JoinHandle<()>,
}

impl Server {
    pub(crate) fn new(state: watch::Receiver<State>, connection: JoinHandle<()>) -> Server {
        Server { state, connection }
    }

    /// The server's state now. The borrow holds the connection task's
    /// next publish back, so it is dropped before any await.
    pub(crate) fn state(&self) -> watch::Ref<'_, State> {
        self.state.borrow()
    }
}

impl Drop for Server {
    /// Aborts the connection task, which drops the running service and so
    /// ends the HTTP session.
    fn drop(&mut self) {
        self.connection.abort();
    }
}

/// A spawned call, aborted when the call awaiting it is dropped.
struct AbortOnDrop(JoinHandle<Result<String, Error>>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Tells the server to drop a request when the task holding it is aborted or
/// hits its outer deadline, spawning the cancel notification in the
/// background so a stalled control queue cannot delay timeout return.
struct CancelOnDrop {
    armed: Option<(Peer<RoleClient>, RequestId)>,
    runtime: Handle,
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        if let Some((peer, id)) = self.armed.take() {
            self.runtime.spawn(async move {
                // The connection may be gone already, which leaves nothing to tell.
                let _ = peer
                    .notify_cancelled(CancelledNotificationParam::new(Some(id), None))
                    .await;
            });
        }
    }
}

/// Sends one `tools/call` and renders the answer as text under an outer
/// `deadline`, so dropping or timing out triggers [`CancelOnDrop`] in the
/// background without blocking on `rmcp`'s serial control POST queue.
async fn send(
    peer: Peer<RoleClient>,
    name: String,
    arguments: JsonObject,
    runtime: Handle,
    deadline: Duration,
) -> Result<String, Error> {
    let request = ClientRequest::CallToolRequest(CallToolRequest::new(
        CallToolRequestParams::new(name).with_arguments(arguments),
    ));
    let call = async {
        let handle = peer
            .send_cancellable_request(request, PeerRequestOptions::no_options())
            .await
            .map_err(|e| result::make_service_error(&e))?;
        let mut guard = CancelOnDrop {
            armed: Some((handle.peer.clone(), handle.id.clone())),
            runtime,
        };
        let response = handle.await_response().await;
        guard.armed = None;
        result::output(response)
    };
    match tokio::time::timeout(deadline, call).await {
        Ok(outcome) => outcome,
        Err(_) => Err(result::make_service_error(&ServiceError::Timeout {
            timeout: deadline,
        })),
    }
}

/// Calls the tool `name` through `peer` with `arguments`, on `runtime`.
/// Dropping the returned future aborts the call and tells the server to
/// drop the request.
pub(crate) async fn call(
    runtime: &Handle,
    peer: Peer<RoleClient>,
    name: String,
    arguments: JsonObject,
) -> Result<String, Error> {
    let mut task =
        AbortOnDrop(runtime.spawn(send(peer, name, arguments, runtime.clone(), CALL_DEADLINE)));
    match (&mut task.0).await {
        Ok(outcome) => outcome,
        Err(join) => Err(make_tool_error(
            ErrorCode::ToolTransport,
            "the MCP call task did not finish",
        )
        .with_cause(&join)),
    }
}

#[cfg(test)]
#[path = "server-tests.rs"]
mod tests;
