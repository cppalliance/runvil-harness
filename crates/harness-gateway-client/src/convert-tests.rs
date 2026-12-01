//! Tests for the conversions that need no gateway: the phrase table, the
//! message JSON, failure helpers, and the mapping of a client error onto the
//! Engine's.

use gateway_client::{ErrorKind, Message as Wire, Role};
use runvil::model::{Message as Engine, ToolCall, make_completion_error, phrase};

use super::*;

/// A client error with only its kind and texts set.
fn wire_error(kind: ErrorKind, message: &str, summary: &str) -> WireError {
    WireError {
        kind,
        message: message.to_owned(),
        summary: summary.to_owned(),
        status: None,
        finish_reason: None,
        prompt_tokens: None,
        context_window: None,
        reason: None,
        name: None,
    }
}

/// The client's phrase table is a copy of the Engine's. It must stay one. The two setup kinds
/// have no phrase in the Engine, because their messages are the setup text itself.
#[test]
fn each_model_kind_has_the_engine_phrase() {
    for kind in ErrorKind::ALL {
        if matches!(kind, ErrorKind::InvalidConfig | ErrorKind::InvalidRequest) {
            continue;
        }
        assert_eq!(kind.phrase(), phrase(error_code(kind)), "{kind:?}");
    }
}

/// The two message types write the same JSON for the three cases both can build. The other
/// shapes (system, assistant with tool calls) have no public Engine constructor, and the
/// request tests cover them by stepping a real run.
#[test]
fn engine_and_client_messages_write_the_same_json() {
    let pairs = [
        (Engine::user("hi"), Wire::text(Role::User, "hi")),
        (Engine::assistant("ok"), Wire::text(Role::Assistant, "ok")),
        (Engine::tool("call_1", "42"), Wire::tool("call_1", "42")),
    ];
    for (engine, wire) in pairs {
        let engine = serde_json::to_value(&engine).expect("the Engine message serializes");
        let wire = serde_json::to_value(&wire).expect("the client message serializes");
        assert_eq!(engine, wire);
    }
}

/// The context overflow is the one error whose counts the Engine acts on.
#[test]
fn a_context_overflow_keeps_its_counts_as_engine_facts() {
    let mut wire = wire_error(ErrorKind::ContextOverflow, "full message", "the phrase");
    wire.prompt_tokens = Some(9000);
    wire.context_window = Some(8192);
    let error = into_error(wire);
    assert_eq!(error.code, ErrorCode::ContextOverflow);
    assert_eq!(error.message, "full message");
    assert_eq!(error.prose, "the phrase");
    assert_eq!(
        error.facts.get(&ErrorFact::Count),
        Some(&Value::from(9000_u32))
    );
    assert_eq!(
        error.facts.get(&ErrorFact::Limit),
        Some(&Value::from(8192_u32))
    );
}

/// A setup error keeps the reason and the variable name that the Engine's callers read.
#[test]
fn a_setup_error_keeps_its_reason_and_name_as_engine_facts() {
    let mut wire = wire_error(
        ErrorKind::InvalidConfig,
        "missing environment variable: X",
        "same",
    );
    wire.reason = Some("missing_env");
    wire.name = Some("X".into());
    let error = into_error(wire);
    assert_eq!(error.code, ErrorCode::InvalidValue);
    assert_eq!(
        error.facts.get(&ErrorFact::Reason),
        Some(&Value::from("missing_env"))
    );
    assert_eq!(error.facts.get(&ErrorFact::Name), Some(&Value::from("X")));
}

/// An empty reply keeps the finish reason, as the `FinishReason` fact.
#[test]
fn an_empty_reply_keeps_its_finish_reason_as_an_engine_fact() {
    let mut wire = wire_error(ErrorKind::EmptyReply, "the phrase", "the phrase");
    wire.finish_reason = Some("stop".into());
    let error = into_error(wire);
    assert_eq!(error.code, ErrorCode::EmptyReply);
    assert_eq!(
        error.facts.get(&ErrorFact::FinishReason),
        Some(&Value::from("stop"))
    );
}

#[test]
fn thinking_modes_convert_exhaustively() {
    use gateway_client::Thinking;
    use runvil::model::ThinkingMode;

    assert_eq!(into_thinking_mode(Thinking::Never), ThinkingMode::Never);
    assert_eq!(into_thinking_mode(Thinking::Always), ThinkingMode::Always);
    assert_eq!(
        into_thinking_mode(Thinking::Switchable),
        ThinkingMode::Switchable
    );
}

#[test]
fn each_helper_uses_the_fixed_phrase_for_its_code() {
    let unreadable = make_malformed_error("model list body exceeds the 8-byte limit");
    assert_eq!(unreadable.code, ErrorCode::MalformedResponse);
    assert_eq!(
        unreadable.to_string(),
        "the model backend sent a reply that could not be understood: \
         model list body exceeds the 8-byte limit"
    );
    assert_eq!(unreadable.message, unreadable.prose);
}

#[test]
fn a_decoded_parts_refusal_is_a_malformed_reply_with_its_specific() {
    let refusal = ToolCall::from_parts(" ", "fetch", serde_json::json!({}))
        .expect_err("a blank id is refused");
    assert_eq!(refusal.code, ErrorCode::InvalidParts);
    let reply = decoded(refusal);
    assert_eq!(reply.code, ErrorCode::MalformedResponse);
    assert_eq!(
        reply.to_string(),
        "the model backend sent a reply that could not be understood: tool call id was blank"
    );

    let unavailable = ErrorCode::Unavailable;
    let passed = decoded(make_completion_error(unavailable, phrase(unavailable)));
    assert_eq!(passed.code, ErrorCode::Unavailable);
}
