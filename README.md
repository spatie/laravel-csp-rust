# Set content security policy headers in a Laravel Rust app

[![Tests](https://github.com/spatie/laravel-csp-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/spatie/laravel-csp-rust/actions/workflows/ci.yml)

By default, scripts on a webpage can send and fetch data to any site they want. Setting Content Security Policy headers lets you control which sources your site is allowed to use. This package provides composable policies, service presets and middleware for Laravel Rust, with native template and Vite nonces.

Read [Mozilla's CSP documentation](https://developer.mozilla.org/en-US/docs/Web/HTTP/CSP) before choosing a policy. Start with [our documentation](https://spatie.be/docs/laravel-csp-rust/v1/introduction) for installation, custom presets, nonces, meta tags and violation reporting.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-csp-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-csp-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99+ and Laravel Rust 0.1.4+. The first crates.io release is not yet published. Use a path dependency during development:

```toml
[dependencies]
spatie-laravel-csp = { path = "../laravel-csp-rust" }
```

The development checkout pins a package-tools update for Laravel's native nonce APIs. That prerequisite must be released before registry installation. Publication is disabled with `publish = false`. See [installation and setup](docs/installation-and-setup.md).

## Usage

```rust
use laravel::Application;
use spatie_csp::{AddCspHeaders, Config, service_provider};

let app = Application::configure()
#   .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .with_config(|config, _| {
        config.section_mut::<Config>().policy.preset(spatie_csp::presets::GoogleFonts);
    })
    .with_middleware(|middleware, _| {
        middleware.append(AddCspHeaders::new());
    })
    .create();
# assert!(app.config().section::<Config>().enabled);
```

The `Basic` preset allows same-origin resources and adds a fresh nonce for scripts and styles. In templates, use Laravel's `csp_nonce()` helper:

```html
<script nonce="{{ csp_nonce() }}">
    // ...
</script>
```

Vite tags receive the same nonce automatically. The package uses `view::use_csp_nonce` and `view::csp_nonce`, not a separate nonce store. See [usage](docs/usage.md), [creating a preset](docs/creating-a-preset.md), [inline scripts and Vite](docs/using-inline-scripts-and-styles.md), [meta tags](docs/outputting-a-csp-policy-as-a-meta-tag.md), and [reporting](docs/reporting-csp-errors.md).

Set `CSP_ENABLED=false` to disable CSP. Configure `report_only` to try a policy without blocking resources. Policies, presets and nonce generators all have public customization traits.

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](docs/testing.md). Tests cover all 48 PHP preset snapshots, policy serialization and validation, and HTTP requests through Laravel with template/Vite nonces, report-only policies, custom builders and configuration overrides. The README and Markdown guide examples run as doctests.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/laravel-csp-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/laravel-csp-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

### Release setup

Configuration automatically enables Discussions, disables Projects and Wiki, and creates the `release` environment with reviewer `freekmurze` (483853), administrator bypass disabled, and exactly one custom tag rule, `v*`. Existing environment protections are verified, never overwritten. It requires an authenticated GitHub CLI with Administration write access and organization approval where applicable. No token is stored in this repository.

If setup was skipped or refused, authenticate and run `python3 scripts/setup-github.py`. Review conflicts at [environment settings](https://github.com/spatie/laravel-csp-rust/settings/environments); repository features are at [settings](https://github.com/spatie/laravel-csp-rust/settings). The command exits nonzero if setup remains incomplete, leaves the configured files in place, and prints the remaining steps:

1. Review Cargo.toml and `cargo package --list`, and require [green CI](https://github.com/spatie/laravel-csp-rust/actions/workflows/ci.yml).
2. Obtain explicit authorization for the first stable manual crates.io publication. If the manifest has `publish = false`, remove it only when authorized. Use a local crates.io token for this initial publication, not a GitHub Actions secret. Trusted publishing cannot create a new crate.
3. After the crate exists, open [spatie-laravel-csp settings](https://crates.io/crates/spatie-laravel-csp/settings) and add a GitHub trusted publisher: owner `spatie`, repository `laravel-csp-rust`, workflow `release.yml`, environment `release`.

The configurator never tags, pushes or publishes. Later authorized releases use the generated workflow and must be the next stable patch on `main`; major and minor releases are rejected. See [releasing](docs/releasing.md).

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/laravel-csp-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Spatie's original Laravel CSP package and contributors](https://github.com/spatie/laravel-csp)
- [All contributors](https://github.com/spatie/laravel-csp-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/laravel-csp-rust/blob/main/LICENSE.md).
