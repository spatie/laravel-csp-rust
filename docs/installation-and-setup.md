---
title: Installation and setup
weight: 3
---

This package requires Rust 1.99 or higher, `laravel-rust >=0.3.0, <1.0`, and `spatie-laravel-package-tools >=0.1.10, <1.0`. Laravel Rust 0.1 and 0.2 are no longer supported.

Install the package from crates.io:

```toml
[dependencies]
spatie-laravel-csp = "0.1"
```

Register the provider and middleware in `src/app.rs`:

```rust
use laravel::Application;
use spatie_csp::{AddCspHeaders, Config, service_provider};

let app = Application::configure()
#   .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .with_config(|config, _| {
        let csp = config.section_mut::<Config>();
        csp.policy.preset(spatie_csp::presets::GoogleFonts);
    })
    .with_middleware(|middleware, _| {
        middleware.append(AddCspHeaders::new());
    })
    .create();
# assert!(app.config().section::<Config>().enabled);
```

The provider uses `spatie-laravel-package-tools` and registers typed settings before the application's configuration. It does not silently register global middleware. No database driver, Inertia feature or template engine is enabled by this package.

## Configuration

Use `config.section_mut::<Config>()` inside `with_config` to customize settings:

- `enabled` defaults to true (`CSP_ENABLED`).
- `nonce_enabled` defaults to true (`CSP_NONCE_ENABLED`).
- `enabled_while_hot_reloading` defaults to false (`CSP_ENABLED_WHILE_HOT_RELOADING`).
- `policy.presets` starts with `Basic`; `policy.directives` starts empty.
- `report_only.presets` and `report_only.directives` start empty.
- `report_uri`, `report_to`, `report_only_uri` and `report_only_to` default to empty strings. Their variables are `CSP_REPORT_URI`, `CSP_REPORT_TO`, `CSP_REPORT_ONLY_URI` and `CSP_REPORT_ONLY_TO`.
- `reporting_endpoints` is an ordered list of endpoint name and URL pairs.
- `nonce_generator` defaults to `RandomNonce`. Set an `Arc<dyn NonceGenerator>` to replace it.
- `custom_policy` and `custom_report_only_policy` default to `None`. Set an `Arc<dyn PolicyBuilder>` to replace construction of either policy.

Clear `policy.presets` to start without `Basic`. Environment variables supply defaults; application configuration overrides them. Malformed boolean variables stop startup rather than silently changing security settings.
