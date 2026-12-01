//! Tests for the startup deadline, driven with a short value.

use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::watch;

use super::run;
use crate::entry::RemoteEntry;
use crate::server::State;

#[tokio::test]
async fn a_server_that_never_answers_fails_within_the_startup_deadline() {
    // Accepts the connection and then says nothing, so the handshake never finishes.
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let url = format!(
        "http://{}/mcp",
        listener.local_addr().expect("has an address")
    );
    let silent = tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            held.push(socket);
        }
    });
    let (state, watching) = watch::channel(State::Starting);
    let entry = RemoteEntry {
        url,
        headers: HashMap::new(),
    };
    let server = "silent".to_owned();

    let task = tokio::spawn(run(server, entry, Duration::from_millis(200), state));
    let mut watching = watching;
    let settled = tokio::time::timeout(
        Duration::from_secs(30),
        watching.wait_for(|now| !matches!(now, State::Starting)),
    )
    .await
    .expect("the deadline ends the wait long before this guard")
    .expect("the sender is alive until the task ends");

    match &*settled {
        State::Failed(reason) => assert!(
            reason.contains("did not finish starting"),
            "the reason names the deadline: {reason}"
        ),
        other => panic!("expected Failed, got {other:?}"),
    }
    drop(settled);
    task.abort();
    silent.abort();
}

#[tokio::test]
async fn a_failed_server_stays_failed_while_a_later_attempt_is_in_flight() {
    // Accepts every connection and then says nothing, so each attempt runs to its deadline.
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let url = format!(
        "http://{}/mcp",
        listener.local_addr().expect("has an address")
    );
    let (accepted, mut accepts) = watch::channel(0_usize);
    let silent = tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            held.push(socket);
            accepted.send_modify(|count| *count += 1);
        }
    });
    let (state, mut watching) = watch::channel(State::Starting);
    let entry = RemoteEntry {
        url,
        headers: HashMap::new(),
    };
    let server = "silent".to_owned();

    let task = tokio::spawn(run(server, entry, Duration::from_secs(2), state));
    tokio::time::timeout(
        Duration::from_secs(30),
        watching.wait_for(|now| matches!(now, State::Failed(_))),
    )
    .await
    .expect("the first deadline ends the wait long before this guard")
    .expect("the sender is alive while the task retries");
    let before_retry = *accepts.borrow_and_update();
    tokio::time::timeout(
        Duration::from_secs(30),
        accepts.wait_for(|count| *count > before_retry),
    )
    .await
    .expect("a retry connects about a second after the first failure")
    .expect("the listener is alive");

    // The retry has connected to a server that never answers, so its deadline is still ahead.
    match &*watching.borrow() {
        State::Failed(reason) => assert!(reason.contains("did not finish starting"), "{reason}"),
        other => panic!("expected Failed during the retry, got {other:?}"),
    }
    task.abort();
    silent.abort();
}

#[tokio::test]
async fn a_refused_connection_fails_with_a_handshake_reason() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let url = format!(
        "http://{}/mcp",
        listener.local_addr().expect("has an address")
    );
    drop(listener);
    let (state, mut watching) = watch::channel(State::Starting);
    let entry = RemoteEntry {
        url,
        headers: HashMap::new(),
    };
    let server = "closed".to_owned();

    tokio::spawn(run(server, entry, Duration::from_secs(30), state));
    let settled = tokio::time::timeout(
        Duration::from_secs(30),
        watching.wait_for(|now| !matches!(now, State::Starting)),
    )
    .await
    .expect("a refused connection settles quickly")
    .expect("the sender is alive");
    match &*settled {
        State::Failed(reason) => assert!(reason.contains("handshake"), "{reason}"),
        other => panic!("expected Failed, got {other:?}"),
    }
}

#[tokio::test]
async fn a_failed_start_gives_a_reason_that_holds_no_part_of_the_url() {
    // A URL may hold an `${env:NAME}` value, and reqwest's error text carries the URL.
    const SECRET: &str = "ghp_secret_token_value_0042";
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let port = listener.local_addr().expect("has an address").port();
    drop(listener);
    let (state, mut watching) = watch::channel(State::Starting);
    let entry = RemoteEntry {
        url: format!("http://{SECRET}@127.0.0.1:{port}/mcp/{SECRET}?key={SECRET}"),
        headers: HashMap::new(),
    };
    let server = "secret".to_owned();

    tokio::spawn(run(server, entry, Duration::from_secs(30), state));
    let settled = tokio::time::timeout(
        Duration::from_secs(30),
        watching.wait_for(|now| !matches!(now, State::Starting)),
    )
    .await
    .expect("a refused connection settles quickly")
    .expect("the sender is alive");
    match &*settled {
        State::Failed(reason) => {
            assert!(reason.contains("handshake"), "{reason}");
            assert!(!reason.contains(SECRET), "{reason}");
            assert!(!reason.contains("127.0.0.1"), "{reason}");
        }
        other => panic!("expected Failed, got {other:?}"),
    }
}

#[test]
fn retry_delay_doubles_from_one_second_to_a_minute() {
    use super::retry_delay;

    let delays: Vec<u64> = (0..8)
        .map(|failures| retry_delay(failures).as_secs())
        .collect();
    assert_eq!(delays, [1, 2, 4, 8, 16, 32, 60, 60]);
}

#[test]
fn a_handshake_cause_never_repeats_the_transport_errors_text() {
    use std::any::TypeId;

    use rmcp::service::ClientInitializeError;
    use rmcp::transport::DynamicTransportError;

    use super::handshake_cause;

    let secret_url = "error sending request for url (http://host/mcp?key=ghp_secret)";
    let error = ClientInitializeError::TransportError {
        error: DynamicTransportError::from_parts(
            "streamable-http",
            TypeId::of::<()>(),
            secret_url.into(),
        ),
        context: "send initialize request".into(),
    };
    let cause = handshake_cause(&error);
    assert!(cause.contains("send initialize request"), "{cause}");
    assert!(!cause.contains("ghp_secret"), "{cause}");
}

struct CollectingSubscriber {
    lines: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

struct FieldCollector(String);

impl tracing::field::Visit for FieldCollector {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn fmt::Debug) {
        use std::fmt::Write as _;
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }

    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        use std::fmt::Write as _;
        let _ = write!(self.0, "{}={value} ", field.name());
    }
}

impl tracing::Subscriber for CollectingSubscriber {
    fn enabled(&self, _metadata: &tracing::Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, event: &tracing::Event<'_>) {
        let mut collector = FieldCollector(String::new());
        event.record(&mut collector);
        self.lines.lock().expect("lock").push(collector.0);
    }

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}

#[test]
fn rmcp_transport_error_logs_omit_url_secrets() {
    const SECRET: &str = "ghp_secret_in_url_9911";
    let lines = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let subscriber = CollectingSubscriber {
        lines: std::sync::Arc::clone(&lines),
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");

    tracing::subscriber::with_default(subscriber, || {
        rt.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
            let port = listener.local_addr().expect("addr").port();
            drop(listener);
            let (state, mut watching) = watch::channel(State::Starting);
            let entry = RemoteEntry {
                url: format!("http://127.0.0.1:{port}/mcp?key={SECRET}"),
                headers: HashMap::new(),
            };
            let task = tokio::spawn(run(
                "secret".to_owned(),
                entry,
                Duration::from_secs(10),
                state,
            ));
            let _ = tokio::time::timeout(
                Duration::from_secs(10),
                watching.wait_for(|now| matches!(now, State::Failed(_))),
            )
            .await
            .expect("fails promptly");
            task.abort();
            let _ = task.await;
        });
    });

    let logged = lines.lock().expect("lock");
    assert!(
        logged.iter().all(|line| !line.contains(SECRET)),
        "tracing events must not leak URL secret: {logged:?}"
    );
}

#[tokio::test]
async fn handshake_timeout_and_abort_close_hanging_tcp_and_sse_sockets() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    for send_sse_headers in [false, true] {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let addr = listener.local_addr().expect("addr");
        let accepted = Arc::new(AtomicUsize::new(0));
        let closed = Arc::new(AtomicUsize::new(0));
        let (acc_s, cls_s) = (Arc::clone(&accepted), Arc::clone(&closed));
        let server = tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                acc_s.fetch_add(1, Ordering::SeqCst);
                let cls = Arc::clone(&cls_s);
                tokio::spawn(async move {
                    let mut buf = [0_u8; 4096];
                    if send_sse_headers {
                        let _ = socket.read(&mut buf).await;
                        let _ = socket
                            .write_all(
                                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n",
                            )
                            .await;
                    }
                    loop {
                        match socket.read(&mut buf).await {
                            Ok(0) | Err(_) => {
                                cls.fetch_add(1, Ordering::SeqCst);
                                break;
                            }
                            Ok(_) => {}
                        }
                    }
                });
            }
        });

        let (state, mut watching) = watch::channel(State::Starting);
        let entry = RemoteEntry {
            url: format!("http://{addr}/mcp"),
            headers: HashMap::new(),
        };
        let task = tokio::spawn(run(
            "hang".to_owned(),
            entry,
            Duration::from_millis(200),
            state,
        ));
        let _ = tokio::time::timeout(
            Duration::from_secs(10),
            watching.wait_for(|now| matches!(now, State::Failed(_))),
        )
        .await
        .expect("deadline triggers Failed");

        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        while closed.load(Ordering::SeqCst) < accepted.load(Ordering::SeqCst)
            && tokio::time::Instant::now() < deadline
        {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(
            accepted.load(Ordering::SeqCst) >= 1,
            "send_sse_headers={send_sse_headers}: expected at least one connection"
        );
        assert_eq!(
            closed.load(Ordering::SeqCst),
            accepted.load(Ordering::SeqCst),
            "send_sse_headers={send_sse_headers}: timed-out handshake socket leaked open"
        );
        task.abort();
        let _ = task.await;
        server.abort();
    }
}

async fn spawn_paginating_mcp(
    repeat_cursor: bool,
    pages: usize,
    schema_bytes: usize,
) -> (
    String,
    std::sync::Arc<std::sync::atomic::AtomicUsize>,
    tokio::task::JoinHandle<()>,
) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::Router;
    use axum::http::{HeaderMap, HeaderValue, StatusCode};
    use axum::response::IntoResponse;
    use axum::routing::post;
    use serde_json::{Value, json};

    let page_counter = Arc::new(AtomicUsize::new(0));
    let pages_served = Arc::clone(&page_counter);
    let app = Router::new().route(
        "/mcp",
        post(move |body: axum::Json<Value>| {
            let page_counter = Arc::clone(&page_counter);
            async move {
                let method = body
                    .get("method")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let id = body.get("id").cloned();
                let mut headers = HeaderMap::new();
                headers.insert("mcp-session-id", HeaderValue::from_static("sess-1"));
                match method {
                    "initialize" => (
                        StatusCode::OK,
                        headers,
                        axum::Json(json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "protocolVersion": "2025-03-26",
                                "capabilities": { "tools": {} },
                                "serverInfo": { "name": "paginating", "version": "0.1.0" }
                            }
                        })),
                    )
                        .into_response(),
                    "notifications/initialized" => (StatusCode::ACCEPTED, headers).into_response(),
                    "tools/list" => {
                        let page = page_counter.fetch_add(1, Ordering::SeqCst);
                        let req_cursor = body
                            .pointer("/params/cursor")
                            .and_then(Value::as_str)
                            .map(str::to_owned);
                        let next_cursor = if repeat_cursor {
                            if page == 0 {
                                Some("loop".to_owned())
                            } else {
                                assert_eq!(req_cursor.as_deref(), Some("loop"));
                                Some("loop".to_owned())
                            }
                        } else if page + 1 < pages {
                            Some(format!("p{}", page + 1))
                        } else {
                            None
                        };
                        let pad = "x".repeat(schema_bytes);
                        let mut result = json!({
                            "tools": [{
                                "name": format!("tool_{page}"),
                                "description": "big",
                                "inputSchema": {
                                    "type": "object",
                                    "description": pad
                                }
                            }]
                        });
                        if let Some(cursor) = next_cursor {
                            result["nextCursor"] = json!(cursor);
                        }
                        (
                            StatusCode::OK,
                            headers,
                            axum::Json(json!({
                                "jsonrpc": "2.0",
                                "id": id,
                                "result": result
                            })),
                        )
                            .into_response()
                    }
                    _ => StatusCode::NOT_FOUND.into_response(),
                }
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
    let addr = listener.local_addr().expect("addr");
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{addr}/mcp"), pages_served, handle)
}

#[tokio::test]
async fn a_server_repeating_a_tools_list_cursor_fails_promptly() {
    let (url, _pages, server) = spawn_paginating_mcp(true, 100, 16).await;
    let (state, mut watching) = watch::channel(State::Starting);
    let entry = RemoteEntry {
        url,
        headers: HashMap::new(),
    };
    let task = tokio::spawn(run(
        "looping".to_owned(),
        entry,
        Duration::from_secs(10),
        state,
    ));
    let settled = tokio::time::timeout(
        Duration::from_secs(2),
        watching.wait_for(|now| !matches!(now, State::Starting)),
    )
    .await
    .expect("repeating cursor must fail immediately rather than hitting startup deadline")
    .expect("sender alive");
    match &*settled {
        State::Failed(reason) => assert!(
            reason.contains("cursor") || reason.contains("pagination"),
            "{reason}"
        ),
        other => panic!("expected Failed on repeating cursor, got {other:?}"),
    }
    drop(settled);
    task.abort();
    server.abort();
}

#[tokio::test]
async fn a_server_serving_an_oversized_multi_page_catalog_is_refused() {
    use std::sync::atomic::Ordering;

    let (url, pages_served, server) = spawn_paginating_mcp(false, 12, 256 * 1024).await;
    let (state, mut watching) = watch::channel(State::Starting);
    let entry = RemoteEntry {
        url,
        headers: HashMap::new(),
    };
    let task = tokio::spawn(run(
        "huge".to_owned(),
        entry,
        Duration::from_secs(10),
        state,
    ));
    let settled = tokio::time::timeout(
        Duration::from_secs(5),
        watching.wait_for(|now| !matches!(now, State::Starting)),
    )
    .await
    .expect("oversized catalog settles promptly")
    .expect("sender alive");
    match &*settled {
        State::Failed(reason) => assert!(
            reason.contains("catalog") || reason.contains("limit") || reason.contains("size"),
            "{reason}"
        ),
        other => panic!("expected Failed on oversized catalog, got {other:?}"),
    }
    assert!(
        pages_served.load(Ordering::SeqCst) < 12,
        "byte cap must stop pagination before fetching all 12 pages"
    );
    drop(settled);
    task.abort();
    server.abort();
}
