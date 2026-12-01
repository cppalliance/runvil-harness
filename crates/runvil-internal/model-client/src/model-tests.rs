//! Tests for model bindings, invocation identity, and the failure vocabulary.

use std::num::NonZeroU32;

use super::*;

const ALL_CODES: [ErrorCode; 13] = [
    ErrorCode::ContextOverflow,
    ErrorCode::RateLimited,
    ErrorCode::QuotaExhausted,
    ErrorCode::Overloaded,
    ErrorCode::Refused,
    ErrorCode::Timeout,
    ErrorCode::Transport,
    ErrorCode::ServerError,
    ErrorCode::Rejected,
    ErrorCode::MalformedResponse,
    ErrorCode::EmptyReply,
    ErrorCode::Unavailable,
    ErrorCode::InvalidParts,
];

fn ctx(window: u32) -> NonZeroU32 {
    NonZeroU32::new(window).expect("test context window is non-zero")
}

fn gateway_id(name: &str) -> ModelId {
    ModelId::gateway(name).expect("test model alias is valid")
}

fn binding(alias: &str) -> ModelBinding {
    ModelBinding::new(
        alias,
        "a model",
        gateway_id(alias),
        ModelInvocation::new(),
        ctx(8_192),
    )
}

#[track_caller]
fn window(tokens: u32) -> NonZeroU32 {
    NonZeroU32::new(tokens).expect("a fixture window is non-zero")
}

#[test]
fn each_code_tags_as_its_snake_case_name() {
    let tags: Vec<&str> = ALL_CODES.iter().map(|code| code.tag()).collect();
    assert_eq!(
        tags,
        [
            "context_overflow",
            "rate_limited",
            "quota_exhausted",
            "overloaded",
            "refused",
            "timeout",
            "transport",
            "server_error",
            "rejected",
            "malformed_response",
            "empty_reply",
            "unavailable",
            "invalid_parts",
        ]
    );
}

#[test]
fn each_code_has_its_fixed_phrase() {
    let phrases = [
        (
            ErrorCode::ContextOverflow,
            "the request is larger than the model's context window",
        ),
        (
            ErrorCode::RateLimited,
            "the model backend is limiting the request rate",
        ),
        (
            ErrorCode::QuotaExhausted,
            "the model backend says the usage quota is spent",
        ),
        (ErrorCode::Overloaded, "the model backend is overloaded"),
        (
            ErrorCode::Refused,
            "the model backend refused the request on content policy grounds",
        ),
        (
            ErrorCode::Timeout,
            "the model backend did not answer in time",
        ),
        (
            ErrorCode::Transport,
            "the connection to the model backend failed",
        ),
        (
            ErrorCode::ServerError,
            "the model backend reported a fault of its own",
        ),
        (
            ErrorCode::Rejected,
            "the model backend rejected the request",
        ),
        (
            ErrorCode::MalformedResponse,
            "the model backend sent a reply that could not be understood",
        ),
        (
            ErrorCode::EmptyReply,
            "the model replied with no text and no tool calls",
        ),
        (
            ErrorCode::Unavailable,
            "model access is turned off or not configured",
        ),
        (
            ErrorCode::InvalidParts,
            "the completion was built from invalid parts",
        ),
    ];
    assert_eq!(phrases.len(), ALL_CODES.len());
    for (code, text) in phrases {
        assert_eq!(phrase(code), text, "phrase of {code:?}");
    }
}

#[test]
fn a_code_outside_the_model_family_phrases_as_its_default_prose() {
    for code in [
        ErrorCode::NotFound,
        ErrorCode::ContextExhausted,
        ErrorCode::LuaRuntime,
    ] {
        assert_eq!(phrase(code), code.prose(), "phrase of {code:?}");
    }
}

#[test]
fn completion_error_uses_the_message_as_both_texts_and_adds_nothing_else() {
    let error = make_completion_error(ErrorCode::Rejected, "the message");
    assert_eq!(error.code, ErrorCode::Rejected);
    assert_eq!(error.message, "the message");
    assert_eq!(error.prose, "the message");
    assert_eq!(error.to_string(), "the message");
    assert_eq!(error.at, None);
    assert!(error.facts.is_empty());
}

#[test]
fn context_overflow_holds_the_counts_it_was_given_as_facts() {
    let both = make_context_overflow_error(Some(10), Some(8), "too big");
    assert_eq!(both.code, ErrorCode::ContextOverflow);
    assert_eq!(
        (both.message.as_str(), both.prose.as_str()),
        ("too big", "too big")
    );
    assert_eq!(both.facts.get(&ErrorFact::Count), Some(&Value::from(10)));
    assert_eq!(both.facts.get(&ErrorFact::Limit), Some(&Value::from(8)));

    let prompt_only = make_context_overflow_error(Some(10), None, "too big");
    assert_eq!(
        prompt_only.facts.get(&ErrorFact::Count),
        Some(&Value::from(10))
    );
    assert_eq!(prompt_only.facts.get(&ErrorFact::Limit), None);

    let neither = make_context_overflow_error(None, None, "too big");
    assert_eq!(neither.code, ErrorCode::ContextOverflow);
    assert!(neither.facts.is_empty());
}

#[test]
fn a_timeout_and_a_transport_failure_keep_their_cause_out_of_the_prose() {
    let timed_out = make_completion_error(
        ErrorCode::Timeout,
        "the model backend did not answer in time",
    )
    .with_cause(&std::io::Error::new(
        std::io::ErrorKind::TimedOut,
        "deadline",
    ));
    assert_eq!(timed_out.code, ErrorCode::Timeout);
    assert_eq!(
        timed_out.message,
        "the model backend did not answer in time: deadline"
    );
    assert_eq!(timed_out.prose, "the model backend did not answer in time");

    let refused = make_completion_error(
        ErrorCode::Transport,
        "the connection to the model backend failed",
    )
    .with_cause(&std::io::Error::other("connection refused"));
    assert_eq!(refused.code, ErrorCode::Transport);
    assert!(refused.message.contains("connection refused"));
    assert!(!refused.prose.contains("connection refused"));
}

#[test]
fn a_phrased_failure_shows_only_the_fixed_phrase() {
    for code in ALL_CODES {
        let error = make_completion_error(code, phrase(code));
        assert_eq!(error.code, code);
        assert_eq!(error.to_string(), phrase(code));
        assert_eq!(error.prose, phrase(code));
        assert!(error.facts.is_empty());
    }
}

#[test]
fn a_specific_extends_the_phrase_after_a_colon_in_both_texts() {
    let refused = make_invalid_parts_error("tool call id was blank");
    assert_eq!(refused.code, ErrorCode::InvalidParts);
    assert_eq!(
        refused.prose,
        "the completion was built from invalid parts: tool call id was blank"
    );
}

#[test]
fn the_shared_empty_reply_owner_builds_the_phrase_and_the_reasoning_specific() {
    // One owner for the empty-reply text: the bare phrase when the turn
    // carried no reasoning, and the phrase plus the reasoning-ignored
    // specific when one was dropped. The finish reason is the caller's fact.
    let plain = make_empty_reply_error(false);
    assert_eq!(plain.code, ErrorCode::EmptyReply);
    assert_eq!(plain.to_string(), phrase(ErrorCode::EmptyReply));
    assert_eq!(plain.prose, phrase(ErrorCode::EmptyReply));
    assert_eq!(plain.facts.get(&ErrorFact::FinishReason), None);

    let reasoned = make_empty_reply_error(true);
    let expected = format!(
        "{}: reasoning content was present but ignored",
        phrase(ErrorCode::EmptyReply)
    );
    assert_eq!(reasoned.code, ErrorCode::EmptyReply);
    assert_eq!(reasoned.message, expected);
    assert_eq!(reasoned.prose, expected);
    assert!(reasoned.facts.is_empty());
}

#[test]
fn a_model_set_compares_as_a_total_equivalence() {
    fn assert_eq_impl<T: Eq>() {}
    assert_eq_impl::<Temperature>();
    assert_eq_impl::<ModelInvocation>();
    assert_eq_impl::<ModelBinding>();
    assert_eq_impl::<ModelSet>();
}

#[test]
fn render_info_returns_the_catalog_info_a_binding_holds_through_with_invocation() {
    let info = ModelInfo::new(
        ModelId::gateway("catalog-model").expect("a fixture model id"),
        "The catalog's description",
        window(65_536),
        ThinkingMode::Switchable,
    )
    .with_provider("acme");
    let binding = ModelBinding::new(
        "writer",
        "The role's description",
        info.id().clone(),
        ModelInvocation::new(),
        window(4096),
    )
    .with_catalog_info(info.clone());
    assert_eq!(binding.render_info(), info);
    let used = binding.with_invocation(ModelInvocation::new().with_thinking(Some(true)));
    assert_eq!(
        used.render_info(),
        info,
        "new request settings keep the catalog info"
    );
}

#[test]
fn a_binding_built_with_new_renders_a_never_thinking_info_from_its_own_parts() {
    let id = ModelId::gateway("raw-model").expect("a fixture model id");
    let bare = ModelBinding::new(
        "raw-model",
        "raw-model",
        id.clone(),
        ModelInvocation::new(),
        window(8192),
    );
    let expected = ModelInfo::new(id, "raw-model", window(8192), ThinkingMode::Never);
    assert_eq!(bare.render_info(), expected);
    assert_eq!(
        bare.with_provider("acme").render_info(),
        expected.with_provider("acme"),
        "the fallback names the binding's provider"
    );
}

#[test]
fn provider_prefers_the_catalog_and_falls_back_to_the_field() {
    let info = ModelInfo::new(
        ModelId::gateway("catalog-model").expect("a fixture model id"),
        "The catalog's description",
        window(65_536),
        ThinkingMode::Switchable,
    )
    .with_provider("acme");
    let from_catalog = ModelBinding::new(
        "writer",
        "The role's description",
        info.id().clone(),
        ModelInvocation::new(),
        window(4096),
    )
    .with_catalog_info(info.clone());
    assert_eq!(
        from_catalog.provider(),
        Some("acme"),
        "a held catalog's provider answers even when with_provider was never called"
    );
    let from_field = ModelBinding::new(
        "writer",
        "The role's description",
        ModelId::gateway("field-model").expect("a fixture model id"),
        ModelInvocation::new(),
        window(4096),
    )
    .with_provider("acme");
    assert_eq!(
        from_field.provider(),
        Some("acme"),
        "a catalog-less binding still reports the provider its setter stored"
    );
    let both = ModelBinding::new(
        "writer",
        "The role's description",
        ModelId::gateway("both-model").expect("a fixture model id"),
        ModelInvocation::new(),
        window(4096),
    )
    .with_provider("field-provider")
    .with_catalog_info(info);
    assert_eq!(
        both.provider(),
        Some("acme"),
        "the catalog outranks the field when a binding holds both, the order the accessor's docs state"
    );
}

#[test]
fn completion_options_reports_the_invocation_it_holds() {
    let set = CompletionOptions::new("analyst")
        .with_temperature(0.2)
        .expect("0.2 is valid")
        .with_thinking(true);
    let invocation = set.invocation();
    assert_eq!(
        invocation.temperature,
        Some(Temperature::new(0.2).expect("0.2 is valid")),
        "the held invocation carries the temperature the setter validated"
    );
    assert_eq!(
        invocation.thinking,
        Some(true),
        "the held invocation carries the thinking switch the setter stored"
    );
    assert_eq!(
        set.temperature(),
        invocation.temperature,
        "the getter and the held invocation cannot disagree on temperature"
    );
    assert_eq!(
        set.thinking(),
        invocation.thinking,
        "the getter and the held invocation cannot disagree on thinking"
    );
}

#[test]
fn with_temperature_rejects_non_finite_and_out_of_range() {
    let base = || CompletionOptions::new("m");
    let reason = |temperature: f64| {
        let error = base()
            .with_temperature(temperature)
            .expect_err("the temperature must be rejected");
        assert_eq!(error.code, ErrorCode::InvalidValue);
        assert_eq!(
            error.facts.get(&ErrorFact::Name),
            Some(&Value::from("temperature"))
        );
        assert!(!error.prose.contains(&error.message), "{error:?}");
        error.facts.get(&ErrorFact::Reason).cloned()
    };
    assert_eq!(reason(f64::NAN), Some(Value::from("not_finite")));
    assert_eq!(reason(f64::INFINITY), Some(Value::from("not_finite")));
    assert_eq!(reason(-0.1), Some(Value::from("out_of_range")));
    assert_eq!(reason(2.5), Some(Value::from("out_of_range")));
    assert_eq!(
        base()
            .with_temperature(2.5)
            .expect_err("2.5 is out of range")
            .message,
        "temperature 2.5 is outside the supported range [0.0, 2.0]"
    );
    // The range endpoints and an interior value are accepted.
    assert_eq!(
        base()
            .with_temperature(0.0)
            .expect("0.0 is valid")
            .temperature()
            .map(Temperature::get),
        Some(0.0)
    );
    assert_eq!(
        base()
            .with_temperature(TEMPERATURE_MAX)
            .expect("2.0 is valid")
            .temperature()
            .map(Temperature::get),
        Some(TEMPERATURE_MAX)
    );
    assert_eq!(
        base()
            .with_temperature(0.7)
            .expect("0.7 is valid")
            .temperature()
            .map(Temperature::get),
        Some(0.7)
    );
}

#[test]
fn same_weights_different_invocation_compare_unequal() {
    let id = gateway_id("analyst");
    let a = ModelBinding::new(
        "cool",
        "careful analysis",
        id.clone(),
        ModelInvocation::new()
            .with_temperature(Some(Temperature::new(0.0).expect("0.0 is valid")))
            .with_thinking(Some(false)),
        ctx(131_072),
    );
    let b = ModelBinding::new(
        "warm",
        "careful analysis",
        id,
        ModelInvocation::new()
            .with_temperature(Some(Temperature::new(0.7).expect("0.7 is valid")))
            .with_thinking(Some(false)),
        ctx(131_072),
    );
    assert_eq!(a.id(), b.id());
    assert_ne!(a.invocation(), b.invocation());
}

#[test]
fn a_new_invocation_sets_nothing_and_each_setter_sets_its_field() {
    let bare = ModelInvocation::new();
    assert_eq!(bare, ModelInvocation::default());
    assert_eq!(
        (bare.temperature, bare.max_tokens, bare.thinking),
        (None, None, None)
    );
    let cap = NonZeroU32::new(256).expect("256 is non-zero");
    let set = ModelInvocation::new()
        .with_temperature(Some(Temperature::new(0.2).expect("0.2 is valid")))
        .with_max_tokens(Some(cap))
        .with_thinking(Some(true));
    assert_eq!(set.temperature.map(Temperature::get), Some(0.2));
    assert_eq!(set.max_tokens, Some(cap));
    assert_eq!(set.thinking, Some(true));
}

#[test]
fn binding_construction_is_atomic_with_context() {
    let binding = ModelBinding::new(
        "remote",
        "a remote model",
        gateway_id("remote"),
        ModelInvocation::new(),
        ctx(64_000),
    );
    let opts = binding.completion_options();
    assert_eq!(opts.model(), "remote");
    assert_eq!(binding.context().get(), 64_000);
}

#[test]
fn a_model_set_grows_by_push_and_finds_a_binding_by_alias() {
    let mut set = ModelSet::default();
    assert!(set.bindings().is_empty());
    assert_eq!(set.binding("default"), None);
    set.push(binding("default"));
    set.push(binding("strong"));
    assert_eq!(
        set.bindings()
            .iter()
            .map(ModelBinding::alias)
            .collect::<Vec<_>>(),
        ["default", "strong"],
        "push keeps the order bindings were added"
    );
    assert_eq!(
        set.binding("strong").map(ModelBinding::alias),
        Some("strong")
    );
    assert_eq!(set.binding("fast"), None);
    let mut expected = ModelSet::default();
    expected.push(binding("default"));
    expected.push(binding("strong"));
    assert_eq!(set, expected);
}

#[test]
fn completion_options_read_back_every_field_they_were_built_with() {
    let bare = CompletionOptions::new("analyst");
    assert_eq!(bare.model(), "analyst");
    assert_eq!(bare.temperature(), None);
    assert_eq!(bare.max_tokens(), None);
    assert_eq!(bare.thinking(), None);

    let set = CompletionOptions::new("analyst")
        .with_temperature(0.2)
        .expect("0.2 is valid")
        .with_max_tokens(NonZeroU32::new(256).expect("256 is non-zero"))
        .with_thinking(false);
    assert_eq!(set.model(), "analyst");
    assert_eq!(set.temperature().map(Temperature::get), Some(0.2));
    assert_eq!(set.max_tokens(), NonZeroU32::new(256));
    assert_eq!(set.thinking(), Some(false));
}

#[test]
fn with_model_replaces_the_model_name_and_keeps_every_other_field() {
    let picked = CompletionOptions::new("bound")
        .with_temperature(0.2)
        .expect("0.2 is valid")
        .with_max_tokens(NonZeroU32::new(256).expect("256 is non-zero"))
        .with_thinking(true)
        .with_model("picked");
    assert_eq!(picked.model(), "picked");
    assert_eq!(picked.temperature().map(Temperature::get), Some(0.2));
    assert_eq!(picked.max_tokens(), NonZeroU32::new(256));
    assert_eq!(picked.thinking(), Some(true));
}
