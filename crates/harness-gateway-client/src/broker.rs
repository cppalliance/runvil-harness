//! The Gateway's inference broker: one model round per `Chat` effect on
//! the Gateway client, and the Gateway's model list as the Engine's catalog.
//!
//! The broker streams. It hands each live piece of a round's reply to the
//! `on_piece` callback of [`InferenceBroker::chat`] as the piece arrives,
//! mapped from the client's [`StreamDelta`] to the Harness's `Delta`, so
//! no fragment ever reaches the Host's recorder. The round returns the
//! whole reply whether or not the round has a callback. Either way the
//! completion names the model the round's options sent it to, so a Host
//! that routes a round to another model sees that model on its reply.

use std::fmt;
use std::num::NonZeroU32;

use gateway_client::{GatewayChat, Model, StreamDelta, Tool, fetch_models};
use runvil::effect::Round;
use runvil::harness::{InferenceBroker, PieceSink};
use runvil::model::{
    Completion, CompletionOptions, Message, ModelBinding, ModelCatalog, ModelId, ModelInfo,
    ToolSchema,
};
use runvil::{BoxFuture, Error};

use crate::convert::{
    into_delta, into_engine_reply, into_error, into_thinking_mode, into_wire_options,
    into_wire_schema, make_malformed_error, malformed_detail,
};
use crate::{GatewayEndpoint, SecretString};

/// A model broker that sends the Harness's model rounds to the Runvil
/// Gateway and lists the Gateway's models.
///
/// A Host passes this broker to the Harness as its [`InferenceBroker`].
/// The broker performs each `Chat` effect from the Engine as one model
/// round on a [`GatewayChat`]. It lists the Gateway's models through
/// [`fetch_models`]. Both kinds of request go to the same API root
/// and authenticate with the same bearer key.
///
/// Every round uses the client's own request limits: a 120 second wait for
/// each receive and a 16 MiB cap on each reply.
///
/// The broker's futures, [`models`](InferenceBroker::models) included, need
/// a tokio runtime with its reactor and timer. A Host that uses this broker
/// must therefore await `Harness::run` inside such a runtime. The Harness's
/// own futures run on any executor.
#[derive(Clone)]
pub struct GatewayBroker {
    client: GatewayChat,
    endpoint: GatewayEndpoint,
    key: SecretString,
}

impl fmt::Debug for GatewayBroker {
    /// The bearer key is never written to logs or `Debug` output.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GatewayBroker")
            .field("client", &self.client)
            .field("api_root", &self.endpoint.url())
            .field("key", &"<redacted>")
            .finish()
    }
}

impl GatewayBroker {
    /// Creates a broker that reaches the Gateway at `endpoint` with the
    /// bearer key `key`.
    ///
    /// `endpoint` is the Gateway's OpenAI-compatible API root, the `/v1`
    /// path. Model rounds and model-list requests both go to it.
    #[must_use]
    pub fn new(endpoint: GatewayEndpoint, key: SecretString) -> GatewayBroker {
        let client = GatewayChat::new(endpoint.0.clone(), key.0.clone());
        GatewayBroker {
            client,
            endpoint,
            key,
        }
    }
}

impl InferenceBroker for GatewayBroker {
    fn models(&self) -> BoxFuture<'static, Result<ModelCatalog, Error>> {
        let api_root = self.endpoint.url().to_owned();
        let key = self.key.0.clone();
        Box::pin(async move {
            let models = fetch_models(&api_root, &key).await.map_err(into_error)?;
            catalog_from(models)
        })
    }

    fn supports_streaming(&self) -> bool {
        true
    }

    fn chat(
        &self,
        _binding: ModelBinding,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
        options: CompletionOptions,
        _round: Round,
        on_piece: Option<PieceSink>,
    ) -> BoxFuture<'static, Result<Box<Completion>, Error>> {
        let client = self.client.clone();
        Box::pin(async move {
            let tools = tools
                .iter()
                .map(into_wire_schema)
                .collect::<Result<Vec<Tool>, Error>>()?;
            // An empty advertisement sends no `tools` field at all, the
            // plain chat-completions shape.
            let tools = (!tools.is_empty()).then_some(tools.as_slice());
            let options = into_wire_options(&options);
            let on_delta = move |delta: StreamDelta| {
                if let Some(sink) = on_piece.as_ref() {
                    sink(into_delta(delta));
                }
            };
            let reply = client
                .complete(&messages, tools, &options, on_delta)
                .await
                .map_err(into_error)?;
            into_engine_reply(&reply).map(Box::new)
        })
    }
}

/// Builds the Engine's catalog from the list the client fetched.
///
/// Three rules decide an entry. An entry with no context window is skipped,
/// because it is not an inference model. A zero window is refused. An entry
/// that has a window and no thinking mode is refused.
///
/// # Errors
/// Returns a `MalformedResponse` error for an entry the rules refuse, for an
/// id the Engine refuses, and for a list the Engine's catalog refuses.
fn catalog_from(models: Vec<Model>) -> Result<ModelCatalog, Error> {
    let mut infos = Vec::with_capacity(models.len());
    for entry in models {
        // An entry with no context window is not an inference model (the
        // gateway lists its transcription models here too): it gets no
        // model info and must not fail the catalog.
        let Some(context) = entry.context else {
            continue;
        };
        let id = ModelId::gateway(entry.id).map_err(|error| {
            make_malformed_error(format!("model catalog entry has an invalid id: {error}"))
        })?;
        let context = NonZeroU32::new(context).ok_or_else(|| {
            malformed_detail("a model declares a zero-token context window", id.name())
        })?;
        let thinking = entry.thinking.map(into_thinking_mode).ok_or_else(|| {
            malformed_detail(
                "a model declares a context window but no thinking mode",
                id.name(),
            )
        })?;
        let info = ModelInfo::new(id, entry.description, context, thinking);
        infos.push(match entry.provider {
            Some(provider) => info.with_provider(provider),
            None => info,
        });
    }
    ModelCatalog::new(infos).map_err(|error| {
        malformed_detail(
            "gateway returned an inconsistent model catalog",
            &error.to_string(),
        )
    })
}

#[cfg(test)]
#[path = "broker-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "broker-tests-request.rs"]
mod request_tests;

#[cfg(test)]
#[path = "broker-tests-errors.rs"]
mod error_tests;

#[cfg(test)]
#[path = "broker-tests-catalog.rs"]
mod catalog_tests;
