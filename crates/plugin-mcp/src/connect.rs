//! The connection task: it opens the transport, runs the handshake, lists
//! the tools, and publishes the server's state. This is the one place a
//! transport is built, so a later local-server arm joins the HTTP one here.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt as _;
use reqwest::header::{HeaderName, HeaderValue};
use rmcp::ServiceExt;
use rmcp::model::{
    ClientCapabilities, ClientConfig, ClientJsonRpcMessage, Implementation, PaginatedRequestParams,
};
use rmcp::service::{ClientInitializeError, RoleClient, RunningService};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::common::client_side_sse::BoxedSseResponse;
use rmcp::transport::streamable_http_client::{
    StreamableHttpClient, StreamableHttpClientTransportConfig, StreamableHttpError,
    StreamableHttpPostResponse,
};
use tokio::sync::watch;

use crate::entry::RemoteEntry;
use crate::result::service_cause;
use crate::server::{Listed, MAX_CATALOG_BYTES, State, build_ready, catalog};

/// How long a server has to finish the handshake and list its tools.
pub(crate) const STARTUP_DEADLINE: Duration = Duration::from_mins(2);

/// Maximum `tools/list` pages accepted from one MCP server.
const MAX_TOOL_PAGES: usize = 64;

/// Maximum tools accepted from one MCP server across all pages.
const MAX_TOOLS: usize = 1_000;

/// Lifecycle state of the startup cancellation gate for one connection
/// attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StartupGate {
    Active,
    Cancelled,
    Disarmed,
}

/// Cancels any in-flight startup HTTP request or initialize SSE stream when
/// dropped before [`StartupGuard::disarm`] runs.
struct StartupGuard(Option<watch::Sender<StartupGate>>);

impl StartupGuard {
    fn new(tx: watch::Sender<StartupGate>) -> Self {
        Self(Some(tx))
    }

    fn disarm(mut self) {
        if let Some(tx) = self.0.take() {
            let _ = tx.send(StartupGate::Disarmed);
        }
    }
}

impl Drop for StartupGuard {
    fn drop(&mut self) {
        if let Some(tx) = self.0.take() {
            let _ = tx.send(StartupGate::Cancelled);
        }
    }
}

/// Resolves only when `rx` transitions to [`StartupGate::Cancelled`]; pends
/// forever once disarmed or closed so post-handshake traffic is never aborted.
async fn wait_cancelled(mut rx: watch::Receiver<StartupGate>) {
    let settled = rx
        .wait_for(|state| *state != StartupGate::Active)
        .await
        .map(|s| *s);
    match settled {
        Ok(StartupGate::Cancelled) => {}
        _ => std::future::pending::<()>().await,
    }
}

/// Strips request URLs from `reqwest::Error` before `rmcp` logs or wraps it.
fn scrub_error(error: StreamableHttpError<reqwest::Error>) -> StreamableHttpError<reqwest::Error> {
    match error {
        StreamableHttpError::Client(client) => StreamableHttpError::Client(client.without_url()),
        other => other,
    }
}

/// Wraps an SSE stream returned during startup so dropping [`StartupGuard`]
/// drops the inner HTTP stream and closes its TCP socket immediately.
fn wrap_startup_sse(
    stream: BoxedSseResponse,
    startup: watch::Receiver<StartupGate>,
) -> BoxedSseResponse {
    futures_util::stream::unfold((stream, startup), |(mut stream, startup)| async move {
        let gate = *startup.borrow();
        match gate {
            StartupGate::Disarmed => stream.next().await.map(|item| (item, (stream, startup))),
            StartupGate::Cancelled => None,
            StartupGate::Active => {
                let cancelled = wait_cancelled(startup.clone());
                tokio::select! {
                    biased;
                    () = cancelled => None,
                    item = stream.next() => item.map(|item| (item, (stream, startup))),
                }
            }
        }
    })
    .boxed()
}

/// `StreamableHttpClient` wrapper enforcing no redirects, URL-stripped errors,
/// and startup cancellation over one shared `reqwest::Client`.
#[derive(Clone)]
struct HttpClient {
    inner: reqwest::Client,
    startup: watch::Receiver<StartupGate>,
}

impl HttpClient {
    async fn run_guarded<T, F>(&self, fut: F) -> Result<T, StreamableHttpError<reqwest::Error>>
    where
        F: Future<Output = Result<T, StreamableHttpError<reqwest::Error>>>,
    {
        let gate = *self.startup.borrow();
        match gate {
            StartupGate::Disarmed => fut.await.map_err(scrub_error),
            StartupGate::Cancelled => Err(StreamableHttpError::TransportChannelClosed),
            StartupGate::Active => {
                let cancelled = wait_cancelled(self.startup.clone());
                tokio::select! {
                    biased;
                    () = cancelled => Err(StreamableHttpError::TransportChannelClosed),
                    res = fut => res.map_err(scrub_error),
                }
            }
        }
    }

    fn wrap_post_response(
        &self,
        response: StreamableHttpPostResponse,
    ) -> StreamableHttpPostResponse {
        if *self.startup.borrow() != StartupGate::Disarmed
            && let StreamableHttpPostResponse::Sse(stream, session_id) = response
        {
            return StreamableHttpPostResponse::Sse(
                wrap_startup_sse(stream, self.startup.clone()),
                session_id,
            );
        }
        response
    }
}

impl StreamableHttpClient for HttpClient {
    type Error = reqwest::Error;

    async fn post_message(
        &self,
        uri: Arc<str>,
        message: ClientJsonRpcMessage,
        session_id: Option<Arc<str>>,
        auth_header: Option<String>,
        custom_headers: HashMap<HeaderName, HeaderValue>,
    ) -> Result<StreamableHttpPostResponse, StreamableHttpError<Self::Error>> {
        let res = self
            .run_guarded(self.inner.post_message(
                uri,
                message,
                session_id,
                auth_header,
                custom_headers,
            ))
            .await?;
        Ok(self.wrap_post_response(res))
    }

    async fn post_message_with_max_sse_event_size(
        &self,
        uri: Arc<str>,
        message: ClientJsonRpcMessage,
        session_id: Option<Arc<str>>,
        auth_header: Option<String>,
        custom_headers: HashMap<HeaderName, HeaderValue>,
        max_sse_event_size: usize,
    ) -> Result<StreamableHttpPostResponse, StreamableHttpError<Self::Error>> {
        let res = self
            .run_guarded(self.inner.post_message_with_max_sse_event_size(
                uri,
                message,
                session_id,
                auth_header,
                custom_headers,
                max_sse_event_size,
            ))
            .await?;
        Ok(self.wrap_post_response(res))
    }

    async fn delete_session(
        &self,
        uri: Arc<str>,
        session_id: Arc<str>,
        auth_header: Option<String>,
        custom_headers: HashMap<HeaderName, HeaderValue>,
    ) -> Result<(), StreamableHttpError<Self::Error>> {
        self.run_guarded(
            self.inner
                .delete_session(uri, session_id, auth_header, custom_headers),
        )
        .await
    }

    async fn get_stream(
        &self,
        uri: Arc<str>,
        session_id: Option<Arc<str>>,
        last_event_id: Option<String>,
        auth_header: Option<String>,
        custom_headers: HashMap<HeaderName, HeaderValue>,
    ) -> Result<BoxedSseResponse, StreamableHttpError<Self::Error>> {
        let stream = self
            .run_guarded(self.inner.get_stream(
                uri,
                session_id,
                last_event_id,
                auth_header,
                custom_headers,
            ))
            .await?;
        Ok(if *self.startup.borrow() == StartupGate::Disarmed {
            stream
        } else {
            wrap_startup_sse(stream, self.startup.clone())
        })
    }

    async fn get_stream_with_max_sse_event_size(
        &self,
        uri: Arc<str>,
        session_id: Option<Arc<str>>,
        last_event_id: Option<String>,
        auth_header: Option<String>,
        custom_headers: HashMap<HeaderName, HeaderValue>,
        max_sse_event_size: usize,
    ) -> Result<BoxedSseResponse, StreamableHttpError<Self::Error>> {
        let stream = self
            .run_guarded(self.inner.get_stream_with_max_sse_event_size(
                uri,
                session_id,
                last_event_id,
                auth_header,
                custom_headers,
                max_sse_event_size,
            ))
            .await?;
        Ok(if *self.startup.borrow() == StartupGate::Disarmed {
            stream
        } else {
            wrap_startup_sse(stream, self.startup.clone())
        })
    }
}

/// What this client tells a server about itself. It declares no
/// `capabilities`, because an optional extension such as
/// `io.modelcontextprotocol/ui` would make GitHub's server answer with
/// interactive forms that this Pack cannot show.
fn client_config() -> ClientConfig {
    ClientConfig::new(
        ClientCapabilities::default(),
        Implementation::new("Runvil", env!("CARGO_PKG_VERSION")),
    )
}

/// Says what went wrong in the handshake from the error's kind alone, for
/// the reason `service_cause` gives in `result.rs`: rmcp's `Display` text
/// for a transport failure carries the request URL, which may hold an
/// `${env:NAME}` value.
fn handshake_cause(error: &ClientInitializeError) -> String {
    match error {
        ClientInitializeError::TransportError { context, .. } => {
            format!("the transport failed while {context}")
        }
        ClientInitializeError::ConnectionClosed(_) => "the server closed the connection".to_owned(),
        ClientInitializeError::JsonRpcError(_) => {
            "the server answered the handshake with an error".to_owned()
        }
        ClientInitializeError::NoCompatibleProtocolVersion { .. } => {
            "the server and this client share no protocol version".to_owned()
        }
        ClientInitializeError::Cancelled => "the handshake was canceled".to_owned(),
        _ => "the server's answer was not a valid initialize result".to_owned(),
    }
}

/// The wait before the next attempt after `failures` failed ones: one
/// second, doubling, at most a minute.
fn retry_delay(failures: u32) -> Duration {
    Duration::from_secs(1 << failures.min(6)).min(Duration::from_mins(1))
}

/// Lists tools page by page under explicit page, count, byte, and cursor
/// cycle bounds so an untrusted server cannot loop or exhaust memory.
async fn list_bounded_tools(
    service: &RunningService<RoleClient, ClientConfig>,
) -> Result<Vec<Listed>, String> {
    let mut cursor: Option<String> = None;
    let mut seen_cursors: HashSet<String> = HashSet::new();
    let mut listed: Vec<Listed> = Vec::new();
    let mut approx_bytes: usize = 0;

    for _page in 0..MAX_TOOL_PAGES {
        let params = PaginatedRequestParams::default().with_cursor(cursor);
        let result = service.list_tools(Some(params)).await.map_err(|e| {
            format!(
                "listing the MCP server's tools failed: {}",
                service_cause(&e)
            )
        })?;
        let chunk = catalog(result.tools);
        if listed.len().saturating_add(chunk.len()) > MAX_TOOLS {
            return Err(format!(
                "the MCP server's tool catalog exceeded the {MAX_TOOLS}-tool limit"
            ));
        }
        for item in &chunk {
            let schema_len = serde_json::to_string(&*item.input_schema)
                .map_err(|_| "the MCP server's tool catalog could not be serialized".to_owned())?
                .len();
            approx_bytes = approx_bytes
                .saturating_add(item.name.len())
                .saturating_add(item.description.len())
                .saturating_add(schema_len);
            if approx_bytes > MAX_CATALOG_BYTES {
                return Err(format!(
                    "the MCP server's tool catalog exceeded the {MAX_CATALOG_BYTES}-byte size limit"
                ));
            }
        }
        listed.extend(chunk);
        match result.next_cursor {
            Some(next) if !next.is_empty() => {
                if !seen_cursors.insert(next.clone()) {
                    return Err(
                        "the MCP server repeated a pagination cursor while listing tools"
                            .to_owned(),
                    );
                }
                cursor = Some(next);
            }
            _ => return Ok(listed),
        }
    }
    Err(format!(
        "the MCP server's tool catalog exceeded the {MAX_TOOL_PAGES}-page limit"
    ))
}

/// Connects to `entry`, the server named `server` in the configuration,
/// and publishes `Ready` or `Failed` on `state`, giving each attempt
/// `deadline`. After a failure it logs the reason, waits [`retry_delay`],
/// and tries again, until an attempt succeeds. Then it keeps the
/// connection open until the task is aborted or the transport ends.
/// Neither end changes the published state.
pub(crate) async fn run(
    server: String,
    entry: RemoteEntry,
    deadline: Duration,
    state: watch::Sender<State>,
) {
    let Ok(client) = reqwest::Client::builder()
        .pool_max_idle_per_host(0)
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        let reason = "the MCP HTTP client could not be initialized".to_owned();
        tracing::warn!(%server, %reason, "the MCP server cannot start");
        state.send_replace(State::Failed(reason));
        return;
    };
    let mut failures = 0;
    loop {
        let (gate_tx, gate_rx) = watch::channel(StartupGate::Active);
        let guard = StartupGuard::new(gate_tx);
        // The headers go through the config, never a caller-built client, and
        // never `auth_header`, which adds `Bearer` itself and would double the
        // one an `Authorization` value already holds.
        let transport = StreamableHttpClientTransport::with_client(
            HttpClient {
                inner: client.clone(),
                startup: gate_rx,
            },
            StreamableHttpClientTransportConfig::with_uri(entry.url.clone())
                .custom_headers(entry.headers.clone()),
        );
        let server_name = server.clone();
        let start = async move {
            let service = client_config()
                .serve(transport)
                .await
                .map_err(|e| format!("the MCP handshake failed: {}", handshake_cause(&e)))?;
            guard.disarm();
            let listed = list_bounded_tools(&service).await?;
            let ready = build_ready(&server_name, service.peer().clone(), listed)?;
            Ok::<_, String>((service, ready))
        };
        let reason = match tokio::time::timeout(deadline, start).await {
            Ok(Ok((service, ready))) => {
                state.send_replace(State::Ready(ready));
                // Holding the service keeps the session open; its end changes no state.
                let _ = service.waiting().await;
                return;
            }
            Ok(Err(reason)) => reason,
            Err(_) => format!(
                "the MCP server did not finish starting within {} seconds",
                deadline.as_secs()
            ),
        };
        tracing::warn!(%server, %reason, "the MCP server did not start; it is tried again");
        state.send_replace(State::Failed(reason));
        tokio::time::sleep(retry_delay(failures)).await;
        failures = failures.saturating_add(1);
    }
}

#[cfg(test)]
#[path = "connect-tests.rs"]
mod tests;
