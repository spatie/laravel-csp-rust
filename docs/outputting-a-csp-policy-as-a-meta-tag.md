---
title: Outputting a CSP policy as a meta tag
weight: 7
---

In rare circumstances, a large site may have so many external connections that its CSP header exceeds the maximum header size. Or you might be generating a static page without control over the response headers. The CSP specification allows an enforcing policy in a meta tag in the head of a webpage.

Build a policy and call `meta_tag()`:

```rust
use spatie_csp::{Policy, presets::Basic};

let mut policy = Policy::new();
policy.preset(&Basic, None)?;
let tag = policy.meta_tag();
# assert!(tag.starts_with("<meta http-equiv=\"Content-Security-Policy\""));
# Ok::<(), spatie_csp::Error>(())
```

For a request-specific configured policy, call `laravel::config().section::<Config>().build_policy(laravel::view::csp_nonce().as_deref())?.meta_tag()`. Pass the result to the template and render it in `<head>` with `{{ csp_meta | safe }}`. Only mark this package's escaped output as safe, never arbitrary user input. Place the meta tag before the resources it should protect.

Meta tags do not support report-only policies. Use `Content-Security-Policy-Report-Only` headers for those. Browsers also ignore `frame-ancestors`, `sandbox`, `report-uri` and `report-to` in meta policies; the helper omits them. The helper escapes attribute values and returns an empty string for an empty policy. An HTTP header remains the preferred option.
