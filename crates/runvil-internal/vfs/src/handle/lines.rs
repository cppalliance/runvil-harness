//! A text read under line bounds: the whole file or a 1-based inclusive
//! range of its lines, plain or with each line behind its number.

use std::fmt::Write as _;

use super::Access;
use crate::error::VfsError;

/// Whether a text read prefixes each line with its absolute line number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LineNumbers {
    /// The file's text verbatim.
    Omitted,
    /// Each line right-aligned behind its number and `"| "`.
    Prefixed,
}

/// Reads the file at `path` through `access` under optional line bounds,
/// numbering the lines as `numbers` says.
///
/// No `start` reads the whole file; a present `start` slices a 1-based
/// inclusive line range. A negative bound converts to 0, which the range
/// validation rejects with the same error a zero bound produces, and an
/// `end` without a `start` is refused rather than silently ignored. A
/// positive bound that `usize` cannot hold counts as past the last line,
/// as every bound beyond the file does.
pub(super) fn read_lines(
    access: &Access,
    path: &str,
    start: Option<i64>,
    end: Option<i64>,
    numbers: LineNumbers,
) -> Result<String, VfsError> {
    match start {
        None if end.is_some() => Err(VfsError::InvalidRange {
            path: path.to_owned(),
            reason: "start is required when end is given",
        }),
        None if numbers == LineNumbers::Omitted => access.read_string(path),
        None => with_read_range(access, path, 1, None, numbers),
        Some(start) => {
            let start = line_bound(start);
            let end = end.map(line_bound);
            with_read_range(access, path, start, end, numbers)
        }
    }
}

/// Converts a 1-based line bound to a `usize`. A negative bound becomes
/// 0, which the range validation rejects. A positive bound that `usize`
/// cannot hold, which a 32-bit target has, becomes `usize::MAX`, a line
/// past the end of every file.
fn line_bound(bound: i64) -> usize {
    bound_in(bound, usize::MAX)
}

/// Converts `bound` to the unsigned type of `most`, the largest value of
/// that type: a negative bound becomes zero, and a bound above `most`
/// becomes `most`. The type is a parameter so that a test on a 64-bit
/// target can run the conversion for a type of 32 bits.
fn bound_in<T: TryFrom<i64>>(bound: i64, most: T) -> T {
    T::try_from(bound.max(0)).unwrap_or(most)
}

/// Reads and resolves one line range in a single pass over `contents` without
/// collecting every line into a `Vec<&str>`.
fn with_read_range(
    access: &Access,
    path: &str,
    start: usize,
    end: Option<usize>,
    numbers: LineNumbers,
) -> Result<String, VfsError> {
    let contents = access.read_string(path)?;
    if start == 0 {
        return Err(VfsError::InvalidRange {
            path: path.to_owned(),
            reason: "start must be at least 1",
        });
    }
    let mut line_count = 0usize;
    let mut offset = 0usize;
    let mut start_byte = 0usize;
    let mut end_byte = 0usize;
    let requested_end = end.unwrap_or(usize::MAX);
    for line in contents.split_inclusive('\n') {
        line_count += 1;
        if line_count == start {
            start_byte = offset;
        }
        offset += line.len();
        if line_count >= start && line_count <= requested_end {
            end_byte = offset;
        }
    }
    let Some((start, effective_end)) = resolve_line_range(path, line_count, start, end)? else {
        return Ok(String::new());
    };
    let slice = &contents[start_byte..end_byte];
    Ok(match numbers {
        LineNumbers::Omitted => strip_line_ending(slice).to_owned(),
        LineNumbers::Prefixed => number_lines_from(slice, start, effective_end),
    })
}

/// Resolves 1-based inclusive bounds against `line_count` into the
/// effective `(start, end)`, or `None` when the range falls entirely past
/// the last line. Evaluation order is fixed: a `start` below 1 is an
/// error; a `start` past the last line reads as empty; an omitted `end`
/// means the last line, and a given `end` clamps down to it; an `end`
/// before `start` at that point is an error.
fn resolve_line_range(
    path: &str,
    line_count: usize,
    start: usize,
    end: Option<usize>,
) -> Result<Option<(usize, usize)>, VfsError> {
    if start == 0 {
        return Err(VfsError::InvalidRange {
            path: path.to_owned(),
            reason: "start must be at least 1",
        });
    }
    if start > line_count {
        return Ok(None);
    }
    let end = end.unwrap_or(line_count).min(line_count);
    if end < start {
        return Err(VfsError::InvalidRange {
            path: path.to_owned(),
            reason: "end must not be before start",
        });
    }
    Ok(Some((start, end)))
}

fn strip_line_ending(line: &str) -> &str {
    line.strip_suffix("\r\n")
        .or_else(|| line.strip_suffix('\n'))
        .unwrap_or(line)
}

/// Renders the lines in `slice` numbered absolutely from `start` through
/// `last`, each number right-aligned to the width of `last`, followed by
/// `"| "`; lines are joined with `"\n"` and there is no trailing newline.
fn number_lines_from(slice: &str, start: usize, last: usize) -> String {
    if slice.is_empty() {
        return String::new();
    }
    let count = last - start + 1;
    let width = (last.ilog10() as usize) + 1;
    let mut out = String::with_capacity(slice.len() + count * (width + 2));
    for (index, line) in slice.split_inclusive('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }
        let number = start + index;
        let text = strip_line_ending(line);
        // Writing to a String is infallible, so the result is discarded.
        let _ = write!(out, "{number:>width$}| {text}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{bound_in, line_bound};

    #[test]
    fn a_negative_bound_is_zero_and_a_bound_too_large_for_the_type_is_its_largest_value() {
        assert_eq!(line_bound(i64::MIN), 0);
        assert_eq!(line_bound(-1), 0);
        assert_eq!(line_bound(0), 0);
        assert_eq!(line_bound(1), 1);
        assert_eq!(line_bound(4_096), 4_096);

        // The conversion for a `usize` of 32 bits, which a 32-bit target
        // has. No positive bound becomes 0 there, which the range
        // validation would reject.
        let narrow = |bound| bound_in(bound, u32::MAX);
        assert_eq!(narrow(-1), 0);
        assert_eq!(narrow(4_096), 4_096);
        assert_eq!(narrow(4_294_967_295), u32::MAX);
        assert_eq!(
            narrow(4_294_967_296),
            u32::MAX,
            "one past the largest value"
        );
        assert_eq!(narrow(i64::MAX), u32::MAX);
    }
}
