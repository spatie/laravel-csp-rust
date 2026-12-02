---
title: Reporting CSP errors
weight: 8
---

## In the browser

Instead of outright blocking violations, configure a report-only policy. Requests will still be made, but violations appear in the browser's console. This is useful for trying a new policy without breaking your site.

```rust
# use spatie_csp::{Config, Directive, Keyword, presets::Basic};
# let mut config = Config::default();
config.report_only.preset(Basic);
config.report_only.directives.add(Directive::Script, Keyword::StrictDynamic)?;
# assert!(config.build_report_only_policy(None)?.to_string().contains("'strict-dynamic'"));
# Ok::<(), spatie_csp::Error>(())
```

The enforcing policy still applies. To run only in report-only mode, clear `config.policy.presets` and leave its directives empty. An empty policy does not emit a header, even when reporting settings are present.

## To an external URL

Violations can be reported to an endpoint. There are two directives:

- `report-uri` is deprecated but remains supported by many browsers. Set `report_uri` or `CSP_REPORT_URI`.
- `report-to` names an endpoint in the `Reporting-Endpoints` header. Set `report_to` or `CSP_REPORT_TO`, then define the endpoint URL in `reporting_endpoints`.

You can configure both during the transition:

```rust
# let mut config = spatie_csp::Config::default();
config.report_uri = "https://example.com/csp-reports".into();
config.report_to = "default".into();
config.reporting_endpoints.push(("default".into(), "https://example.com/csp-reports".into()));
# let policy = config.build_policy(None)?.to_string();
# assert!(policy.ends_with("report-uri https://example.com/csp-reports;report-to default"));
# Ok::<(), spatie_csp::Error>(())
```

[Report URI](https://report-uri.com/) is a service built for receiving violation reports. The package sets reporting headers; it does not install a report receiver. If you host your own endpoint, accept untrusted JSON reports, limit request sizes and rate-limit submissions.

To use separate enforcing and report-only endpoints, set `report_only_uri` and `report_only_to` (or `CSP_REPORT_ONLY_URI` and `CSP_REPORT_ONLY_TO`). An empty value falls back to `report_uri` or `report_to`. Define both endpoint names in `reporting_endpoints` when using separate Reporting API groups.
