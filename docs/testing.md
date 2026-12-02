---
title: Testing
weight: 9
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked --list
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

README.md and all Markdown pages in docs/ participate in rustdoc tests. Setup lines prefixed with `# ` compile and execute but are hidden in rendered rustdoc. Assertions check the examples' results.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. An audit requires access to the RustSec advisory database.

## Test application

`tests/provider.rs` follows Laravel's [package testing setup](https://laravel.com/rust/docs/packages#testing-packages). Its `configure()` helper returns an `ApplicationBuilder` using `for_testing(env!("CARGO_MANIFEST_DIR"))`, registers the package provider and middleware, and adds host-owned routes. Each test builds a fresh application.

Requests verify nonce agreement between headers, rendered templates and Vite assets; concurrent request isolation; route overrides; reporting settings; custom policy and nonce implementations; disabled settings; and debug errors. `tests/policy.rs` covers observable serialization, validation, Trusted Types and HTML escaping. `tests/presets.rs` compares every service preset with the original package's snapshots.

For a test with custom settings, use `#[laravel::test]` without an `Application` argument and build from `configure().with_config(...).create()` inside the test. Keep shared application setup in these helpers; do not share a booted application across tests. When tests span multiple files, move the helpers into `tests/common/mod.rs` and pass `common::create` to the macro.

No database, external service or GitHub token is required. Keep Cargo.lock committed after configuration. Packaging lists the intended files without publishing; `publish = false` remains enabled.
