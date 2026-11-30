//! Adapter wrappers over `gateway_client`'s endpoint and secret types so
//! every public constructor reports failures as universal [`runvil::Error`].

use std::fmt;

use runvil::Error;

use crate::convert::IntoEngine;

/// Validated API root URL of a Runvil Gateway (the `/v1` path), wrapped so
/// construction failures report as [`runvil::Error`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatewayEndpoint(gateway_client::GatewayEndpoint);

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
            .map_err(IntoEngine::into_engine)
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

    pub(crate) fn into_inner(self) -> gateway_client::GatewayEndpoint {
        self.0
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
pub struct SecretString(gateway_client::SecretString);

impl SecretString {
    /// Wraps a non-empty secret string.
    ///
    /// # Errors
    /// Returns an [`InvalidValue`](runvil::ErrorCode::InvalidValue) error when
    /// `secret` is empty.
    pub fn new(secret: impl Into<String>) -> Result<SecretString, Error> {
        gateway_client::SecretString::new(secret)
            .map(SecretString)
            .map_err(IntoEngine::into_engine)
    }

    pub(crate) fn inner(&self) -> &gateway_client::SecretString {
        &self.0
    }

    pub(crate) fn into_inner(self) -> gateway_client::SecretString {
        self.0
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
