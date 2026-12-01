//! The standard adapter a Host uses to run model rounds and list models
//! through the Runvil Gateway, and to offer the Gateway to the Plugins it
//! loads.
//!
//! [`GatewayBroker`] is the [`runvil::harness::InferenceBroker`] that a Host
//! using the Gateway passes to `RunSetup::new`. It runs every model round on
//! a [`gateway_client::GatewayChat`] under the client's own request limits,
//! and it lists the Gateway's models through [`gateway_client::fetch_models`].
//! It streams: it hands each live piece of a reply, as the Harness's `Delta`,
//! to the round's `on_piece` callback as the piece arrives.
//!
//! The HTTP client, the wire code, and the bearer key's handling on the wire
//! live in `gateway-client`, a repository of its own that this crate depends
//! on at a pinned commit. The client has plain types of its own for a
//! message, a tool, an options value, a reply, and an error. This crate
//! converts between those types and the Engine's:
//!
//! - A round's tools and options become the client's, and its messages go
//!   to the client as the Engine writes them, because the Engine's message
//!   type serializes in the chat-completions shape.
//! - The client's reply becomes the Engine's `Completion`, with the metrics
//!   the Engine defines read from the reply's response.
//! - The client's error becomes the Engine's `Error`, with its message and
//!   prose copied as they are and its facts kept.
//! - The client's model list becomes the Engine's `ModelCatalog` under the
//!   Harness's rules: an entry with no context window is skipped, a zero
//!   window is refused, and an entry with a window and no thinking mode is
//!   refused.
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
//! [`GatewayEndpoint`] and [`SecretString`] wrap the client's endpoint and
//! bearer-key types so their constructors report failures as universal
//! [`runvil::Error`], while keeping key exposure crate-private.
//!
//! ## Invariants
//!
//! - Every `Completion` and `ToolCall` is built through the Engine's public
//!   validating constructors, so the Engine's model-independent reply
//!   checks run on every decoded turn.
//! - The key is read in one place: `provide_gateway_resources` reads it
//!   with `expose_secret` to write the `runvil/web-search`
//!   entry that the Plugin calling the Gateway presents. The broker hands
//!   the key to the client as a `SecretString` and never reads it, and the
//!   broker's `Debug` output redacts it.

mod broker;
mod convert;
#[cfg(test)]
mod test_support;

use std::fmt;
use std::time::Duration;

use runvil::harness::{HostResources, Timer};
use runvil::{BoxFuture, Error};
use serde_json::{Value, json};

pub use crate::broker::GatewayBroker;
use crate::convert::into_error;

/// The name of the Gateway's web search among a Host's resources. A
/// Plugin may not depend on a Harness crate, so the Plugin that reads the
/// entry writes this same name on its side.
const WEB_SEARCH: &str = "runvil/web-search";

/// Validated API root URL of a Runvil Gateway (the `/v1` path), wrapped so
/// construction failures report as [`runvil::Error`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatewayEndpoint(pub(crate) gateway_client::GatewayEndpoint);

impl GatewayEndpoint {
    /// Parses and validates a Gateway API root URL.
    ///
    /// # Errors
    /// Returns an [`InvalidValue`](runvil::ErrorCode::InvalidValue) error when
    /// `url` is not a valid `http://` or `https://` endpoint URL or carries
    /// embedded credentials, query parameters, or a fragment.
    pub fn new(url: &str) -> Result<GatewayEndpoint, Error> {
        gateway_client::GatewayEndpoint::new(url)
            .map(GatewayEndpoint)
            .map_err(into_error)
    }

    /// The normalized API root URL string.
    #[must_use]
    pub fn url(&self) -> &str {
        self.0.url()
    }

    /// Whether the endpoint targets a loopback address.
    #[must_use]
    pub fn is_loopback(&self) -> bool {
        self.0.is_loopback()
    }
}

impl TryFrom<&str> for GatewayEndpoint {
    type Error = Error;

    fn try_from(url: &str) -> Result<Self, Self::Error> {
        GatewayEndpoint::new(url)
    }
}

/// Non-empty bearer key redacted in [`fmt::Debug`] and [`fmt::Display`],
/// wrapped so construction failures report as [`runvil::Error`].
#[derive(Clone)]
pub struct SecretString(pub(crate) gateway_client::SecretString);

impl SecretString {
    /// Wraps a non-empty secret string.
    ///
    /// # Errors
    /// Returns an [`InvalidValue`](runvil::ErrorCode::InvalidValue) error when
    /// `secret` is empty.
    pub fn new(secret: impl Into<String>) -> Result<SecretString, Error> {
        gateway_client::SecretString::new(secret)
            .map(SecretString)
            .map_err(into_error)
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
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
        "api_key": key.0.expose_secret(),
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
