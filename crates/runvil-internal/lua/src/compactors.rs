//! Context-window precheck, usage anchoring, and the built-in Rust
//! conversation compactor.
//!
//! A model request can fail to fit the model's context window twice: the
//! pre-dispatch [`precheck`] can count the projected conversation, plus the
//! room kept for the reply, past the window before anything leaves, and the
//! broker can report the request as too large (a `ContextOverflow` failure,
//! which the `chat` arm turns into the provider overflow). Either path runs
//! the built-in compactor over the section's `messages` list: it drops
//! records marked `meta.compact = "discard"`, keeps the leading system
//! block, the last two user turns, and any records marked
//! `meta.compact = "pin"`, and summarizes the remaining records in the
//! compaction window through an `infer` round into one user record marked
//! `meta.summary = true`.

use std::io;
use std::num::NonZeroU32;
use std::sync::Arc;

use gateway_types::{Message, Role};
use runvil_types::metrics::Usage;
use serde_json::{Value, json};

use crate::protocol::{CompactHint, MessageContent, MessageRecord};

/// The most bytes a compaction prompt may take in total, `SUMMARY_PROMPT_PREFIX`
/// and newline separators included.
const SUMMARY_ROOM_BYTES: usize = 48_000;

/// The most bytes of a single record's JSON-encoded summary representation
/// included in a compaction prompt, cut back to a UTF-8 character boundary.
const SUMMARY_RECORD_MAX_BYTES: usize = 1_500;

/// The prefix of the summarization prompt sent to `infer`.
pub(crate) const SUMMARY_PROMPT_PREFIX: &str = "Summarize this conversation:\n";

/// The prefix of the replacement user record a summary produces.
pub(crate) const SUMMARY_RECORD_PREFIX: &str = "Summary of the earlier conversation: ";

/// The number of recent user turns preserved intact at the tail of the list.
const KEPT_RECENT_USER_TURNS: usize = 2;

/// Why a request cannot fit the model's context window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverflowReason {
    /// The pre-dispatch estimate exceeds the model's context window; the
    /// check ran before any request was sent.
    Precheck,
    /// The provider rejected the request as too large for the model's
    /// context window.
    Provider,
}

impl OverflowReason {
    /// Parses an overflow reason tag.
    #[must_use]
    pub(crate) fn from_tag(tag: &str) -> Option<OverflowReason> {
        match tag {
            "precheck" => Some(OverflowReason::Precheck),
            "provider" => Some(OverflowReason::Provider),
            _ => None,
        }
    }

    /// The `reason` field of a `make_context_exhausted_error` error table.
    #[must_use]
    pub(crate) const fn tag(self) -> &'static str {
        match self {
            OverflowReason::Precheck => "precheck",
            OverflowReason::Provider => "provider",
        }
    }

    /// The human-readable detail for this overflow reason.
    #[must_use]
    pub(crate) const fn detail(self) -> &'static str {
        match self {
            OverflowReason::Precheck => {
                "the request precheck overflowed the model's context window"
            }
            OverflowReason::Provider => {
                "the provider rejected the request as exceeding the model's context window"
            }
        }
    }
}

impl std::fmt::Display for OverflowReason {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.detail())
    }
}

/// An overflow tag's description, or any other reason as given.
#[must_use]
pub(crate) fn exhaustion_detail(reason: &str) -> &str {
    match OverflowReason::from_tag(reason) {
        Some(overflow) => overflow.detail(),
        None => reason,
    }
}

/// Rough characters-per-token divisor for the pre-dispatch estimate.
///
/// The estimate has two uses, so a conservative heuristic serves both: the
/// precheck that decides when compaction runs, and the shrink rule that
/// measures a compaction after an overflow. Four characters per token tracks
/// prose and code closely enough that a conversation well under the window
/// passes and one well over it compacts.
const CHARS_PER_TOKEN: u64 = 4;

/// Per-message framing overhead, in tokens: the role, separators, and
/// tool-call envelope a serialized message adds beyond its text.
const MESSAGE_OVERHEAD_TOKENS: u64 = 4;

/// The default output reserve never exceeds this many tokens, however
/// large the window is.
const DEFAULT_RESERVE_CAP: u32 = 8192;

/// The tokens the precheck keeps free in the window for the model's reply.
///
/// This is the binding's `max_tokens` when it sets one, otherwise one
/// eighth of the window capped at 8,192 tokens. Either way it never
/// exceeds half the window: nothing checks `max_tokens` against the
/// window, so without the cap a `max_tokens` at or above the window would
/// refuse every request, an empty one included. The provider's own
/// overflow reply is the backstop for a request the cap lets through.
#[must_use]
pub fn output_reserve(context: NonZeroU32, max_tokens: Option<NonZeroU32>) -> u32 {
    let window = context.get();
    let wanted = max_tokens.map_or_else(|| (window / 8).min(DEFAULT_RESERVE_CAP), NonZeroU32::get);
    wanted.min(window / 2)
}

/// What a served round taught the precheck about its conversation: the
/// projected messages the round sent, and the tokens the provider counted
/// for them plus the reply.
///
/// The next request counts from it when it extends the sent messages with
/// the reply (see [`precheck`]). It keeps the sent messages themselves, not
/// a hash, so the prefix test is exact: a rewritten, compacted, or merged
/// history can never anchor on a count that was measured for another
/// conversation.
#[derive(Debug, Clone)]
pub struct UsageAnchor {
    sent: Vec<Message>,
    reply: Message,
    tokens: u64,
}

impl UsageAnchor {
    /// Anchors on `sent`, the messages a round carried, `reply`, the projected
    /// assistant message that round produced, and the `usage` the provider
    /// reported for that round.
    ///
    /// The count is the prompt tokens plus the completion tokens less any
    /// reported reasoning tokens: the history never resends reasoning, so
    /// counting it would overflow early, and reasoning subtraction is clamped
    /// to completion tokens so an inconsistent provider count never erodes
    /// `prompt_tokens`. The total already covers `reply`, so `reply` is never
    /// estimated again when the next round keeps it intact.
    #[must_use]
    pub fn new(sent: Vec<Message>, reply: Message, usage: &Usage) -> UsageAnchor {
        let completion = u64::from(usage.completion_tokens)
            .saturating_sub(u64::from(usage.reasoning_tokens.unwrap_or(0)));
        let tokens = u64::from(usage.prompt_tokens) + completion;
        UsageAnchor {
            sent,
            reply,
            tokens,
        }
    }

    /// The anchored token count: the request's prompt plus its reply.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn tokens(&self) -> u64 {
        self.tokens
    }

    /// The request's token count measured from this anchor, or `None` when
    /// the request does not extend the sent messages with the exact anchored
    /// assistant reply. The count is the anchor plus the estimate of the
    /// messages after the reply.
    fn count(&self, messages: &[Message]) -> Option<u64> {
        let sent = self.sent.len();
        let reply = messages.get(sent)?;
        if *reply != self.reply || messages[..sent] != self.sent[..] {
            return None;
        }
        Some(self.tokens + estimate_tokens(&messages[sent + 1..]))
    }
}

/// The pre-dispatch context precheck: count the request's prompt tokens
/// from the projected wire messages and refuse the dispatch when the count
/// plus the `reserve` kept for the reply exceeds the model's context
/// window. A count plus reserve equal to the window passes.
///
/// With an `anchor`, the count starts from the provider's own token numbers
/// when the request has more messages than the anchor sent, its first
/// messages equal the sent ones, and the next message is an assistant
/// message, the reply the anchor already covers. The count is then the
/// anchor plus the estimate of the messages after that reply. Any other
/// request, and a call with no anchor, counts by the full estimate.
///
/// The estimate counts message text and tool-call argument characters; an
/// image part contributes nothing (its token cost bears no relation to the
/// URL's length), and tool schemas and the system template are not
/// counted, so an image-heavy conversation can still overflow at the
/// provider - the provider-overflow path covers it.
///
/// # Errors
/// Returns [`OverflowReason::Precheck`] when the count plus the reserve
/// exceeds the window.
pub fn precheck(
    messages: &[Message],
    context: NonZeroU32,
    reserve: u32,
    anchor: Option<&UsageAnchor>,
) -> std::result::Result<(), OverflowReason> {
    let count = anchor
        .and_then(|anchor| anchor.count(messages))
        .unwrap_or_else(|| estimate_tokens(messages));
    if count.saturating_add(u64::from(reserve)) > u64::from(context.get()) {
        return Err(OverflowReason::Precheck);
    }
    Ok(())
}

/// The request's estimated prompt tokens: text characters over
/// [`CHARS_PER_TOKEN`], plus per-message framing overhead. A compaction
/// after an overflow must bring this below the estimate it started from.
#[must_use]
pub(crate) fn estimate_tokens(messages: &[Message]) -> u64 {
    let chars: u64 = messages.iter().map(message_chars).sum();
    chars / CHARS_PER_TOKEN + MESSAGE_OVERHEAD_TOKENS * messages.len() as u64
}

/// Counting sink for estimating serialized JSON byte length without allocating
/// an intermediate `String`.
pub(crate) struct ByteCounter(pub(crate) u64);

impl io::Write for ByteCounter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0 += buf.len() as u64;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// One message's estimated character weight: its text (a plain string, or
/// the text parts of a multimodal array) plus its serialized tool calls.
fn message_chars(message: &Message) -> u64 {
    let content = match &message.content {
        Value::String(text) => text.len() as u64,
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .map(|text| text.len() as u64)
            .sum(),
        _ => 0,
    };
    let calls = message.tool_calls.as_deref().map_or(0, |calls| {
        let mut counter = ByteCounter(0);
        for call in calls {
            let _ = serde_json::to_writer(&mut counter, call);
        }
        counter.0
    });
    content + calls
}

/// What the built-in compactor plans for a `MessageList`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CompactionPlan {
    /// Nothing can be discarded or summarized.
    Unchanged,
    /// Only `meta.compact = "discard"` records were removed, leaving these
    /// records with no summarization round needed.
    DiscardOnly(Vec<Arc<MessageRecord>>),
    /// Older records need summarization through an `infer` round.
    Summarize(SummaryPlan),
}

/// A planned summarization round and the records that surround the summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SummaryPlan {
    /// The prompt text to send to `infer`.
    pub(crate) prompt: String,
    /// Leading `Role::System` records kept at the start of the list.
    leading_system: Vec<Arc<MessageRecord>>,
    /// Records in the compaction window marked `meta.compact = "pin"`,
    /// preserved in order immediately after the summary record.
    pinned: Vec<Arc<MessageRecord>>,
    /// The recent turns kept intact at the tail of the list.
    tail: Vec<Arc<MessageRecord>>,
}

impl SummaryPlan {
    /// Assembles the compacted record list once the `infer` round returns
    /// `summary`.
    #[must_use]
    pub(crate) fn into_records(self, summary: &str) -> Vec<Arc<MessageRecord>> {
        let mut out =
            Vec::with_capacity(self.leading_system.len() + 1 + self.pinned.len() + self.tail.len());
        out.extend(self.leading_system);
        out.push(Arc::new(MessageRecord {
            role: Role::User,
            content: MessageContent::Text(format!("{SUMMARY_RECORD_PREFIX}{summary}")),
            tool_calls: Vec::new(),
            tool_call_id: None,
            meta: Some(json!({ "summary": true })),
        }));
        out.extend(self.pinned);
        out.extend(self.tail);
        out
    }
}

/// Plans one compaction pass over `records`.
///
/// 1. Drops any record or atomic tool-call unit marked
///    [`CompactHint::Discard`] outside the leading system block.
/// 2. Keeps the leading `Role::System` block and the last
///    [`KEPT_RECENT_USER_TURNS`] user turns intact.
/// 3. In the compaction window before those recent user turns, preserves
///    any record or atomic tool-call unit marked [`CompactHint::Pin`] and
///    builds a bounded summarization prompt over the remaining records.
#[must_use]
pub(crate) fn plan_compaction(records: &[Arc<MessageRecord>]) -> CompactionPlan {
    let system_end = records
        .iter()
        .take_while(|record| record.role == Role::System)
        .count();
    let leading_system: Vec<Arc<MessageRecord>> =
        records[..system_end].iter().map(Arc::clone).collect();
    let body = &records[system_end..];
    let pruned = crate::messages::prune_records(body);
    let discarded = pruned.len() < body.len();

    let mut cut = 0;
    let mut turns = 0;
    for (index, record) in pruned.iter().enumerate().rev() {
        if record.role == Role::User {
            turns += 1;
            if turns == KEPT_RECENT_USER_TURNS {
                cut = index;
                break;
            }
        }
    }

    let window = &pruned[..cut];
    let tail: Vec<Arc<MessageRecord>> = pruned[cut..].iter().map(Arc::clone).collect();

    let mut pinned = Vec::new();
    let mut summarizable = Vec::new();
    let mut index = 0;
    while index < window.len() {
        let record = &window[index];
        if record.role == Role::Assistant && !record.tool_calls.is_empty() {
            let mut end = index + 1;
            while end < window.len() && window[end].role == Role::Tool {
                end += 1;
            }
            let unit = &window[index..end];
            let is_pinned = record.compact_hint() == CompactHint::Pin
                || unit[1..]
                    .iter()
                    .any(|tool| tool.compact_hint() == CompactHint::Pin);
            if is_pinned {
                pinned.extend(unit.iter().map(Arc::clone));
            } else {
                summarizable.extend(unit.iter().map(Arc::clone));
            }
            index = end;
        } else {
            if record.compact_hint() == CompactHint::Pin {
                pinned.push(Arc::clone(record));
            } else {
                summarizable.push(Arc::clone(record));
            }
            index += 1;
        }
    }

    if summarizable.is_empty() {
        if discarded {
            let mut out = Vec::with_capacity(leading_system.len() + pruned.len());
            out.extend(leading_system);
            out.extend(pruned);
            return CompactionPlan::DiscardOnly(out);
        }
        return CompactionPlan::Unchanged;
    }

    let prompt = build_summary_prompt(&summarizable);
    CompactionPlan::Summarize(SummaryPlan {
        prompt,
        leading_system,
        pinned,
        tail,
    })
}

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
fn encode_summary_record(record: &MessageRecord) -> String {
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
fn build_summary_prompt(records: &[Arc<MessageRecord>]) -> String {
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

#[cfg(test)]
#[path = "compactors-tests.rs"]
mod tests;
