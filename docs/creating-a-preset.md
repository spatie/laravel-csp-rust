---
title: Creating a preset
weight: 5
---

An example of a CSP directive is `script-src`. If this has the value `'self' www.google.com`, your site can only load scripts from its own domain or `www.google.com`. Mozilla maintains [a list of CSP directives](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy).

Certain directive values need quotes, such as `'self'`, `'none'` and `'unsafe-inline'`. Use `Keyword` and the package adds those quotes. Script and style hashes are detected and quoted automatically.

```rust
use spatie_csp::{Directive, Error, Keyword, Policy, Preset};

#[derive(Debug)]
struct MyCspPreset;

impl Preset for MyCspPreset {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        policy
            .add(Directive::Script, Keyword::Self_)?
            .add(Directive::Script, "www.google.com")?
            .add(Directive::Style, "sha256-hash")?
            .add_nonce(Directive::Script, nonce)?;
        Ok(())
    }
}
# let mut config = spatie_csp::Config::default();
config.policy.preset(MyCspPreset);
# assert!(config.build_policy(None)?.to_string().contains("www.google.com"));
# Ok::<(), Error>(())
```

Inside `with_config`, use `config.section_mut::<Config>().policy.preset(MyCspPreset)` to register it. Presets run in order, followed by global directives. Repeated values appear only once. Adding `Keyword::None` replaces all earlier values for that directive; adding another source afterward removes `'none'`. Mixing `none` with other sources in one operation returns `Error::NoneWithOtherSources`.

Use `add_many` for several values and a Rust loop for several directives:

```rust
# use spatie_csp::{Directive, Keyword, Policy, Value};
# let mut policy = Policy::new();
for directive in [Directive::Script, Directive::Style] {
    policy.add_many(directive, [Keyword::Self_.into(), "www.google.com".into()])?;
}
policy.add(Directive::UpgradeInsecureRequests, Value::NoValue)?;
# assert_eq!(policy.to_string(), "script-src 'self' www.google.com;style-src 'self' www.google.com;upgrade-insecure-requests");
# Ok::<(), spatie_csp::Error>(())
```

The builder rejects control characters, non-ASCII source expressions and semicolons rather than allowing directive or HTTP header injection. Encode international domain names as ASCII. `add` and `add_many` return `Result<&mut Policy, Error>`; use `?` to propagate errors. Configuration callbacks cannot return errors, so construct fallible policies beforehand and move them into the callback.

## Trusted Types

Use `Directive::TrustedTypes` to allow specific Trusted Types policy names. Combine it with `Directive::RequireTrustedTypesFor` to require Trusted Types for script injection sinks:

```rust
# use spatie_csp::{Directive, Keyword, Policy};
# let mut policy = Policy::new();
policy.add_many(Directive::TrustedTypes, ["default".into(), "my-policy".into()])?
    .add(Directive::RequireTrustedTypesFor, Keyword::Script)?;
# assert_eq!(policy.to_string(), "trusted-types default my-policy;require-trusted-types-for 'script'");
# Ok::<(), spatie_csp::Error>(())
```

Policy names are not quoted. Use `Keyword::AllowDuplicates` alongside policy names to allow more than one policy with the same name. Use `Keyword::None` on its own to disallow policy creation, or `"*"` to allow any name.

## Custom policies

Implement `PolicyBuilder` when presets are not enough. Its `build(&self, nonce: Option<&str>) -> Result<Policy, Error>` method constructs the complete policy. Assign it to `custom_policy` or `custom_report_only_policy` using `Arc::new(...)`. Configured reporting settings are applied afterward. Builders and presets must be `Debug + Send + Sync`; keep request state in the supplied nonce, not in a shared singleton.
