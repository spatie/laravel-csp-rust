#![doc = include_str!("../README.md")]

mod config;
mod middleware;
mod policy;
pub mod presets;
mod vocabulary;

use base64::Engine;
use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;
use std::{fmt::Debug, sync::Arc};

pub use config::Config;
pub use middleware::AddCspHeaders;
pub use policy::{Error, Policy, Value};
pub use vocabulary::{Directive, Keyword, Scheme};

/// Add related directives to a policy. Implement this for application presets.
pub trait Preset: Debug + Send + Sync + 'static {
    /// Configure sources, using the current request's nonce when supplied.
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error>;
}

/// Generate a cryptographically unpredictable base64 nonce for each request.
pub trait NonceGenerator: Debug + Send + Sync + 'static {
    /// Return a fresh nonce or fail the request. Never reuse a nonce across responses.
    fn generate(&self) -> Result<String, Error>;
}

/// Generate 32 bytes using the operating system CSPRNG and encode as base64.
#[derive(Debug, Clone, Copy, Default)]
pub struct RandomNonce;

impl NonceGenerator for RandomNonce {
    fn generate(&self) -> Result<String, Error> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|error| Error::Nonce(error.to_string()))?;
        Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
    }
}

/// The configured policy definition. Applications can compose presets or supply
/// their own implementation to replace policy construction entirely.
pub trait PolicyBuilder: Debug + Send + Sync + 'static {
    /// Build a policy for this request's nonce.
    fn build(&self, nonce: Option<&str>) -> Result<Policy, Error>;
}

/// Compose presets and global directives into a request-specific policy.
#[derive(Debug, Clone, Default)]
pub struct PolicyConfig {
    /// Presets applied in order.
    pub presets: Vec<Arc<dyn Preset>>,
    /// Additional directives applied after presets.
    pub directives: Policy,
}

impl PolicyConfig {
    /// Add a reusable preset.
    pub fn preset(&mut self, preset: impl Preset) -> &mut Self {
        self.presets.push(Arc::new(preset));
        self
    }
}

impl PolicyBuilder for PolicyConfig {
    fn build(&self, nonce: Option<&str>) -> Result<Policy, Error> {
        let mut policy = Policy::new();
        for preset in &self.presets {
            policy.preset(preset.as_ref(), nonce)?;
        }
        policy.merge(&self.directives)?;
        Ok(policy)
    }
}

/// Register environment-backed configuration through Laravel package-tools.
/// Middleware registration remains explicit in the consuming application.
pub fn service_provider() -> impl ServiceProvider {
    Package::<Config>::new("csp").config(|config, env| {
        config.set(Config::from_env(env));
    })
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
