//! One model turn: the shared turn counter and the round report every
//! served completion goes through, the chat arm's and the nested-inference
//! arm's alike.

use std::sync::atomic::{AtomicU32, Ordering};

use runvil_types::emitter::Emitter;
use runvil_types::error::{Error, ErrorFact};
use runvil_types::event::{Event, ReplyOrigin};
use runvil_types::event_lifecycle;
use runvil_types::ids::RoundId;
use runvil_types::metrics::CallMetrics;
use serde_json::{Value, json};

use crate::model::{Completion, CompletionResult, Message, ModelBinding, ToolSchema, detail};

/// Builds a JSON summary of an outbound model request when `emitter` has
/// debug capture enabled, returning `None` otherwise so normal runs pay no
/// serialization cost. Used only when a round fails without producing a
/// `Completion` carrying a raw exchange.
pub(super) fn debug_request_body(
    emitter: &Emitter,
    binding: &ModelBinding,
    messages: &[Message],
    tools: &[ToolSchema],
) -> Option<Box<Value>> {
    if !emitter.captures_debug() {
        return None;
    }
    let body = if tools.is_empty() {
        json!({
            "model": binding.id().name(),
            "messages": messages,
        })
    } else {
        json!({
            "model": binding.id().name(),
            "messages": messages,
            "tools": tools,
        })
    };
    Some(Box::new(body))
}

/// Emits the debug `Request` and `Response` pair for a model round that
/// returned `Err(error)` (including `EmptyReply`), when debug capture is on.
pub(super) fn report_failed_debug(
    emitter: &Emitter,
    section: &str,
    turn: u32,
    request: Option<Box<Value>>,
    error: &Error,
) {
    if !emitter.captures_debug() {
        return;
    }
    let finish_reason = error
        .facts
        .get(&ErrorFact::FinishReason)
        .and_then(Value::as_str)
        .map(str::to_owned);
    let response = json!({
        "error": {
            "code": error.code.tag(),
            "message": error.message,
        }
    });
    emitter.request(section, turn, request.map_or(Value::Null, |boxed| *boxed));
    emitter.response(section, turn, response, finish_reason, None);
}

/// Advances the shared turn counter, returning the 1-based index of the
/// turn just started. The counter saturates at `u32::MAX`, so a run past
/// four billion turns repeats that index rather than wrapping to reuse
/// small ones.
pub(super) fn advance_turn(turns: &AtomicU32) -> u32 {
    turns
        .update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            current.saturating_add(1)
        })
        .saturating_add(1)
}

/// What a served completion reports once the turn has advanced and the
/// round-level events have fired: the pieces the chat arm's answer arms
/// carry alongside the outcome. The nested-inference arm ignores it.
pub(super) struct Served {
    pub(super) finish_reason: Option<String>,
    pub(super) model: String,
    pub(super) metrics: Option<CallMetrics>,
}

/// Reports one served completion's round-level events and returns its
/// outcome beside the metadata an answer needs.
///
/// The sequence is fixed and lives here for both the chat and the nested
/// inference paths: the debug request/response pair (when debug capture is
/// on, from the completion's raw exchange), `MODEL_TURN_COMPLETED`,
/// one `model_metadata_degraded` per metadata diagnostic the completion
/// holds, the thinking side channel, the `length` truncation observation,
/// then exactly one `assistant_reply` content report carrying `origin` -
/// the chat arm's [`ReplyOrigin::Chat`] or the nested-inference arm's
/// [`ReplyOrigin::Infer`]. A non-text outcome fires the shared prefix and
/// no content report. The thinking and the reply carry `round`, the id
/// the round's `Chat` effect held, and name the model the completion
/// names.
pub(super) fn report_model_turn(
    emitter: &Emitter,
    section: &str,
    turn: u32,
    round: RoundId,
    completion: Completion,
    origin: ReplyOrigin,
) -> (CompletionResult, Served) {
    let detail::CompletionParts {
        result: outcome,
        model,
        finish_reason,
        reasoning_content,
        metrics,
        raw,
        metadata_diagnostics,
    } = detail::completion_into_parts(completion);
    if emitter.captures_debug() {
        // A completion no broker attached a raw exchange to still reports
        // its pair, with `null` bodies, so the caller can pair every round.
        let (request, response) = raw.map_or((Value::Null, Value::Null), |raw| {
            detail::raw_exchange_into_parts(raw)
        });
        emitter.request(section, turn, request);
        emitter.response(
            section,
            turn,
            response,
            finish_reason.clone(),
            reasoning_content.clone(),
        );
    }
    emitter.report(section, event_lifecycle::MODEL_TURN_COMPLETED);
    for message in metadata_diagnostics {
        emitter.emit(section, |section, provenance| {
            Event::ModelMetadataDegraded {
                section,
                provenance,
                turn,
                message,
            }
        });
    }
    // The content reports a transcript is built from: the
    // thinking side channel first, then the reply, each with the round,
    // the model, and the metrics.
    if let Some(thinking) = reasoning_content.as_deref().filter(|text| !text.is_empty()) {
        emitter.thinking(section, turn, round, &model, thinking);
    }
    if let CompletionResult::Text(text) = &outcome {
        if finish_reason.as_deref() == Some("length") {
            emitter.report(section, event_lifecycle::MODEL_TURN_TRUNCATED);
        }
        emitter.assistant_reply(
            section,
            turn,
            round,
            text,
            finish_reason.as_deref(),
            &model,
            metrics.as_ref(),
            origin,
        );
    }
    let served = Served {
        finish_reason,
        model,
        metrics,
    };
    (outcome, served)
}

#[cfg(test)]
#[path = "turn-tests.rs"]
mod tests;
