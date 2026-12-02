use std::fmt;

use crate::{Directive, Keyword};

/// Invalid CSP input. Invalid values never partially mutate a policy.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A source could introduce another directive or HTTP header.
    #[error("invalid CSP value: {0:?}")]
    InvalidValue(String),
    /// The `none` keyword cannot be combined with other sources.
    #[error("'none' must be the only source in an add operation")]
    NoneWithOtherSources,
    /// A nonce generator failed.
    #[error("could not generate a CSP nonce: {0}")]
    Nonce(String),
}

/// A typed keyword, source expression or valueless directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A CSP keyword, quoted when serialized.
    Keyword(Keyword),
    /// A host, scheme, hash or already quoted expression.
    Source(String),
    /// A directive without a value, such as `upgrade-insecure-requests`.
    NoValue,
}

impl From<Keyword> for Value {
    fn from(value: Keyword) -> Self {
        Self::Keyword(value)
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::Source(value.to_owned())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::Source(value)
    }
}

/// An ordered, deduplicated Content Security Policy.
///
/// This builder works without a running application. Nonces are explicit inputs;
/// middleware supplies Laravel's native request nonce when applying presets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    directives: Vec<(Directive, Vec<String>)>,
}

impl Policy {
    /// Start an empty policy.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add one value. Whitespace-separated source expressions are accepted.
    pub fn add(
        &mut self,
        directive: Directive,
        value: impl Into<Value>,
    ) -> Result<&mut Self, Error> {
        self.add_many(directive, [value.into()])
    }

    /// Add sources atomically. `none` replaces old sources; subsequent sources replace `none`.
    pub fn add_many(
        &mut self,
        directive: Directive,
        values: impl IntoIterator<Item = Value>,
    ) -> Result<&mut Self, Error> {
        let mut sources = Vec::new();
        for value in values {
            match value {
                Value::NoValue => {}
                Value::Keyword(keyword) => sources.push(format!("'{}'", keyword.as_str())),
                Value::Source(value) => {
                    if value
                        .chars()
                        .any(|c| c.is_control() || c == ';' || !c.is_ascii())
                    {
                        return Err(Error::InvalidValue(value));
                    }
                    for token in value.split_whitespace() {
                        let hash = ["sha256-", "sha384-", "sha512-"]
                            .iter()
                            .any(|prefix| token.starts_with(prefix));
                        sources.push(if hash && directive != Directive::TrustedTypes {
                            format!("'{token}'")
                        } else {
                            token.to_owned()
                        });
                    }
                }
            }
        }
        let none = sources.iter().any(|value| value == "'none'");
        if none && sources.len() > 1 {
            return Err(Error::NoneWithOtherSources);
        }
        let index = match self
            .directives
            .iter()
            .position(|(name, _)| *name == directive)
        {
            Some(index) => index,
            None => {
                self.directives.push((directive, Vec::new()));
                self.directives.len() - 1
            }
        };
        let current = &mut self.directives[index].1;
        if none {
            current.clear();
        } else if !sources.is_empty() {
            current.retain(|value| value != "'none'");
        }
        for value in sources {
            if !current.contains(&value) {
                current.push(value);
            }
        }
        Ok(self)
    }

    /// Add a base64 nonce. `None` omits nonce handling for this policy.
    pub fn add_nonce(
        &mut self,
        directive: Directive,
        nonce: Option<&str>,
    ) -> Result<&mut Self, Error> {
        if let Some(nonce) = nonce {
            validate_nonce(nonce)?;
            self.add(directive, format!("'nonce-{nonce}'"))?;
        }
        Ok(self)
    }

    /// Apply a reusable preset with an optional request nonce.
    pub fn preset(
        &mut self,
        preset: &dyn crate::Preset,
        nonce: Option<&str>,
    ) -> Result<&mut Self, Error> {
        preset.configure(self, nonce)?;
        Ok(self)
    }

    /// Set or replace the violation report URL.
    pub fn report_uri(&mut self, uri: &str) -> Result<&mut Self, Error> {
        self.replace(Directive::Report, uri)
    }

    /// Set or replace the name of a Reporting API endpoint.
    pub fn report_to(&mut self, name: &str) -> Result<&mut Self, Error> {
        self.replace(Directive::ReportTo, name)
    }

    fn replace(&mut self, directive: Directive, value: &str) -> Result<&mut Self, Error> {
        let mut replacement = Self::new();
        replacement.add(directive, value)?;
        self.directives.retain(|(name, _)| *name != directive);
        self.directives.extend(replacement.directives);
        Ok(self)
    }

    /// Whether no directives have been configured.
    pub fn is_empty(&self) -> bool {
        self.directives.is_empty()
    }

    pub(crate) fn merge(&mut self, other: &Self) -> Result<(), Error> {
        for (directive, values) in &other.directives {
            self.add_many(*directive, values.iter().cloned().map(Value::Source))?;
        }
        Ok(())
    }

    /// Render an escaped HTML meta tag. Use HTTP headers when possible.
    /// Browsers do not support report-only policies, reporting, sandbox or
    /// frame-ancestors through meta tags.
    pub fn meta_tag(&self) -> String {
        if self.is_empty() {
            return String::new();
        }
        let mut policy = self.clone();
        policy.directives.retain(|(directive, _)| {
            !matches!(
                directive,
                Directive::Report
                    | Directive::ReportTo
                    | Directive::FrameAncestors
                    | Directive::Sandbox
            )
        });
        if policy.is_empty() {
            return String::new();
        }
        let contents = policy
            .to_string()
            .replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{contents}\">")
    }
}

impl fmt::Display for Policy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, (directive, values)) in self.directives.iter().enumerate() {
            if index != 0 {
                f.write_str(";")?;
            }
            f.write_str(directive.as_str())?;
            if !values.is_empty() {
                write!(f, " {}", values.join(" "))?;
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_nonce(nonce: &str) -> Result<(), Error> {
    if nonce.is_empty()
        || !nonce
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/-_=".contains(&b))
    {
        return Err(Error::InvalidValue(nonce.to_owned()));
    }
    Ok(())
}
