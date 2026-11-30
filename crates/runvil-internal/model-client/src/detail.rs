//! Operations on the wire types that only the Engine performs.
//!
//! The `runvil-engine` facade never re-exports this module, so only Engine
//! crates reach it. Each function reaches a field or a construction step
//! the facade-visible type keeps private. [`completion_into_result`] is the
//! one that takes the result out of a completion, so a caller reads the
//! metadata it still needs through the accessors first.

use runvil_types::error::{Error, ErrorCode, ErrorFact};
use runvil_types::metrics::CallMetrics;
use runvil_types::names::is_alias;
use serde_json::Value;

use crate::client::{
    Completion, CompletionResult, Message, RawExchange, Role, ToolCall, ToolSchema,
};

/// Constructs a message from parts a caller has already validated.
///
/// `content` is the raw wire content value - a string for a plain message
/// or an `OpenAI` content-parts array for a multimodal one - and serializes
/// into the request verbatim. For each chat round the Engine sends, its Lua
/// layer has already validated each author-built record once, as the
/// message list added it, and hands the validated parts here.
#[must_use]
pub fn message_from_validated_parts(
    role: Role,
    content: Value,
    tool_call_id: Option<String>,
    tool_calls: Option<Vec<Value>>,
) -> Message {
    Message {
        role,
        content,
        tool_call_id,
        tool_calls,
    }
}

/// Returns a message's raw content value (a string or a content-parts
/// array), for the executor's pre-dispatch size estimate, which needs the
/// parts that [`Message::content`] flattens away.
#[must_use]
pub fn message_content_value(message: &Message) -> &Value {
    &message.content
}

/// Returns the raw `tool_calls` array an assistant turn holds, for the
/// executor's pre-dispatch size estimate.
#[must_use]
pub fn message_raw_tool_calls(message: &Message) -> Option<&[Value]> {
    message.tool_calls.as_deref()
}

/// Validates a tool's wire name and parameters schema without constructing
/// or cloning a [`ToolSchema`].
///
/// # Errors
/// Returns [`ToolSchemaInvalid`](ErrorCode::ToolSchemaInvalid) with reason
/// `invalid_name` when `name` is not a valid alias, or `non_object_schema`
/// when `parameters` is not a JSON object.
pub fn validate_tool_schema(name: &str, parameters: &Value) -> Result<(), Error> {
    if !is_alias(name) {
        return Err(make_schema_error(
            "invalid_name",
            format!("invalid tool wire name {name:?}: expected [A-Za-z][A-Za-z0-9_-]{{0,63}}"),
            name,
        ));
    }
    if !parameters.is_object() {
        return Err(make_schema_error(
            "non_object_schema",
            format!("tool {name:?} parameters schema must be a JSON object"),
            name,
        ));
    }
    Ok(())
}

/// Builds a tool schema, validating the wire name and that the parameters
/// are a JSON object.
///
/// Only Engine crates build a `ToolSchema`, because a public constructor
/// would widen the facade only for tests. `parameters` is the schema a
/// Pack, a render, or a prompt author supplied, and it is checked here only
/// for being an object.
///
/// # Errors
/// Returns a [`ToolSchemaInvalid`](ErrorCode::ToolSchemaInvalid) error
/// with the reason `invalid_name` when `name` does not match
/// `[A-Za-z][A-Za-z0-9_-]{0,63}`, and `non_object_schema` when
/// `parameters` is not a JSON object, so a tool can never be advertised to
/// the model with an unusable name or a non-object JSON Schema.
pub fn tool_schema_new(
    name: impl Into<String>,
    description: impl Into<String>,
    parameters: Value,
) -> Result<ToolSchema, Error> {
    let name = name.into();
    validate_tool_schema(&name, &parameters)?;
    Ok(ToolSchema {
        name,
        description: description.into(),
        parameters,
    })
}

/// The error for a refused tool schema: a `ToolSchemaInvalid` that names the
/// tool, with the broken rule as its reason.
fn make_schema_error(reason: &'static str, message: String, name: &str) -> Error {
    let mut error = Error::new(
        ErrorCode::ToolSchemaInvalid,
        message,
        ErrorCode::ToolSchemaInvalid.prose(),
    );
    error.facts.insert(ErrorFact::Name, Value::from(name));
    error.facts.insert(ErrorFact::Reason, Value::from(reason));
    error
}

/// Returns a tool call's parsed arguments as the raw wire JSON the
/// dispatcher hands a tool.
///
/// The call's arguments are stored as a map, and the dispatcher's
/// [`ToolCallEvent`] field is already a [`Value`], so the value is built
/// here and moved into the event rather than cloned at the call site.
///
/// [`ToolCallEvent`]: runvil_types::metrics::ToolCallEvent
#[must_use]
pub fn tool_call_arguments(call: &ToolCall) -> Value {
    Value::Object(call.arguments.clone())
}

/// Takes the text or tool-call outcome out of a completion.
#[must_use]
pub fn completion_into_result(completion: Completion) -> CompletionResult {
    completion.result
}

/// Owned fields unpacked from a [`Completion`] so the Engine moves metadata,
/// reasoning text, and raw debug bodies out without cloning.
#[derive(Debug)]
pub struct CompletionParts {
    /// The text reply or tool-call batch.
    pub result: CompletionResult,
    /// Stop reason reported by the backend, if any.
    pub finish_reason: Option<String>,
    /// Reasoning/thinking text returned by the backend, if any.
    pub reasoning_content: Option<String>,
    /// Model identifier that served the completion.
    pub model: String,
    /// Usage metrics reported for the call, if any.
    pub metrics: Option<CallMetrics>,
    /// Diagnostic warnings collected while normalizing metadata.
    pub metadata_diagnostics: Vec<String>,
    /// Raw request and response JSON bodies when debug capture was enabled.
    pub raw: Option<RawExchange>,
}

/// Unpacks every owned field out of `completion` without cloning.
#[must_use]
pub fn completion_into_parts(completion: Completion) -> CompletionParts {
    CompletionParts {
        result: completion.result,
        finish_reason: completion.finish_reason,
        reasoning_content: completion.reasoning_content,
        model: completion.model,
        metrics: completion.metrics,
        metadata_diagnostics: completion.metadata_diagnostics,
        raw: completion.raw,
    }
}

/// Unpacks the owned `(request, response)` JSON bodies out of `raw`.
#[must_use]
pub fn raw_exchange_into_parts(raw: RawExchange) -> (Value, Value) {
    (raw.request, raw.response)
}
