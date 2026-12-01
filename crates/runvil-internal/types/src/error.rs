//! The universal error: one [`Error`] record that can describe any Engine
//! failure, by a stable [`ErrorCode`], text for people and for the model,
//! an optional [`SourceLoc`], and values named by [`ErrorFact`].

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU32;

#[cfg(test)]
#[path = "error-tests.rs"]
mod tests;

/// One failure: what it is, the text for people and for the model, where it
/// happened, and the values it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// Which failure this is.
    pub code: ErrorCode,
    /// The full diagnostic for logs and people, causes included.
    pub message: String,
    /// The text the model reads: what failed, and what to do instead or that
    /// it can never work.
    pub prose: String,
    /// Where it happened, when known.
    pub at: Option<SourceLoc>,
    /// The values the failure names, such as a path or a task id.
    pub facts: BTreeMap<ErrorFact, serde_json::Value>,
}

impl Error {
    /// Builds an error with no location and no facts.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>, prose: impl Into<String>) -> Error {
        Error {
            code,
            message: message.into(),
            prose: prose.into(),
            at: None,
            facts: BTreeMap::new(),
        }
    }

    /// The failure of a canceled run, of a call whose effect the caller
    /// dropped, or of a block that re-raised a caught `canceled` error value
    /// with no `task` after another suspending call.
    #[must_use]
    pub fn canceled() -> Error {
        make_failure_error(
            ErrorCode::Canceled,
            "canceled: the run was canceled or this call was stopped",
        )
    }

    /// Whether this error is a cancel rather than a failure: its code is
    /// [`ErrorCode::Canceled`]. A run that ends with an error ends canceled
    /// exactly when this holds.
    #[must_use]
    pub fn is_canceled(&self) -> bool {
        self.code == ErrorCode::Canceled
    }

    /// Appends `cause`, and each cause under it, to the message after `: `,
    /// skipping any text the message already holds. A cause whose text
    /// starts with the message's end and then `: ` adds only what follows.
    /// The prose stays as it was.
    #[must_use]
    pub fn with_cause(mut self, cause: &(dyn std::error::Error + 'static)) -> Error {
        let mut text = String::new();
        let mut next = Some(cause);
        while let Some(current) = next {
            text.clear();
            let _ = fmt::Write::write_fmt(&mut text, format_args!("{current}"));
            if !text.is_empty() && !self.message.contains(&text) {
                let repeated = text
                    .rmatch_indices(": ")
                    .map(|(at, _)| at)
                    .find(|&at| at > 0 && self.message.ends_with(&text[..at]));
                if let Some(at) = repeated {
                    self.message.push_str(&text[at..]);
                } else {
                    self.message.push_str(": ");
                    self.message.push_str(&text);
                }
            }
            next = current.source();
        }
        self
    }

    /// Returns the self-contained text of the failure: the message, with
    /// its causes, then where the failure happened.
    ///
    /// A structure or fence failure, the parser's own, ends with its
    /// prompt name, file (when non-empty), line, and column, each when known,
    /// as `(prompt {name}, {file}, line {line}, column {column})`. A
    /// frontmatter failure omits the prompt name and ends with
    /// `({file}, line {line}, column {column})` (each part when known): it
    /// predates the prompt's name, and its `Name` fact, when it has one, is
    /// the refused Pack id or the repeated `prompts:` entry. Any other
    /// failure with a location ends with it as `(at {file}:{line})`: its
    /// prompt file and line, or for an internal fault the Rust source file
    /// and line of the broken invariant.
    #[must_use]
    pub fn located_message(&self) -> String {
        let mut rendered = String::with_capacity(self.message.len() + 32);
        rendered.push_str(&self.message);
        write_location(self, &mut rendered);
        rendered
    }
}

/// Appends the parenthesized location suffix for `error` directly into `out`,
/// when `error` has a location or parser prompt name to display.
fn write_location(error: &Error, out: &mut String) {
    match error.code {
        ErrorCode::FrontmatterInvalid | ErrorCode::StructureInvalid | ErrorCode::FenceInvalid => {
            let prompt_name = error
                .facts
                .get(&ErrorFact::Name)
                .filter(|_| error.code != ErrorCode::FrontmatterInvalid)
                .and_then(serde_json::Value::as_str);
            if prompt_name.is_none() && error.at.is_none() {
                return;
            }
            out.push_str(" (");
            let mut sep = "";
            if let Some(name) = prompt_name {
                let _ = fmt::Write::write_fmt(out, format_args!("{sep}prompt {name}"));
                sep = ", ";
            }
            if let Some(at) = &error.at {
                if !at.file.is_empty() {
                    let _ = fmt::Write::write_fmt(out, format_args!("{sep}{}", at.file));
                    sep = ", ";
                }
                let _ = fmt::Write::write_fmt(
                    out,
                    format_args!("{sep}line {}, column {}", at.start_line, at.start_column),
                );
            }
            out.push(')');
        }
        _ => {
            if let Some(at) = &error.at {
                let _ = fmt::Write::write_fmt(out, format_args!(" (at {})", coordinates(at)));
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// A range in a file, from the start position up to but not including the
/// end. Lines and columns are 1-based, and columns count characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceLoc {
    /// The file. Its extension tells its kind, such as `.md` for a prompt or
    /// `.rs` for Rust.
    pub file: String,
    /// The line the range starts on.
    pub start_line: NonZeroU32,
    /// The column the range starts at.
    pub start_column: NonZeroU32,
    /// The line of the end position.
    pub end_line: NonZeroU32,
    /// The column of the end position, which the range excludes.
    pub end_column: NonZeroU32,
}

impl SourceLoc {
    /// Builds a range, or `None` when the end comes before the start.
    #[must_use]
    pub fn new(
        file: impl Into<String>,
        start_line: NonZeroU32,
        start_column: NonZeroU32,
        end_line: NonZeroU32,
        end_column: NonZeroU32,
    ) -> Option<SourceLoc> {
        ((end_line, end_column) >= (start_line, start_column)).then(|| SourceLoc {
            file: file.into(),
            start_line,
            start_column,
            end_line,
            end_column,
        })
    }

    /// Builds the range covering all of `line`, from column 1 up to column 1
    /// of the next line. On line `u32::MAX` the range is empty.
    #[must_use]
    pub fn line(file: impl Into<String>, line: NonZeroU32) -> SourceLoc {
        SourceLoc {
            file: file.into(),
            start_line: line,
            start_column: NonZeroU32::MIN,
            end_line: line.saturating_add(1),
            end_column: NonZeroU32::MIN,
        }
    }
}

/// Places `error` in the prompt `file`. This is the only code that gives a
/// location its prompt file or turns a known line into a prompt location:
/// the parser's span constructors build spans with no file, which this
/// completes, and the Lua crate's `make_internal_at_error` writes Rust locations.
///
/// An [`ErrorCode::Internal`] error comes back unchanged, so it keeps its
/// Rust location. Any other error that has a location keeps it, so the
/// first placement wins; only an empty file in it becomes `file`, since the
/// parser locates a failure before it knows the file. Otherwise a known
/// `line` becomes [`SourceLoc::line`] in `file`, and with no `line` the
/// error comes back unchanged.
#[must_use]
pub fn place(mut error: Error, file: &str, line: Option<NonZeroU32>) -> Error {
    if error.code == ErrorCode::Internal {
        return error;
    }
    match &mut error.at {
        Some(at) if at.file.is_empty() => file.clone_into(&mut at.file),
        Some(_) => {}
        None => error.at = line.map(|line| SourceLoc::line(file, line)),
    }
    error
}

/// Builds a failure with `code`, `message`, and the code's default prose.
#[must_use]
pub fn make_failure_error(code: ErrorCode, message: impl Into<String>) -> Error {
    Error::new(code, message, code.prose())
}

/// Gives `error` the fact `key` with `value`.
#[must_use]
pub fn with_fact(mut error: Error, key: ErrorFact, value: impl Into<serde_json::Value>) -> Error {
    error.facts.insert(key, value.into());
    error
}

/// Formats `at` as `{file}:{line}`: its file and start line, with no
/// column. This is the only code that formats a location as `file:line`.
#[must_use]
pub fn coordinates(at: &SourceLoc) -> String {
    format!("{}:{}", at.file, at.start_line)
}

/// The name of a fact. Each mirrors a field name in today's Lua error tables,
/// apart from `Limit`, `Section`, `Chain`, and `Run`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErrorFact {
    /// A file or store path, or a glob pattern, as a string.
    Path,
    /// The name the failure is about, such as a tool alias, a Pack id, or
    /// rejected input, as a string.
    Name,
    /// A task id, as a dotted string.
    Task,
    /// Task ids, as an array of dotted strings.
    Tasks,
    /// An edit's anchor text, as a string.
    Anchor,
    /// A count, such as anchor matches or prompt tokens, as an integer.
    Count,
    /// The limit that was hit, such as a context window or a depth cap, as an
    /// integer.
    Limit,
    /// The tag of the rule that was broken, as a string.
    Rule,
    /// The byte length of the valid UTF-8 prefix, as an integer.
    ValidUpTo,
    /// The tag of a sub-reason within the code, as a string.
    Reason,
    /// The model backend's finish reason, as a string.
    FinishReason,
    /// The section or prompt region the failure is in, as a string.
    Section,
    /// The chain the failure happened in, as a dotted string.
    Chain,
    /// The run id a recorder issued, as an integer.
    Run,
}

macro_rules! define_error_codes {
    ($(
        $(#[$meta:meta])*
        $variant:ident = $num:literal => $tag:literal, $prose:literal;
    )+) => {
        /// A stable failure code. Numbers group by family in hundreds: 1xx parse,
        /// 2xx Lua, 3xx tasks, 4xx model, 5xx tools, 6xx store, 7xx run, 8xx
        /// caller. A number is never reused. Store and model codes are named after
        /// the store and model failure kinds.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u16)]
        pub enum ErrorCode {
            $(
                $(#[$meta])*
                $variant = $num,
            )+
        }

        impl ErrorCode {
            /// Returns the code's number.
            #[must_use]
            pub const fn number(self) -> u16 {
                self as u16
            }

            /// Returns the code's stable tag: its name in snake_case, such as
            /// `not_found` or `rate_limited`. No two codes share a tag. Store and
            /// model codes are named after the store and model failure kinds.
            #[must_use]
            pub const fn tag(self) -> &'static str {
                match self {
                    $( ErrorCode::$variant => $tag, )+
                }
            }

            /// Parses a tag from [`ErrorCode::tag`] back into its code, so the two
            /// round-trip. Returns `None` for any other string.
            #[must_use]
            pub fn from_tag(tag: &str) -> Option<ErrorCode> {
                Some(match tag {
                    $( $tag => ErrorCode::$variant, )+
                    _ => return None,
                })
            }

            /// Returns the default text the model reads for this code: what went
            /// wrong and, when the model can act on it, what to do instead. It never
            /// names a file, a line, or an internal cause. A site with specifics
            /// writes its own. The text for a failure in the prompt itself speaks to
            /// a model fixing the prompt, and its site puts what failed in front,
            /// after the location only for a parse failure.
            #[must_use]
            pub const fn prose(self) -> &'static str {
                match self {
                    $( ErrorCode::$variant => $prose, )+
                }
            }
        }
    };
}

define_error_codes! {
    /// The frontmatter is missing, unclosed, not valid YAML, or breaks its
    /// schema.
    FrontmatterInvalid = 101 => "frontmatter_invalid",
        "The frontmatter is invalid. Fix the YAML between the `---` lines so it matches the \
         frontmatter schema.";
    /// The document structure is invalid, such as a heading that skips a
    /// level or a duplicate sibling section.
    StructureInvalid = 102 => "structure_invalid",
        "The prompt's headings are invalid. Give every section a non-empty name that is \
         unique among its siblings, and put every heading exactly one level below its \
         parent, with no heading above the level of the first one.";
    /// A `lua` fence is unclosed or breaks the strict fence rule.
    FenceInvalid = 103 => "fence_invalid",
        "A Lua code fence is malformed. Open it with exactly ```lua and close it with \
         exactly ```.";
    /// The prompt declares a `runvil:` major this build does not support.
    UnsupportedVersion = 105 => "unsupported_version",
        "The prompt declares a `runvil:` version this build does not support. Declare a \
         version it supports.";
    /// A value is missing, or failed to parse or validate, such as an id, a
    /// tag, a temperature, or a setting.
    InvalidValue = 106 => "invalid_value",
        "A value was missing or not valid. Check it against what the operation expects and \
         try again with a valid one.";

    /// Lua failed at runtime, or a call from Lua was refused.
    LuaRuntime = 201 => "lua_runtime",
        "The Lua code failed at runtime. Fix the code at this location.";
    /// A Lua region did not compile.
    LuaCompile = 202 => "lua_compile",
        "The Lua code does not compile. Fix the syntax at this location.";
    /// A Lua quota ran out, such as the `log()` event or byte budget.
    LuaQuota = 203 => "lua_quota",
        "The section logged more than its budget allows. Log less.";
    /// A `call`, `execute`, `tasks.spawn`, or `tasks.fanout` arm passed the
    /// call-depth cap.
    CallDepthExceeded = 204 => "call_depth_exceeded",
        "Calls nest deeper than the cap allows. Nest `call`, `execute`, `tasks.spawn`, and \
         `tasks.fanout` less deeply.";
    /// A `{{ }}` prose substitution failed.
    Substitution = 205 => "substitution",
        "A placeholder in the section's prose could not be filled. Fix the placeholder, or \
         set the value it reads before the prose is read.";

    /// A chain ended with tasks still live.
    TasksLive = 301 => "tasks_live",
        "The chain ended with tasks still running. Wait on or cancel every task the chain \
         spawns before it ends.";
    /// A task operation named a task the caller does not own.
    TaskNotOwned = 302 => "task_not_owned",
        "The task is not one this chain owns. Wait on, inspect, or cancel only the tasks \
         this chain spawned.";
    /// A wait named a task whose result was already delivered.
    TaskConsumed = 303 => "task_consumed",
        "The task's result was already delivered. Wait on each task only once.";
    /// A wait delivered a task its owner canceled.
    TaskCanceled = 304 => "task_canceled",
        "The task was canceled before it finished, so it has no result. Handle the \
         cancellation where the task is waited on.";

    /// The request exceeds the model's context window.
    ContextOverflow = 401 => "context_overflow",
        "The request is larger than the model's context window. Send less text and try again.";
    /// The model backend is limiting the request rate.
    RateLimited = 402 => "rate_limited",
        "The model backend is limiting the request rate. Wait, then try again.";
    /// The billing or usage quota is spent.
    QuotaExhausted = 403 => "quota_exhausted",
        "The model backend's usage quota is spent, so retrying will not work until it is \
         restored.";
    /// The model backend is temporarily at capacity.
    Overloaded = 404 => "overloaded",
        "The model backend is overloaded. Wait, then try again.";
    /// The provider declined the content on policy grounds.
    Refused = 405 => "refused",
        "The model backend refused the request on content policy grounds. Retrying the same \
         request will not work; change it instead.";
    /// The wait for a reply or the next chunk timed out.
    Timeout = 406 => "timeout",
        "The model backend did not answer in time. Try again.";
    /// The connection to the model backend failed or the stream broke.
    Transport = 407 => "transport",
        "The connection to the model backend failed. Try again.";
    /// The model backend reported a fault of its own.
    ServerError = 408 => "server_error",
        "The model backend reported a fault of its own. Try again.";
    /// The model backend refused the request for any other reason.
    Rejected = 409 => "rejected",
        "The model backend rejected the request. Retrying the same request will not work; \
         change it instead.";
    /// The reply was malformed or over the size limit.
    MalformedResponse = 410 => "malformed_response",
        "The model backend sent a reply that could not be understood. Try again.";
    /// The model's reply had no text and no tool calls.
    EmptyReply = 411 => "empty_reply",
        "The reply had no text and no tool calls. Reply with text or call a tool.";
    /// Model access is turned off or not configured.
    Unavailable = 412 => "unavailable",
        "Model access is turned off or not configured, so model calls will not work.";
    /// A tool call or completion was built from invalid parts.
    InvalidParts = 413 => "invalid_parts",
        "The tool call or completion was built from invalid parts, so it was not sent.";
    /// The context window overflowed and the compactor did not compact.
    ContextExhausted = 414 => "context_exhausted",
        "The conversation no longer fits the model's context window and could not be \
         shortened. Finish with what you have.";
    /// A model round found no current model.
    ModelRequired = 415 => "model_required",
        "The round has no model. Configure a model for the run (such as a default \
         binding), or pass a configured model handle.";

    /// The tool rejected the arguments it was given.
    ToolInvalidArguments = 501 => "tool_invalid_arguments",
        "The tool rejected its arguments. Check the tool's parameters and call it again with \
         valid arguments.";
    /// The tool's backend refused or failed the request.
    ToolBackend = 502 => "tool_backend",
        "The tool's backend failed or refused the request. Try again, or use a different tool.";
    /// The tool call failed at the transport layer.
    ToolTransport = 503 => "tool_transport",
        "The tool could not reach its backend. Try again.";
    /// The tool failed for any other reason.
    ToolOther = 504 => "tool_other",
        "The tool failed.";
    /// The model called a tool outside the section's offered sets.
    OutOfScopeTool = 505 => "out_of_scope_tool",
        "That tool is not offered here. Call only the tools you were offered.";
    /// A script `tools.call` named no tool in the run.
    UnboundTool = 506 => "unbound_tool",
        "No tool in this run has that id. Call a tool id from the run's catalog.";
    /// A script `tools.call` named a tool only a model may call.
    ModelOnlyTool = 507 => "model_only_tool",
        "Only a model may call that tool, so a script call to it will never work. Offer it \
         with `tools.offer` and let the model call it.";
    /// The tool-call loop reached its cap without a final reply.
    ToolLoopExhausted = 508 => "tool_loop_exhausted",
        "The tool-call limit was reached before a final reply. Stop calling tools and reply \
         with what you have.";
    /// A tool's model-facing schema did not build.
    ToolSchemaInvalid = 509 => "tool_schema_invalid",
        "A tool's model-facing schema did not build. Fix the tool's name or its parameter \
         schema.";
    /// A section's tool sets broke a rule of the merge that builds them.
    ToolSetsInvalid = 510 => "tool_sets_invalid",
        "The section's tool sets break a rule of the merge that builds them. Fix the offers, \
         or the render that answered them.";

    /// The path does not exist.
    NotFound = 601 => "not_found",
        "That path does not exist. Check the path, or list its directory to find the right \
         one.";
    /// The path already exists where creation required absence.
    AlreadyExists = 602 => "already_exists",
        "That path already exists. Use a different path, or remove the existing one first.";
    /// A directory operation named a non-directory.
    NotADirectory = 603 => "not_a_directory",
        "That path is not a directory. Use a directory path for this operation.";
    /// A file operation named a directory.
    IsADirectory = 604 => "is_a_directory",
        "That path is a directory. Use a file path for this operation.";
    /// A non-recursive removal named a directory that has entries.
    DirectoryNotEmpty = 605 => "directory_not_empty",
        "That directory is not empty. Remove it recursively, or empty it first.";
    /// Bytes that are not UTF-8 appeared where text was required.
    NotUtf8 = 606 => "not_utf8",
        "That file is not UTF-8 text, so it cannot be read as text.";
    /// The path or glob pattern is malformed or escapes the namespace root.
    InvalidPath = 607 => "invalid_path",
        "That path is not valid. Use a clean path with forward slashes, no empty \
         segments, and no `.` or `..` segments.";
    /// A line range was rejected.
    InvalidRange = 608 => "invalid_range",
        "That line range is not valid. Use 1-based start and end lines with start <= end, \
         and supply a start line when giving an end line.";
    /// An edit's anchor text was empty, absent, or found more than once.
    Anchor = 609 => "anchor",
        "The text to replace was empty, missing, or found more than once. Use text that \
         appears exactly once in the file.";
    /// The policy denied the operation.
    PermissionDenied = 610 => "permission_denied",
        "The policy does not allow that operation, so it will never work here.";
    /// The policy asked for an approval this layer never grants.
    ApprovalRequired = 611 => "approval_required",
        "That operation needs an approval that cannot be given here, so it will never work.";
    /// The run or tool call that owned the access has ended.
    ScopeEnded = 612 => "scope_ended",
        "The access for that operation has ended, so it will never work again.";
    /// The mount or backend that serves the path is read-only.
    ReadOnly = 613 => "read_only",
        "That path is read-only, so writing to it will never work. Write to a different path.";
    /// The path resolves outside its backend's root.
    OutsideRoot = 614 => "outside_root",
        "That path leads outside the allowed directory, so it will never work.";
    /// The operation would remove or replace the mounted root.
    RootProtected = 615 => "root_protected",
        "The root directory cannot be removed or replaced.";
    /// A two-path operation named paths that different mounts serve.
    CrossMount = 617 => "cross_mount",
        "Those paths are on different mounts, so this will never work. Use paths on the same \
         mount.";
    /// An operating-system I/O call failed.
    Io = 618 => "io",
        "The file operation failed. Try again.";
    /// The backend does not implement the operation.
    Unsupported = 619 => "unsupported",
        "That operation is not supported for this path.";
    /// The operation conflicts with another access's claim on the path.
    Conflict = 620 => "conflict",
        "Another operation is using that path at the same time. Try again after it finishes.";
    /// The backend failed for any other reason.
    Backend = 621 => "backend",
        "The file operation failed.";
    /// Two live executions claimed the same store path.
    Determinism = 622 => "determinism",
        "Two concurrent operations used the same store path, so the run stopped.";

    /// The environment falls short of what the prompt needs.
    RequirementsUnmet = 701 => "requirements_unmet",
        "The environment does not provide what the prompt needs. Supply the missing Packs or \
         models, or change what the prompt declares.";
    /// The run was canceled, or the call it waited on was dropped.
    Canceled = 702 => "canceled",
        "The operation was canceled.";
    /// An internal invariant broke; nothing the prompt can fix.
    Internal = 703 => "internal",
        "An internal error occurred. Retrying will not help.";
    /// No chain can move and the main chain is not
    /// waiting on its inbox: the run deadlocked. Wire
    /// name `stalled`; names the tasks waiting on their
    /// inboxes. A run code, beside `Internal`.
    Stalled = 704 => "stalled",
        "No chain can move, so the run stopped. Send each task that waits on its inbox the \
         message it waits for, or stop waiting on that task.";
    /// The arguments a prompt was given, by the run's caller or by the
    /// `execute` that runs it, are not a JSON object or do not match the
    /// prompt's `args:` declaration.
    ArgsInvalid = 705 => "args_invalid",
        "The arguments do not match what the prompt declares. Send one JSON object that \
         matches its declared arguments.";

    /// The run recorder failed to store a write.
    RecorderFailed = 801 => "recorder_failed",
        "The run could not be recorded, so it stopped.";
    /// A Plugin entry point did not open or load.
    PluginLoadFailed = 802 => "plugin_load_failed",
        "A plugin could not be loaded, so its tools are not available.";
}
