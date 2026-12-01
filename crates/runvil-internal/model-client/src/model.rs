//! Prompt-local model bindings: a binding's request settings, the set a
//! prompt fills, and the builders of a round's failure.
//!
//! The caller supplies its role map;
//! [`ModelSet`] holds the five roles filled from it for one prompt, and the
//! prompt's first step checks the requirements it declares against the model
//! that fills each role. `models.use` selects one binding for a section, and
//! a section that never calls it runs on the `default` role. A model-facing
//! section with no model fails with a model-binding failure surfaced through
//! the run error the caller receives.
//!
//! A failure's message and prose start as the code's fixed phrase. A failure
//! built from an HTTP status appends ` (status N)`, and a 401 or 403 is
//! `Unavailable` with `the model backend did not accept the credentials`.
//! Only `MalformedResponse`, `EmptyReply`, `Unavailable`, and `InvalidParts`
//! extend it with `: ` and text this repository's own code wrote. Provider
//! text never enters the prose; a broker appends it to the message only.

use std::num::NonZeroU32;

use runvil_types::error::{Error, ErrorCode, ErrorFact};
// `runvil-lua` names the model id through this path; the rest of the catalog
// vocabulary is imported from `runvil-types` directly.
pub use runvil_types::models::ModelId;
use runvil_types::models::{ModelInfo, ThinkingMode};
use serde_json::Value;

/// The specific an empty reply adds to its phrase when the reader dropped a
/// reasoning side channel that it could not use as answer text.
const REASONING_IGNORED: &str = "reasoning content was present but ignored";

/// The largest sampling temperature the backend accepts.
const TEMPERATURE_MAX: f64 = 2.0;

/// Returns the fixed phrase of a model code: one lowercase phrase written
/// for a model to read. Any other code returns its default prose.
#[must_use]
pub fn phrase(code: ErrorCode) -> &'static str {
    match code {
        ErrorCode::ContextOverflow => "the request is larger than the model's context window",
        ErrorCode::RateLimited => "the model backend is limiting the request rate",
        ErrorCode::QuotaExhausted => "the model backend says the usage quota is spent",
        ErrorCode::Overloaded => "the model backend is overloaded",
        ErrorCode::Refused => "the model backend refused the request on content policy grounds",
        ErrorCode::Timeout => "the model backend did not answer in time",
        ErrorCode::Transport => "the connection to the model backend failed",
        ErrorCode::ServerError => "the model backend reported a fault of its own",
        ErrorCode::Rejected => "the model backend rejected the request",
        ErrorCode::MalformedResponse => {
            "the model backend sent a reply that could not be understood"
        }
        ErrorCode::EmptyReply => "the model replied with no text and no tool calls",
        ErrorCode::Unavailable => "model access is turned off or not configured",
        ErrorCode::InvalidParts => "the completion was built from invalid parts",
        other => other.prose(),
    }
}

/// Builds the failure of a model round or a catalog fetch, with `message` as
/// both its message and its prose.
///
/// `code` is one of the model codes. The prose a model reads is the code's own
/// phrase from [`ErrorCode::prose`], extended with `message` when the failure
/// carries a specific fact, such as the provider's text or the field that was
/// refused.
#[must_use]
pub fn make_completion_error(code: ErrorCode, message: impl Into<String>) -> Error {
    let message = message.into();
    Error::new(code, message.clone(), message)
}

/// Builds an `EmptyReply` failure for a turn that carried no text and no tool
/// calls. Its text is the phrase, extended with `: reasoning content was
/// present but ignored` when `reasoning_present` says the turn's reasoning
/// side channel was dropped rather than used as answer text. A caller that
/// knows the backend's finish reason adds it as the `FinishReason` fact.
#[must_use]
pub fn make_empty_reply_error(reasoning_present: bool) -> Error {
    let base = phrase(ErrorCode::EmptyReply);
    if reasoning_present {
        make_completion_error(
            ErrorCode::EmptyReply,
            format!("{base}: {REASONING_IGNORED}"),
        )
    } else {
        make_completion_error(ErrorCode::EmptyReply, base)
    }
}

/// Builds a `ContextOverflow` failure with the token counts the provider
/// stated: the prompt tokens as the `Count` fact and the window as the
/// `Limit` fact. A count the provider omitted is absent.
#[must_use]
pub fn make_context_overflow_error(
    prompt_tokens: Option<u32>,
    window: Option<u32>,
    message: impl Into<String>,
) -> Error {
    let mut error = make_completion_error(ErrorCode::ContextOverflow, message);
    if let Some(tokens) = prompt_tokens {
        error.facts.insert(ErrorFact::Count, Value::from(tokens));
    }
    if let Some(window) = window {
        error.facts.insert(ErrorFact::Limit, Value::from(window));
    }
    error
}

/// Builds an `InvalidParts` failure naming which part was refused.
pub(crate) fn make_invalid_parts_error(part: impl std::fmt::Display) -> Error {
    make_completion_error(
        ErrorCode::InvalidParts,
        format!("{}: {part}", phrase(ErrorCode::InvalidParts)),
    )
}

/// A validated sampling temperature: finite and within `[0.0, 2.0]`.
///
/// A temperature enters a request only as a `Temperature`, so the backend
/// receives only valid temperatures. Being finite, it compares as a total
/// equivalence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperature(f64);

impl Eq for Temperature {}

impl Temperature {
    /// Builds a temperature from a finite `value` within `[0.0, 2.0]`.
    ///
    /// # Errors
    /// Returns an [`InvalidValue`](ErrorCode::InvalidValue) error with the
    /// reason `not_finite` when `value` is `NaN` or an infinity, or
    /// `out_of_range` when it falls outside `[0.0, 2.0]`.
    pub fn new(value: f64) -> std::result::Result<Temperature, Error> {
        if !value.is_finite() {
            return Err(make_invalid_temperature_error(
                "not_finite",
                "temperature must be finite".to_owned(),
            ));
        }
        if !(0.0..=TEMPERATURE_MAX).contains(&value) {
            return Err(make_invalid_temperature_error(
                "out_of_range",
                format!("temperature {value} is outside the supported range [0.0, 2.0]"),
            ));
        }
        Ok(Temperature(value))
    }

    /// Returns the validated value.
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }
}

/// The error for a rejected temperature: an `InvalidValue` that names the
/// `temperature` setting, with the broken rule as its reason.
fn make_invalid_temperature_error(reason: &'static str, message: String) -> Error {
    let mut error = Error::new(
        ErrorCode::InvalidValue,
        message,
        "The temperature must be a finite number from 0.0 to 2.0. Use a value in that range.",
    );
    error
        .facts
        .insert(ErrorFact::Name, Value::from("temperature"));
    error.facts.insert(ErrorFact::Reason, Value::from(reason));
    error
}

/// The fixed request settings that a model binding applies to every completion.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ModelInvocation {
    /// The sampling temperature, when the binding's builder or a `models.use`
    /// option set one.
    ///
    /// It is a validated [`Temperature`], so the binding and the request carry
    /// only finite values within `[0.0, 2.0]`.
    pub temperature: Option<Temperature>,
    /// The maximum number of tokens to generate, when the binding's builder or
    /// a `models.use` option set a cap.
    ///
    /// The cap is at least one, so it always allows some output.
    /// `models.use` rejects a zero cap when it is called.
    pub max_tokens: Option<NonZeroU32>,
    /// The thinking switch, sent as `chat_template_kwargs.enable_thinking`,
    /// when set.
    pub thinking: Option<bool>,
}

impl ModelInvocation {
    /// Builds settings that set no temperature, token cap, or thinking
    /// switch.
    #[must_use]
    pub fn new() -> ModelInvocation {
        ModelInvocation::default()
    }

    /// Sets the sampling temperature.
    #[must_use]
    pub fn with_temperature(mut self, temperature: Option<Temperature>) -> ModelInvocation {
        self.temperature = temperature;
        self
    }

    /// Sets the maximum number of tokens to generate.
    #[must_use]
    pub fn with_max_tokens(mut self, max_tokens: Option<NonZeroU32>) -> ModelInvocation {
        self.max_tokens = max_tokens;
        self
    }

    /// Sets the thinking switch.
    #[must_use]
    pub fn with_thinking(mut self, thinking: Option<bool>) -> ModelInvocation {
        self.thinking = thinking;
        self
    }
}

/// A prompt-local alias bound to one model and its fixed request settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelBinding {
    alias: String,
    description: String,
    id: ModelId,
    invocation: ModelInvocation,
    context: NonZeroU32,
    /// The model's provider id, when the catalog names one.
    provider: Option<String>,
    /// The catalog's description of the bound model, when the binding was
    /// filled from the catalog.
    catalog: Option<ModelInfo>,
}

impl ModelBinding {
    /// Builds a binding from every part a resolved model requires.
    ///
    /// The `context` window is a required argument of at least one token, so a
    /// binding is always complete once built.
    #[must_use]
    pub fn new(
        alias: impl Into<String>,
        description: impl Into<String>,
        id: ModelId,
        invocation: ModelInvocation,
        context: NonZeroU32,
    ) -> Self {
        Self {
            alias: alias.into(),
            description: description.into(),
            id,
            invocation,
            context,
            provider: None,
            catalog: None,
        }
    }

    /// Sets the provider id for a binding built without catalog info. A held
    /// catalog's provider wins.
    #[must_use]
    pub fn with_provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    /// Sets the catalog's description of the bound model, which
    /// [`render_info`](Self::render_info) returns.
    #[must_use]
    pub fn with_catalog_info(mut self, info: ModelInfo) -> Self {
        self.catalog = Some(info);
        self
    }

    /// Replaces the binding's request settings.
    #[must_use]
    pub fn with_invocation(mut self, invocation: ModelInvocation) -> Self {
        self.invocation = invocation;
        self
    }

    /// Returns the exact prompt-local alias.
    #[must_use]
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// Returns the description of the bound model.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Returns the stable identity of the bound model.
    #[must_use]
    pub fn id(&self) -> &ModelId {
        &self.id
    }

    /// Returns the binding's request settings.
    #[must_use]
    pub fn invocation(&self) -> &ModelInvocation {
        &self.invocation
    }

    /// Returns the catalog context window size in tokens (always at least one).
    #[must_use]
    pub fn context(&self) -> NonZeroU32 {
        self.context
    }

    /// Returns the provider id, or `None` when neither a held catalog nor the
    /// binding's own field names one.
    ///
    /// A held catalog's provider wins, because the catalog is the record the
    /// binding was filled from.
    #[must_use]
    pub fn provider(&self) -> Option<&str> {
        self.catalog
            .as_ref()
            .and_then(ModelInfo::provider)
            .or(self.provider.as_deref())
    }

    /// Returns the model info a section entry's render receives for this
    /// binding: the catalog's, when the binding holds it, or else one built
    /// from the binding's id, description, context window, and provider
    /// that claims [`ThinkingMode::Never`], the claim that asks least of
    /// the model.
    #[must_use]
    pub fn render_info(&self) -> ModelInfo {
        if let Some(info) = &self.catalog {
            return info.clone();
        }
        let info = ModelInfo::new(
            self.id.clone(),
            self.description.clone(),
            self.context,
            ThinkingMode::Never,
        );
        match self.provider() {
            Some(provider) => info.with_provider(provider.to_owned()),
            None => info,
        }
    }

    /// Builds the [`CompletionOptions`] for a completion made under this
    /// binding, from the model's name and the binding's request settings.
    #[must_use]
    pub fn completion_options(&self) -> CompletionOptions {
        CompletionOptions::new(self.id.name()).with_invocation(self.invocation.clone())
    }
}

/// Per-call settings merged into a chat-completions request body.
///
/// Build one with [`CompletionOptions::new`] and its `with_*` setters.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CompletionOptions {
    /// The caller-facing model name sent on the wire.
    model: String,
    /// Every request setting the options apply, held as one value so the
    /// getters and the setters cannot disagree.
    invocation: ModelInvocation,
}

impl CompletionOptions {
    /// Builds options for `model`, with the temperature, token cap, and
    /// thinking switch set to `None`.
    #[must_use]
    pub fn new(model: impl Into<String>) -> CompletionOptions {
        CompletionOptions {
            model: model.into(),
            invocation: ModelInvocation::new(),
        }
    }

    /// Sets the sampling temperature after validating it is finite and within
    /// the backend-supported range `[0.0, 2.0]`.
    ///
    /// # Errors
    /// Returns the [`InvalidValue`](ErrorCode::InvalidValue) error of
    /// [`Temperature::new`] when `temperature` is `NaN` or an infinity, or
    /// falls outside `[0.0, 2.0]`, so only a valid temperature is sent.
    pub fn with_temperature(
        mut self,
        temperature: f64,
    ) -> std::result::Result<CompletionOptions, Error> {
        self.invocation.temperature = Some(Temperature::new(temperature)?);
        Ok(self)
    }

    /// Sets the maximum number of tokens to generate.
    ///
    /// The cap is a [`NonZeroU32`], so it always allows some output.
    #[must_use]
    pub fn with_max_tokens(mut self, max_tokens: NonZeroU32) -> CompletionOptions {
        self.invocation.max_tokens = Some(max_tokens);
        self
    }

    /// Sets the thinking switch, sent as `chat_template_kwargs.enable_thinking`.
    #[must_use]
    pub fn with_thinking(mut self, thinking: bool) -> CompletionOptions {
        self.invocation.thinking = Some(thinking);
        self
    }

    /// Replaces the request settings the options carry.
    ///
    /// A binding passes its own frozen [`ModelInvocation`] here, so the
    /// options apply exactly the settings the binding holds.
    #[must_use]
    pub fn with_invocation(mut self, invocation: ModelInvocation) -> CompletionOptions {
        self.invocation = invocation;
        self
    }

    /// Replaces the model name sent in the request and keeps every other
    /// setting.
    ///
    /// When the caller serves a request with a substitute for the bound model,
    /// it sets the substitute's name here so the request names it.
    #[must_use]
    pub fn with_model(mut self, model: impl Into<String>) -> CompletionOptions {
        self.model = model.into();
        self
    }

    /// Returns the caller-facing model name sent in the request.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Returns the request settings the options apply.
    #[must_use]
    pub fn invocation(&self) -> &ModelInvocation {
        &self.invocation
    }

    /// Returns the sampling temperature, when one was set.
    #[must_use]
    pub fn temperature(&self) -> Option<Temperature> {
        self.invocation.temperature
    }

    /// Returns the maximum number of tokens to generate, when a cap was set.
    #[must_use]
    pub fn max_tokens(&self) -> Option<NonZeroU32> {
        self.invocation.max_tokens
    }

    /// Returns the `enable_thinking` switch, when it was set.
    #[must_use]
    pub fn thinking(&self) -> Option<bool> {
        self.invocation.thinking
    }
}

/// One prompt's model set: the five role bindings that prompt builds, shared
/// unchanged by its section VMs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelSet {
    /// The bindings in the order they were pushed.
    bindings: Vec<ModelBinding>,
}

impl ModelSet {
    /// Returns bindings in the order they were pushed.
    #[must_use]
    pub fn bindings(&self) -> &[ModelBinding] {
        &self.bindings
    }

    /// Returns the binding for `alias`, if the set holds one.
    #[must_use]
    pub fn binding(&self, alias: &str) -> Option<&ModelBinding> {
        self.bindings.iter().find(|binding| binding.alias == alias)
    }

    /// Appends `binding` after every binding already in the set.
    pub fn push(&mut self, binding: ModelBinding) {
        self.bindings.push(binding);
    }
}

#[cfg(test)]
#[path = "model-tests.rs"]
mod tests;
