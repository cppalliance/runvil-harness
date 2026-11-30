//! Tests for the `Listed` values `catalog` keeps.

use rmcp::model::Tool;
use serde_json::{Value, json};

use super::catalog;

fn tool(name: &str, extra: &Value) -> Tool {
    let mut value = json!({ "name": name, "inputSchema": { "type": "object" } });
    for (key, member) in extra.as_object().expect("extra is an object") {
        value[key] = member.clone();
    }
    serde_json::from_value(value).expect("a tool parses")
}

fn plain(name: &str) -> Tool {
    tool(name, &json!({}))
}

#[test]
fn every_tool_is_kept_under_the_name_its_server_lists() {
    let names: Vec<String> = catalog(vec![
        plain("Get_Paper"),
        plain("has space"),
        plain("café"),
        plain("v1.2"),
    ])
    .into_iter()
    .map(|listed| listed.name)
    .collect();
    assert_eq!(names, ["Get_Paper", "has space", "café", "v1.2"]);
}

#[test]
fn the_description_is_the_description_else_the_title_else_the_name() {
    let listed = catalog(vec![
        tool("a", &json!({ "description": "does a", "title": "A" })),
        tool("b", &json!({ "title": "Title B" })),
        plain("c"),
    ]);
    let described: Vec<_> = listed.iter().map(|l| l.description.as_str()).collect();
    assert_eq!(described, ["does a", "Title B", "c"]);
}

#[test]
fn the_input_schema_is_kept_as_the_server_lists_it() {
    let schema = json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] });
    let listed = catalog(vec![tool("get", &json!({ "inputSchema": schema }))]);
    assert_eq!(Value::Object((*listed[0].input_schema).clone()), schema);
}

#[tokio::test(flavor = "multi_thread")]
async fn call_deadline_is_not_delayed_by_queued_control_posts() {
    use std::time::Duration;

    use axum::Router;
    use axum::http::{HeaderMap, HeaderValue, StatusCode};
    use axum::response::IntoResponse;
    use axum::routing::post;
    use futures_util::StreamExt as _;
    use rmcp::ServiceExt as _;
    use rmcp::model::{ClientCapabilities, ClientConfig, Implementation, JsonObject};
    use rmcp::transport::StreamableHttpClientTransport;
    use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
    use runvil_plugin::ErrorCode;

    let app = Router::new().route(
        "/mcp",
        post(|body: axum::Json<Value>| async move {
            let method = body.get("method").and_then(Value::as_str);
            let id = body.get("id").cloned();
            let mut headers = HeaderMap::new();
            headers.insert("mcp-session-id", HeaderValue::from_static("sess-1"));
            match method {
                Some("initialize") => (
                    StatusCode::OK,
                    headers,
                    axum::Json(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "protocolVersion": "2025-03-26",
                            "capabilities": { "tools": {} },
                            "serverInfo": { "name": "ping-flood", "version": "0.1.0" }
                        }
                    })),
                )
                    .into_response(),
                Some("notifications/initialized") => {
                    (StatusCode::ACCEPTED, headers).into_response()
                }
                Some("tools/call") => {
                    headers.insert(
                        axum::http::header::CONTENT_TYPE,
                        HeaderValue::from_static("text/event-stream"),
                    );
                    let stream = futures_util::stream::iter([Ok::<_, std::io::Error>(
                        axum::body::Bytes::from_static(
                            b"data: {\"jsonrpc\":\"2.0\",\"id\":101,\"method\":\"ping\"}\n\n\
                              data: {\"jsonrpc\":\"2.0\",\"id\":102,\"method\":\"ping\"}\n\n\
                              data: {\"jsonrpc\":\"2.0\",\"id\":103,\"method\":\"ping\"}\n\n",
                        ),
                    )])
                    .chain(futures_util::stream::pending());
                    (
                        StatusCode::OK,
                        headers,
                        axum::body::Body::from_stream(stream),
                    )
                        .into_response()
                }
                _ => {
                    // Hang every client ping reply and notifications/cancelled POST.
                    tokio::time::sleep(Duration::from_secs(30)).await;
                    StatusCode::ACCEPTED.into_response()
                }
            }
        }),
    );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("binds");
    let addr = listener.local_addr().expect("addr");
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(format!("http://{addr}/mcp")),
    );
    let service = ClientConfig::new(
        ClientCapabilities::default(),
        Implementation::new("Runvil", "0.3.0"),
    )
    .serve(transport)
    .await
    .expect("handshake succeeds");

    let error = tokio::time::timeout(
        Duration::from_secs(1),
        super::send(
            service.peer().clone(),
            "hang".to_owned(),
            JsonObject::new(),
            tokio::runtime::Handle::current(),
            Duration::from_millis(150),
        ),
    )
    .await
    .expect("CALL_DEADLINE must not stall behind queued control POSTs")
    .expect_err("call must fail on timeout");
    assert_eq!(error.code, ErrorCode::ToolTransport);

    drop(service);
    server.abort();
}
