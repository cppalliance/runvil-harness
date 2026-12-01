//! The adapter's conversions between the client's plain types and the
//! Engine's types, its failure helpers, and the backend timing sections of a
//! reply (`timings` from llama.cpp and `metrics` from vLLM).

use std::fmt::Display;

use gateway_client::{
    Error as WireError, ErrorKind, Options, Outcome, Reply, StreamDelta, Thinking, Tool,
    escape_controls,
};
use runvil::harness::Delta;
use runvil::metrics::{CallMetrics, ClientTiming, LlamaTimings, Usage, VllmMetrics};
use runvil::model::{
    Completion, CompletionOptions, CompletionResult, RawExchange, ThinkingMode, ToolCall,
    ToolSchema, make_completion_error, phrase,
};
use runvil::{Error, ErrorCode, ErrorFact};
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The largest gateway text kept in a catalog diagnostic, in bytes.
pub(crate) const MAX_CATALOG_ERROR_BODY: usize = 2000;

/// Maximum Unicode scalar count kept for one metadata diagnostic line.
const MAX_DIAGNOSTIC_CHARS: usize = 2000;

/// A `MalformedResponse` failure: the code's fixed phrase extended with
/// `: ` and `specific`, which this crate's own code wrote. Provider text
/// never goes in `specific`.
pub(crate) fn make_malformed_error(specific: impl Display) -> Error {
    let code = ErrorCode::MalformedResponse;
    make_completion_error(code, format!("{}: {specific}", phrase(code)))
}

/// Builds a `MalformedResponse` failure with `specific` in both message and
/// prose, and appends bounded, control-escaped provider `detail` to the
/// message after `: ` so provider text never reaches the model.
pub(crate) fn malformed_detail(specific: &str, detail: &str) -> Error {
    let mut error = make_malformed_error(specific);
    error.message.push_str(": ");
    error
        .message
        .push_str(&escape_controls(detail, MAX_CATALOG_ERROR_BODY));
    error
}

/// A validating constructor's refusal of parts this crate decoded from a
/// reply: an `InvalidParts` refusal becomes the `MalformedResponse` the
/// backend's reply earned, keeping its specific, since another reply may
/// hold whole parts. Any other failure passes through.
fn decoded(error: Error) -> Error {
    let code = ErrorCode::InvalidParts;
    if error.code != code {
        return error;
    }
    let prose = error.prose.as_str();
    let specific = prose
        .strip_prefix(phrase(code))
        .and_then(|rest| rest.strip_prefix(": "))
        .unwrap_or(prose);
    make_malformed_error(specific)
}

/// The Engine's code for each client error kind. The match has no wildcard
/// arm, so a kind added to the client fails to compile here.
pub(crate) fn error_code(kind: ErrorKind) -> ErrorCode {
    match kind {
        ErrorKind::ContextOverflow => ErrorCode::ContextOverflow,
        ErrorKind::RateLimited => ErrorCode::RateLimited,
        ErrorKind::QuotaExhausted => ErrorCode::QuotaExhausted,
        ErrorKind::Overloaded => ErrorCode::Overloaded,
        ErrorKind::Refused => ErrorCode::Refused,
        ErrorKind::Timeout => ErrorCode::Timeout,
        ErrorKind::Transport => ErrorCode::Transport,
        ErrorKind::ServerError => ErrorCode::ServerError,
        ErrorKind::Rejected => ErrorCode::Rejected,
        ErrorKind::MalformedResponse => ErrorCode::MalformedResponse,
        ErrorKind::EmptyReply => ErrorCode::EmptyReply,
        ErrorKind::Unavailable => ErrorCode::Unavailable,
        ErrorKind::InvalidConfig | ErrorKind::InvalidRequest => ErrorCode::InvalidValue,
    }
}

/// The Engine's error for a client error. The message and the prose are
/// copied as they are, so the wording a model reads is the wording the
/// client wrote, which is today's wording.
pub(crate) fn into_error(wire: WireError) -> Error {
    let mut mapped = if wire.kind == ErrorKind::MalformedResponse
        && wire.summary.contains("duplicate tool call id ")
        && wire.summary.ends_with(" within one turn")
    {
        let fixed = "the model backend sent a reply that could not be understood: \
                     duplicate tool call id within one turn";
        Error::new(ErrorCode::MalformedResponse, fixed, fixed)
    } else {
        Error::new(error_code(wire.kind), wire.message, wire.summary)
    };
    if let Some(reason) = wire.reason {
        mapped.facts.insert(ErrorFact::Reason, Value::from(reason));
    }
    if let Some(name) = wire.name {
        mapped.facts.insert(ErrorFact::Name, Value::from(&*name));
    }
    if let Some(reason) = wire.finish_reason {
        mapped
            .facts
            .insert(ErrorFact::FinishReason, Value::from(&*reason));
    }
    if let Some(tokens) = wire.prompt_tokens {
        mapped.facts.insert(ErrorFact::Count, Value::from(tokens));
    }
    if let Some(window) = wire.context_window {
        mapped.facts.insert(ErrorFact::Limit, Value::from(window));
    }
    mapped
}

/// The Engine accepts only a JSON object as a tool's parameter schema
/// (`tool_schema_new`), so the `else` arm cannot run today. It returns the
/// Engine's own error, with the Engine's own wording and facts, and not an
/// `unwrap` or a silently empty schema.
pub(crate) fn into_wire_schema(schema: &ToolSchema) -> Result<Tool, Error> {
    let Some(parameters) = schema.parameters().as_object() else {
        let message = format!(
            "tool {:?} parameters schema must be a JSON object",
            schema.name()
        );
        let mut error = Error::new(
            ErrorCode::ToolSchemaInvalid,
            message,
            ErrorCode::ToolSchemaInvalid.prose(),
        );
        error
            .facts
            .insert(ErrorFact::Name, Value::from(schema.name()));
        error
            .facts
            .insert(ErrorFact::Reason, Value::from("non_object_schema"));
        return Err(error);
    };
    Ok(Tool::new(
        schema.name(),
        schema.description(),
        parameters.clone(),
    ))
}

pub(crate) fn into_wire_options(options: &CompletionOptions) -> Options {
    let mut mapped = Options::new(options.model());
    if let Some(temperature) = options.temperature() {
        mapped = mapped.with_temperature(temperature.get());
    }
    if let Some(max_tokens) = options.max_tokens() {
        mapped = mapped.with_max_tokens(max_tokens);
    }
    if let Some(thinking) = options.thinking() {
        mapped = mapped.with_thinking(thinking);
    }
    mapped
}

/// One live piece of a reply, as the Harness hands it to a Host's callback.
pub(crate) fn into_delta(delta: StreamDelta) -> Delta {
    match delta {
        StreamDelta::Text(text) => Delta::Text(text),
        StreamDelta::Reasoning(text) => Delta::Reasoning(text),
    }
}

pub(crate) fn into_thinking_mode(thinking: Thinking) -> ThinkingMode {
    match thinking {
        Thinking::Never => ThinkingMode::Never,
        Thinking::Always => ThinkingMode::Always,
        Thinking::Switchable => ThinkingMode::Switchable,
    }
}

/// Bounds and control-escapes one metadata diagnostic line without
/// allocating proportional to an oversized backend payload.
fn bound_diagnostic(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(MAX_DIAGNOSTIC_CHARS));
    let mut count = 0_usize;
    for ch in text.chars() {
        if ch.is_control() {
            let escaped_len = ch.escape_default().count();
            if count + escaped_len > MAX_DIAGNOSTIC_CHARS {
                break;
            }
            for esc in ch.escape_default() {
                out.push(esc);
            }
            count += escaped_len;
        } else {
            if count + 1 > MAX_DIAGNOSTIC_CHARS {
                break;
            }
            out.push(ch);
            count += 1;
        }
    }
    out
}

/// Parses one top-level JSON-object metadata section leniently.
///
/// Absent or JSON-null is `None` silently - a frontier body has no `timings`
/// and that is not a defect. A present section that is not a JSON object or
/// fails to deserialize degrades to `None` with a bounded, control-escaped
/// diagnostic naming the section and the parse failure.
fn parse_section<T: DeserializeOwned>(
    body: &Value,
    key: &str,
    diagnostics: &mut Vec<String>,
) -> Option<T> {
    let value = match body.get(key) {
        None | Some(Value::Null) => return None,
        Some(value) => value,
    };
    let parsed = if value.is_object() {
        T::deserialize(value)
    } else {
        Err(serde::de::Error::custom("expected a JSON object"))
    };
    match parsed {
        Ok(section) => Some(section),
        Err(error) => {
            diagnostics.push(bound_diagnostic(&format!(
                "malformed `{key}` in completion response ignored: {error}"
            )));
            None
        }
    }
}

/// Builds the Engine's `Completion` from a client `Reply`, through the
/// Engine's own constructors, so the Engine's checks run on every turn.
pub(crate) fn into_engine_reply(reply: &Reply) -> Result<Completion, Error> {
    let result = match reply.outcome() {
        Outcome::Text(text) => CompletionResult::Text(text.clone()),
        Outcome::ToolCalls(calls) => {
            let mut parts = Vec::with_capacity(calls.len());
            for call in calls {
                let arguments = Value::Object(call.arguments().clone());
                parts.push(
                    ToolCall::from_parts(call.id(), call.name(), arguments).map_err(decoded)?,
                );
            }
            CompletionResult::ToolCalls(parts)
        }
    };
    let mut completion = Completion::from_result(result, reply.model()).map_err(decoded)?;

    // The model and usage diagnostics came from the client, in today's
    // order. Bound and control-escape them before the llama.cpp and vLLM
    // sections come next.
    let mut diagnostics: Vec<String> = reply
        .diagnostics()
        .iter()
        .map(|line| bound_diagnostic(line))
        .collect();
    let llama = parse_section::<LlamaTimings>(reply.response(), "timings", &mut diagnostics);
    let vllm = parse_section::<VllmMetrics>(reply.response(), "metrics", &mut diagnostics);
    let usage = reply.usage().map(|u| {
        Usage::new(u.prompt_tokens, u.completion_tokens, u.total_tokens)
            .with_cached_tokens(u.cached_tokens)
            .with_reasoning_tokens(u.reasoning_tokens)
    });
    let timing = reply.timing().map(|t| {
        ClientTiming::new(t.e2e_ms)
            .with_ttft_ms(t.ttft_ms)
            .with_mean_itl_ms(t.mean_itl_ms)
    });
    let measured = usage.is_some() || llama.is_some() || vllm.is_some() || timing.is_some();
    let metrics = CallMetrics::new()
        .with_usage(usage)
        .with_llama(llama)
        .with_vllm(vllm)
        .with_client(timing);

    completion = completion.with_metadata_diagnostics(diagnostics);
    if let Some(reason) = reply.finish_reason() {
        completion = completion.with_finish_reason(reason);
    }
    if let Some(reasoning) = reply.reasoning() {
        completion = completion.with_reasoning_content(reasoning);
    }
    if measured {
        completion = completion.with_metrics(metrics);
    }
    Ok(completion.with_raw(RawExchange::new(
        reply.request().clone(),
        reply.response().clone(),
    )))
}

#[cfg(test)]
#[path = "convert-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "convert-tests-reply.rs"]
mod reply_tests;

#[cfg(test)]
#[path = "convert-tests-metrics.rs"]
mod metrics_tests;
