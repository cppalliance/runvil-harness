//! Tests for model bindings, invocation identity, and the failure vocabulary.

use std::num::NonZeroU32;

use super::*;

const MODEL_CODES: &[(ErrorCode, &str, &str)] = &[
    (
        ErrorCode::ContextOverflow,
        "context_overflow",
        "the request is larger than the model's context window",
    ),
    (
        ErrorCode::RateLimited,
        "rate_limited",
        "the model backend is limiting the request rate",
    ),
    (
        ErrorCode::QuotaExhausted,
        "quota_exhausted",
        "the model backend says the usage quota is spent",
    ),
    (
        ErrorCode::Overloaded,
        "overloaded",
        "the model backend is overloaded",
    ),
    (
        ErrorCode::Refused,
        "refused",
        "the model backend refused the request on content policy grounds",
    ),
    (
        ErrorCode::Timeout,
        "timeout",
        "the model backend did not answer in time",
    ),
    (
        ErrorCode::Transport,
        "transport",
        "the connection to the model backend failed",
    ),
    (
        ErrorCode::ServerError,
        "server_error",
        "the model backend reported a fault of its own",
    ),
    (
        ErrorCode::Rejected,
        "rejected",
        "the model backend rejected the request",
    ),
    (
        ErrorCode::MalformedResponse,
        "malformed_response",
        "the model backend sent a reply that could not be understood",
    ),
    (
        ErrorCode::EmptyReply,
        "empty_reply",
        "the model replied with no text and no tool calls",
    ),
    (
        ErrorCode::Unavailable,
        "unavailable",
        "model access is turned off or not configured",
    ),
    (
        ErrorCode::InvalidParts,
        "invalid_parts",
        "the completion was built from invalid parts",
    ),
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
fn each_model_code_has_its_tag_fixed_phrase_and_phrased_failure() {
    for &(code, tag, text) in MODEL_CODES {
        assert_eq!(code.tag(), tag, "tag of {code:?}");
        assert_eq!(phrase(code), text, "phrase of {code:?}");
        let error = make_completion_error(code, phrase(code));
        assert_eq!(error.code, code);
        assert_eq!(error.message, text);
        assert_eq!(error.prose, text);
        assert_eq!(error.to_string(), text);
        assert_eq!(error.at, None);
        assert!(error.facts.is_empty());
    }
    for code in [
        ErrorCode::NotFound,
        ErrorCode::ContextExhausted,
        ErrorCode::LuaRuntime,
    ] {
        assert_eq!(phrase(code), code.prose(), "phrase of {code:?}");
    }
}

#[test]
fn completion_error_builders_set_phrases_specifics_causes_and_facts() {
    for (tokens, limit) in [
        (Some(10), Some(8)),
        (Some(10), None),
        (None, Some(8)),
        (None, None),
    ] {
        let err = make_context_overflow_error(tokens, limit, "too big");
        assert_eq!(err.code, ErrorCode::ContextOverflow);
        assert_eq!(
            (err.message.as_str(), err.prose.as_str()),
            ("too big", "too big")
        );
        assert_eq!(
            err.facts.get(&ErrorFact::Count),
            tokens.map(Value::from).as_ref()
        );
        assert_eq!(
            err.facts.get(&ErrorFact::Limit),
            limit.map(Value::from).as_ref()
        );
    }

    for (code, cause_text) in [
        (ErrorCode::Timeout, "deadline"),
        (ErrorCode::Transport, "connection refused"),
    ] {
        let base = phrase(code);
        let err = make_completion_error(code, base).with_cause(&std::io::Error::other(cause_text));
        assert_eq!(err.code, code);
        assert_eq!(err.message, format!("{base}: {cause_text}"));
        assert_eq!(err.prose, base);
    }

    let invalid = make_invalid_parts_error("tool call id was blank");
    assert_eq!(invalid.code, ErrorCode::InvalidParts);
    assert_eq!(
        invalid.prose,
        "the completion was built from invalid parts: tool call id was blank"
    );

    let plain = make_empty_reply_error(false);
    assert_eq!(plain.code, ErrorCode::EmptyReply);
    assert_eq!(plain.to_string(), phrase(ErrorCode::EmptyReply));
    assert_eq!(plain.prose, phrase(ErrorCode::EmptyReply));
    assert!(plain.facts.is_empty());

    let reasoned = make_empty_reply_error(true);
    let expected = format!(
        "{}: reasoning content was present but ignored",
        phrase(ErrorCode::EmptyReply)
    );
    assert_eq!(reasoned.code, ErrorCode::EmptyReply);
    assert_eq!(
        (reasoned.message.as_str(), reasoned.prose.as_str()),
        (expected.as_str(), expected.as_str())
    );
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
fn completion_options_and_invocation_builders_read_back_every_field() {
    let bare = ModelInvocation::new();
    assert_eq!(bare, ModelInvocation::default());
    assert_eq!(
        (bare.temperature, bare.max_tokens, bare.thinking),
        (None, None, None)
    );
    let bare_opts = CompletionOptions::new("analyst");
    assert_eq!(bare_opts.model(), "analyst");
    assert_eq!(bare_opts.invocation(), &bare);

    let cap = NonZeroU32::new(256).expect("256 is non-zero");
    let set = CompletionOptions::new("analyst")
        .with_temperature(0.2)
        .expect("0.2 is valid")
        .with_max_tokens(cap)
        .with_thinking(true);
    let expected_inv = ModelInvocation::new()
        .with_temperature(Some(Temperature::new(0.2).expect("0.2 is valid")))
        .with_max_tokens(Some(cap))
        .with_thinking(Some(true));
    assert_eq!(set.invocation(), &expected_inv);
    assert_eq!(set.temperature(), expected_inv.temperature);
    assert_eq!(set.max_tokens(), expected_inv.max_tokens);
    assert_eq!(set.thinking(), expected_inv.thinking);

    let picked = set.with_thinking(false).with_model("picked");
    assert_eq!(picked.model(), "picked");
    assert_eq!(picked.temperature().map(Temperature::get), Some(0.2));
    assert_eq!(picked.max_tokens(), Some(cap));
    assert_eq!(picked.thinking(), Some(false));
}

#[test]
fn with_temperature_rejects_non_finite_and_out_of_range() {
    let base = || CompletionOptions::new("m");
    for (bad, reason) in [
        (f64::NAN, "not_finite"),
        (f64::INFINITY, "not_finite"),
        (f64::NEG_INFINITY, "not_finite"),
        (-0.1, "out_of_range"),
        (2.5, "out_of_range"),
    ] {
        let error = base()
            .with_temperature(bad)
            .expect_err("the temperature must be rejected");
        assert_eq!(error.code, ErrorCode::InvalidValue);
        assert_eq!(
            error.facts.get(&ErrorFact::Name),
            Some(&Value::from("temperature"))
        );
        assert_eq!(
            error.facts.get(&ErrorFact::Reason),
            Some(&Value::from(reason))
        );
        assert!(!error.prose.contains(&error.message), "{error:?}");
    }
    assert_eq!(
        base()
            .with_temperature(2.5)
            .expect_err("2.5 is out of range")
            .message,
        "temperature 2.5 is outside the supported range [0.0, 2.0]"
    );
    for valid in [0.0, 0.7, TEMPERATURE_MAX] {
        assert_eq!(
            base()
                .with_temperature(valid)
                .expect("valid temperature")
                .temperature()
                .map(Temperature::get),
            Some(valid)
        );
    }
}

#[test]
fn same_weights_different_invocation_compare_unequal_and_binding_keeps_context() {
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

    let remote = ModelBinding::new(
        "remote",
        "a remote model",
        gateway_id("remote"),
        ModelInvocation::new(),
        ctx(64_000),
    );
    assert_eq!(remote.completion_options().model(), "remote");
    assert_eq!(remote.context().get(), 64_000);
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
