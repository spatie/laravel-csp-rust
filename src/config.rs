use std::sync::Arc;

use laravel::config::{Env, Section};

use crate::{
    Error, NonceGenerator, Policy, PolicyBuilder, PolicyConfig, RandomNonce, presets::Basic,
};

#[derive(Debug, Clone, Section)]
struct Environment {
    #[env("CSP_ENABLED", default = true)]
    enabled: bool,
    #[env("CSP_NONCE_ENABLED", default = true)]
    nonce_enabled: bool,
    #[env("CSP_ENABLED_WHILE_HOT_RELOADING", default = false)]
    enabled_while_hot_reloading: bool,
    #[env("CSP_REPORT_URI", default = "")]
    report_uri: String,
    #[env("CSP_REPORT_TO", default = "")]
    report_to: String,
    #[env("CSP_REPORT_ONLY_URI", default = "")]
    report_only_uri: String,
    #[env("CSP_REPORT_ONLY_TO", default = "")]
    report_only_to: String,
}

/// CSP settings. Override these in the application's `with_config` callback.
#[derive(Debug, Clone)]
pub struct Config {
    /// Whether to add headers and initialize a nonce.
    pub enabled: bool,
    /// Whether to generate or attach nonce expressions.
    pub nonce_enabled: bool,
    /// Whether debug requests using `public/hot` should receive policies.
    pub enabled_while_hot_reloading: bool,
    /// Enforced presets and additional directives. Starts with `Basic`.
    pub policy: PolicyConfig,
    /// Report-only presets and additional directives. Empty by default.
    pub report_only: PolicyConfig,
    /// Replace enforced policy construction, if supplied.
    pub custom_policy: Option<Arc<dyn PolicyBuilder>>,
    /// Replace report-only policy construction, if supplied.
    pub custom_report_only_policy: Option<Arc<dyn PolicyBuilder>>,
    /// Violation report URL, used by both policies unless overridden.
    pub report_uri: String,
    /// Reporting API group, used by both policies unless overridden.
    pub report_to: String,
    /// Separate report-only violation URL; empty falls back to `report_uri`.
    pub report_only_uri: String,
    /// Separate report-only group; empty falls back to `report_to`.
    pub report_only_to: String,
    /// Named Reporting API endpoints, in header order.
    pub reporting_endpoints: Vec<(String, String)>,
    /// Nonce generation extension point. The result is stored only by Laravel.
    pub nonce_generator: Arc<dyn NonceGenerator>,
}

impl Default for Config {
    fn default() -> Self {
        Self::from_env(&Env::default())
    }
}

impl Config {
    pub(crate) fn from_env(env: &Env) -> Self {
        let settings = Environment::from_env(env);
        Self {
            enabled: settings.enabled,
            nonce_enabled: settings.nonce_enabled,
            enabled_while_hot_reloading: settings.enabled_while_hot_reloading,
            policy: PolicyConfig {
                presets: vec![Arc::new(Basic)],
                ..PolicyConfig::default()
            },
            report_only: PolicyConfig::default(),
            custom_policy: None,
            custom_report_only_policy: None,
            report_uri: settings.report_uri,
            report_to: settings.report_to,
            report_only_uri: settings.report_only_uri,
            report_only_to: settings.report_only_to,
            reporting_endpoints: Vec::new(),
            nonce_generator: Arc::new(RandomNonce),
        }
    }

    /// Build the enforcing policy with reporting settings.
    pub fn build_policy(&self, nonce: Option<&str>) -> Result<Policy, Error> {
        self.build(false, nonce)
    }

    /// Build the report-only policy with its separate reporting settings.
    pub fn build_report_only_policy(&self, nonce: Option<&str>) -> Result<Policy, Error> {
        self.build(true, nonce)
    }

    fn build(&self, report_only: bool, nonce: Option<&str>) -> Result<Policy, Error> {
        if !self.enabled {
            return Ok(Policy::new());
        }
        let nonce = if self.nonce_enabled { nonce } else { None };
        let (definition, custom, uri, to) = if report_only {
            (
                &self.report_only,
                &self.custom_report_only_policy,
                fallback(&self.report_only_uri, &self.report_uri),
                fallback(&self.report_only_to, &self.report_to),
            )
        } else {
            (
                &self.policy,
                &self.custom_policy,
                self.report_uri.as_str(),
                self.report_to.as_str(),
            )
        };
        let mut policy = match custom {
            Some(custom) => custom.build(nonce)?,
            None => definition.build(nonce)?,
        };
        if !policy.is_empty() {
            if !uri.is_empty() {
                policy.report_uri(uri)?;
            }
            if !to.is_empty() {
                policy.report_to(to)?;
            }
        }
        Ok(policy)
    }
}

fn fallback<'a>(value: &'a str, default: &'a str) -> &'a str {
    if value.is_empty() { default } else { value }
}
