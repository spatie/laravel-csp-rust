# Changelog

All notable changes to `spatie-laravel-csp` will be documented in this file.

## 0.1.2 - Unreleased

- Require Package Tools >=0.1.10, <1.0 and Laravel Rust >=0.3.0, <1.0. Laravel Rust 0.1 and 0.2 are no longer supported.
- Use `Package<Config>` internally so nested package providers have distinct identities. The public `impl ServiceProvider` return type is unchanged.
- Test Laravel Rust 0.3, 0.4 and latest without older Package Tools pins.

## 0.1.1 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## 0.1.0 - 2026-12-02

- Initial release.
- Ordered CSP policy builder, typed directives and keywords, and all 48 service presets.
- Native Laravel request nonces for templates and Vite, with customizable generators.
- Enforcing and report-only middleware, reporting endpoints, route policies and meta tags.
- Package-tools provider, typed environment settings and customizable policy builders.
