//! The standard adapter a Host uses to run model rounds and list models
//! through the Runvil Gateway, and to offer the Gateway to the Plugins it
//! loads.
//!
//! [`GatewayBroker`] (also exported as [`GatewayClient`]) is the
//! [`runvil::harness::InferenceBroker`] that a Host using the Gateway passes
//! to `RunSetup::new`. It re-exports [`gateway_client::GatewayClient`],
//! [`GatewayEndpoint`], and [`SecretString`] directly.
//!
//! [`provide_gateway_resources`] offers the Gateway to the Plugins a Host
//! loads through the C contract. It adds the Gateway's web search to the
//! Host's `HostResources` as the entry `runvil/web-search`, which holds
//! the URL of the Gateway's `/tools/web_search` route and the Gateway's
//! key. Every tool call of such a Plugin is lent the entry, and a Plugin
//! that searches the web sends its request to the Gateway itself. The
//! search vendor's credential also stays in the Gateway.
//!
//! [`TokioTimer`] is the stock timer of a Host that runs on tokio. Each of
//! its sleeps is one sleep on tokio's timer. It is in this crate because
//! `runvil` excludes tokio, and this crate depends on tokio for the sleeps.
//!
//! ## Invariants
//!
//! - Every `Completion` and `ToolCall` is built through the validating
//!   constructors in `gateway-types`, so the model-independent reply
//!   checks run on every decoded turn.
//! - The key is read in one place in this crate: `provide_gateway_resources`
//!   reads it with `expose_secret` to write the `runvil/web-search` entry
//!   that the Plugin calling the Gateway presents.

#[cfg(test)]
mod test_support;

use std::sync::Arc;
use std::time::Duration;

pub use gateway_client::{GatewayClient, GatewayEndpoint, SecretString};
use runvil::effect::Round;
use runvil::harness::{HostResources, InferenceBroker, PieceSink, Timer};
use runvil::model::{Completion, CompletionOptions, Message, ModelBinding, ModelCatalog};
use runvil::{BoxFuture, Error, ToolInfo};
use serde_json::{Value, json};

/// The name of the Gateway's web search among a Host's resources. A
/// Plugin may not depend on a Harness crate, so the Plugin that reads the
/// entry writes this same name on its side.
const WEB_SEARCH: &str = "runvil/web-search";

/// A model broker that sends the Harness's model rounds to the Runvil
/// Gateway and lists the Gateway's models through [`GatewayClient`].
#[derive(Clone, Debug)]
pub struct GatewayBroker(GatewayClient);

impl GatewayBroker {
    /// Creates a broker that reaches the Gateway at `endpoint` with the
    /// bearer key `key`.
    #[must_use]
    pub fn new(endpoint: GatewayEndpoint, key: SecretString) -> GatewayBroker {
        GatewayBroker(GatewayClient::new(endpoint, key))
    }
}

impl InferenceBroker for GatewayBroker {
    fn models(&self) -> BoxFuture<'static, Result<ModelCatalog, Error>> {
        gateway_client::InferenceBroker::models(&self.0)
    }

    fn supports_streaming(&self) -> bool {
        gateway_client::InferenceBroker::supports_streaming(&self.0)
    }

    fn chat(
        &self,
        binding: ModelBinding,
        messages: Vec<Message>,
        tools: Vec<Arc<ToolInfo>>,
        options: CompletionOptions,
        round: Round,
        on_piece: Option<PieceSink>,
    ) -> BoxFuture<'static, Result<Box<Completion>, Error>> {
        gateway_client::InferenceBroker::chat(
            &self.0, binding, messages, tools, options, round, on_piece,
        )
    }
}

/// Offers `resources` everything the Gateway serves to Plugins.
///
/// `current` is asked as each tool call of a Plugin starts. It returns
/// the Gateway to use right now, as the API root and the bearer key that
/// [`GatewayBroker::new`] takes, or `None` when there is none right now,
/// which leaves the Gateway's resources out of that call. The Harness asks
/// on the task that polls the run, so `current` returns at once.
///
/// The Gateway serves Plugins one resource, its web search, under the
/// name `runvil/web-search`. The entry is a JSON object:
///
/// ```json
/// {
///   "version": 1,
///   "url": "http://127.0.0.1:52814/v1/tools/web_search",
///   "api_key": "..."
/// }
/// ```
///
/// What the entry tells the Plugin that reads it:
///
/// - `version` 1 means: send the Gateway's web search request as the
///   JSON body of a POST to `url`, and read the Gateway's web search
///   reply. The version is in the entry and never in the request body,
///   because the Gateway refuses a body that holds a field it does not
///   know.
/// - `url` is the Gateway's web search route: the API root, then
///   `/tools/web_search`.
/// - `api_key`, when present, goes in the request as the header
///   `Authorization: Bearer <api_key>`. An entry without it means a
///   request with no `Authorization` header. This function always writes
///   it, as `GatewayBroker::new` always takes a key.
///
/// The entry holds the key as plain text, because the Plugin presents it
/// to the Gateway itself. Every Plugin that is lent `resources` can
/// therefore read the key.
///
/// # Errors
/// Returns the [`InvalidValue`](runvil::ErrorCode::InvalidValue) error of
/// [`HostResources::provide`], with the reason `duplicate_name`, when
/// `resources` offers `runvil/web-search` already. The error names the
/// resource and holds no key, and `resources` stays as it was.
pub fn provide_gateway_resources(
    resources: &mut HostResources,
    current: impl Fn() -> Option<(GatewayEndpoint, SecretString)> + Send + Sync + 'static,
) -> Result<(), Error> {
    resources.provide(WEB_SEARCH, move || web_search(&current))
}

/// The web search resource as it is now: the entry for the Gateway that
/// `current` returns, or `None` when it returns none.
fn web_search(current: &impl Fn() -> Option<(GatewayEndpoint, SecretString)>) -> Option<Value> {
    let (endpoint, key) = current()?;
    Some(json!({
        "version": 1,
        "url": format!("{}/tools/web_search", endpoint.url()),
        "api_key": key.expose_secret(),
    }))
}

/// The timer of a Host that runs on tokio.
///
/// A Host passes it as the timer of each run's `RunSetup`. Each sleep is one
/// `tokio::time::sleep`. When a stop or a cancel ends a wait, the Harness
/// drops the future, and the drop removes the sleep from tokio's timer.
/// `now` is the trait's default, which reads the system clock.
///
/// A sleep needs a tokio runtime with its timer, from the call of `sleep`
/// to the end of the future. A Host that uses this timer must therefore
/// await `Harness::run` inside such a runtime.
#[derive(Debug)]
pub struct TokioTimer;

impl Timer for TokioTimer {
    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        Box::pin(tokio::time::sleep(duration))
    }
}

#[cfg(test)]
#[path = "lib-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "broker-tests-request.rs"]
mod request_tests;
