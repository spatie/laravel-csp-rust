---
title: Usage
weight: 4
---

After registering the provider, add the middleware globally to set the headers on every response:

```rust
# use laravel::{Application, config::Env};
use spatie_csp::{AddCspHeaders, service_provider};

let app = Application::configure()
#   .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .with_middleware(|middleware, _| {
        middleware.append(AddCspHeaders::new());
    })
    .create();
# assert!(app.config().section::<spatie_csp::Config>().enabled);
```

The default `Basic` preset allows images, scripts, styles, connections and form actions from your own site. It blocks objects, and permits inline scripts and styles carrying the request nonce. It also restricts `base-uri`, fonts, frames and media to your own site.

You can add presets and directives in `with_config`. Application configuration runs after package defaults:

```rust
# use spatie_csp::{Config, Directive, Keyword, presets};
# let mut config = Config::default();
config.policy.preset(presets::GoogleFonts);
config.policy.directives.add(Directive::Script, "www.google.com")?;
config.report_only.preset(presets::Basic);
config.report_only.directives.add(Directive::Script, Keyword::StrictDynamic)?;
# assert!(config.build_policy(None)?.to_string().contains("www.google.com"));
# Ok::<(), spatie_csp::Error>(())
```

To use a middleware only on certain routes, append it to those routes instead of the global stack:

```rust
# use laravel::routing::Router;
# use spatie_csp::{AddCspHeaders, presets::GoogleFonts};
# fn routes(route: &mut Router) {
route.get("/widget", async || "widget")
    .middleware(AddCspHeaders::using(GoogleFonts));
# }
```

`using` replaces the configured policies for that route. It does not append `Basic`, global directives, reporting endpoints or report-only policies. Compose a custom preset when you need several sets of sources together. A response that already has either CSP header keeps it unchanged, so route middleware takes precedence over global middleware.

Set `CSP_ENABLED=false` to disable the middleware. It skips debug server errors and debug requests while `public/hot` exists, unless `CSP_ENABLED_WHILE_HOT_RELOADING=true`. Production error responses retain their policy.

## Service presets

The package includes `Basic`, `AdobeFonts`, `Alchemer`, `Algolia`, `Bootstrap`, `BunnyFonts`, `Chargebee`, `Clarity`, `CloudflareCdn`, `CloudflareTurnstile`, `CloudflareWebAnalytics`, `Cookiebot`, `Fathom`, `Featurebase`, `Firebase`, `GoogleAds`, `GoogleAnalytics`, `GoogleFonts`, `GoogleLookerStudio`, `GoogleMaps`, `GoogleRecaptcha`, `GoogleTagManager`, `GoogleTlds`, `Hcaptcha`, `HeapAnalytics`, `Hireroad`, `HotJar`, `HubSpot`, `Intercom`, `JQuery`, `JsDelivr`, `LaravelPulse`, `Maze`, `MetaPixel`, `Plain`, `PlausibleAnalytics`, `Posthog`, `Rollbar`, `Sentry`, `Stripe`, `SurveyMonkey`, `ThereThere`, `TicketTailor`, `Tolt`, `TrackJs`, `Vimeo`, `VisualWebsiteOptimizer` and `Whereby` in `spatie_csp::presets`.

Choose only services you actually use. Service presets add sources, not a complete baseline. Some permit `unsafe-inline` or `unsafe-eval` because the service requires it. Review the resulting policy before enabling it. `LaravelPulse` describes the sources required by an existing Pulse installation; it does not install Pulse or Livewire in a Rust application.

Continue with [creating a preset](creating-a-preset.md), [inline scripts and styles](using-inline-scripts-and-styles.md), [meta tags](outputting-a-csp-policy-as-a-meta-tag.md), or [reporting](reporting-csp-errors.md).
