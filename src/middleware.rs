use std::sync::Arc;

use laravel::http::{HeaderValue, Middleware, Next, Request, Response};

use crate::{Config, Error, Policy, Preset, policy::validate_nonce};

/// Initialize Laravel's native nonce before rendering, then add CSP headers.
/// Register globally or on individual routes. An existing CSP header wins.
#[derive(Debug, Clone, Default)]
pub struct AddCspHeaders {
    preset: Option<Arc<dyn Preset>>,
}

impl AddCspHeaders {
    /// Use the application's configured enforcing and report-only policies.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replace the global policy for a route with one preset.
    #[must_use]
    pub fn using(preset: impl Preset) -> Self {
        Self {
            preset: Some(Arc::new(preset)),
        }
    }
}

impl Middleware for AddCspHeaders {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let app = laravel::config();
        let config = app.section::<Config>();
        if !config.enabled
            || (app.app.debug
                && !config.enabled_while_hot_reloading
                && app.app.public_path("hot").is_file())
        {
            return Ok(next.run(request).await);
        }

        let nonce = if config.nonce_enabled {
            let nonce = match laravel::view::csp_nonce() {
                Some(nonce) => nonce,
                None => config.nonce_generator.generate()?,
            };
            validate_nonce(&nonce)?;
            laravel::view::use_csp_nonce(&nonce);
            Some(nonce)
        } else {
            None
        };

        let mut response = next.run(request).await;
        if (app.app.debug && response.status().is_server_error())
            || response.headers().contains_key("content-security-policy")
            || response
                .headers()
                .contains_key("content-security-policy-report-only")
        {
            return Ok(response);
        }

        if let Some(preset) = &self.preset {
            let mut policy = Policy::new();
            policy.preset(preset.as_ref(), nonce.as_deref())?;
            insert_policy(&mut response, "content-security-policy", &policy)?;
            return Ok(response);
        }

        insert_policy(
            &mut response,
            "content-security-policy",
            &config.build_policy(nonce.as_deref())?,
        )?;
        insert_policy(
            &mut response,
            "content-security-policy-report-only",
            &config.build_report_only_policy(nonce.as_deref())?,
        )?;
        if !config.reporting_endpoints.is_empty() {
            let mut endpoints = Vec::new();
            for (name, url) in &config.reporting_endpoints {
                if name.is_empty()
                    || !name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-*".contains(&b))
                    || url
                        .bytes()
                        .any(|b| b.is_ascii_control() || b == b'"' || b == b'\\' || !b.is_ascii())
                {
                    return Err(Error::InvalidValue(format!("{name}={url}")).into());
                }
                endpoints.push(format!("{name}=\"{url}\""));
            }
            response.headers_mut().insert(
                "reporting-endpoints",
                HeaderValue::from_str(&endpoints.join(", "))?,
            );
        }
        Ok(response)
    }
}

fn insert_policy(
    response: &mut Response,
    header: &'static str,
    policy: &Policy,
) -> laravel::Result<()> {
    if !policy.is_empty() {
        response
            .headers_mut()
            .insert(header, HeaderValue::from_str(&policy.to_string())?);
    }
    Ok(())
}
