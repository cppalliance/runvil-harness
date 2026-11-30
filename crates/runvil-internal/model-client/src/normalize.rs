//! The neutral reply checks every caller-built completion passes.
//!
//! A tool call must have a nonblank id and name and object arguments, the
//! calls in one turn must have distinct ids, and a turn with no product is
//! an `EmptyReply`-kind failure. The validating constructors in
//! `client/wire.rs` run these checks and refuse the parts with an
//! `InvalidParts`-kind failure, so a completion is built only from parts a
//! wire decoder would accept.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use runvil_types::error::Error;
use serde_json::Value;

use crate::Result;
use crate::model::error::make_invalid_parts_error;

/// The empty-reply error for a turn with no product.
pub(crate) fn make_empty_reply_error() -> Error {
    crate::model::make_empty_reply_error(false)
}

/// Refuses a blank tool-call id.
pub(crate) fn check_call_id(id: &str) -> Result<()> {
    if id.trim().is_empty() {
        return Err(make_invalid_parts_error("tool call id was blank"));
    }
    Ok(())
}

/// Refuses a blank tool-call name.
pub(crate) fn check_call_name(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        return Err(make_invalid_parts_error("tool call name was blank"));
    }
    Ok(())
}

/// Refuses tool-call arguments that are not a JSON object, the shape tools
/// accept, and hands back the object it proved.
///
/// The check cannot `unwrap` the map out of the value, because the
/// workspace denies `unwrap_used` and `expect_used`, so it matches the
/// object arm and returns the map. A caller that needs the map then holds
/// it without a second parse.
pub(crate) fn checked_call_arguments(arguments: Value) -> Result<serde_json::Map<String, Value>> {
    match arguments {
        Value::Object(map) => Ok(map),
        _ => Err(make_invalid_parts_error(
            "tool call arguments were not a JSON object",
        )),
    }
}

/// Records `id` at 1-based `position` in `seen`, refusing an id another call
/// in the turn has without echoing provider-chosen text into the error prose.
pub(crate) fn check_unique_call_id<'a>(
    seen: &mut HashMap<&'a str, usize>,
    position: usize,
    id: &'a str,
) -> Result<()> {
    match seen.entry(id) {
        Entry::Occupied(entry) => Err(make_invalid_parts_error(format!(
            "duplicate tool call id at call {position} (matches call {}) within one turn",
            entry.get()
        ))),
        Entry::Vacant(entry) => {
            entry.insert(position);
            Ok(())
        }
    }
}

#[cfg(test)]
#[path = "normalize-tests.rs"]
mod tests;
