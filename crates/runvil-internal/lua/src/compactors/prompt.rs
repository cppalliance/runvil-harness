//! Summarization prompt construction for the built-in Rust compactor.

use std::sync::Arc;

use serde_json::Value;

use super::{SUMMARY_PROMPT_PREFIX, SUMMARY_RECORD_MAX_BYTES, SUMMARY_ROOM_BYTES};
use crate::protocol::{MessageContent, MessageRecord};

/// One tool call in an assistant record's summary representation.
#[derive(serde::Serialize)]
struct SummaryToolCall<'a> {
    id: &'a str,
    name: &'a str,
    arguments: &'a Value,
}

/// An assistant tool-call record's summary representation, placing
/// `tool_calls` first so long visible content cannot push call details past
/// [`SUMMARY_RECORD_MAX_BYTES`].
#[derive(serde::Serialize)]
struct SummaryAssistantCalls<'a> {
    tool_calls: Vec<SummaryToolCall<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<Value>,
}

/// A tool-result record's summary representation, placing `tool_call_id`
/// first so a truncated result excerpt still names the call it answered.
#[derive(serde::Serialize)]
struct SummaryToolResult<'a> {
    tool_call_id: &'a str,
    content: Value,
}

/// JSON-encodes `record` for [`build_summary_prompt`], preserving the plain
/// content representation for text-only records and including tool-call names,
/// arguments, and matching call identifiers for tool-call and tool-result
/// records.
#[must_use]
pub(crate) fn encode_summary_record(record: &MessageRecord) -> String {
    if !record.tool_calls.is_empty() {
        let tool_calls = record
            .tool_calls
            .iter()
            .map(|call| SummaryToolCall {
                id: &call.id,
                name: &call.name,
                arguments: &call.arguments,
            })
            .collect();
        let content = match &record.content {
            MessageContent::Text(text) if text.is_empty() => None,
            content => Some(content.to_json()),
        };
        serde_json::to_string(&SummaryAssistantCalls {
            tool_calls,
            content,
        })
        .unwrap_or_else(|_| "\"\"".to_owned())
    } else if let Some(tool_call_id) = record.tool_call_id.as_deref() {
        serde_json::to_string(&SummaryToolResult {
            tool_call_id,
            content: record.content.to_json(),
        })
        .unwrap_or_else(|_| "\"\"".to_owned())
    } else {
        serde_json::to_string(&record.content.to_json()).unwrap_or_else(|_| "\"\"".to_owned())
    }
}

/// Builds the bounded summarization prompt from `records`, walking from
/// newest to oldest within [`SUMMARY_ROOM_BYTES`] and truncating each
/// JSON-encoded record representation at [`SUMMARY_RECORD_MAX_BYTES`] bytes
/// on a UTF-8 character boundary.
#[must_use]
pub(crate) fn build_summary_prompt(records: &[Arc<MessageRecord>]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut room = SUMMARY_ROOM_BYTES.saturating_sub(SUMMARY_PROMPT_PREFIX.len());
    for record in records.iter().rev() {
        let encoded = encode_summary_record(record);
        let excerpt = &encoded[..encoded.floor_char_boundary(SUMMARY_RECORD_MAX_BYTES)];
        let line = format!("{}: {excerpt}", record.role.as_str());
        let separator = usize::from(!lines.is_empty());
        let cost = line.len() + separator;
        if cost > room {
            break;
        }
        room -= cost;
        lines.push(line);
    }
    lines.reverse();
    let mut prompt = String::with_capacity(SUMMARY_ROOM_BYTES - room);
    prompt.push_str(SUMMARY_PROMPT_PREFIX);
    prompt.push_str(&lines.join("\n"));
    prompt
}
