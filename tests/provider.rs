//! Requests through a consuming Laravel application.
use std::sync::Arc;

use laravel::foundation::ApplicationBuilder;
use laravel::http::{Next, Request, Response, middleware};
use laravel::testing::prelude::*;
use spatie_csp::{
    AddCspHeaders, Config, Directive, Error, Keyword, NonceGenerator, Policy, PolicyBuilder,
    presets::Basic, service_provider,
};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_middleware(|middleware, _| {
            middleware.append(AddCspHeaders::new());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/host", async || {
                    laravel::view::csp_nonce().unwrap_or_default()
                });
                route
                    .get("/widget", async || "widget")
                    .middleware(AddCspHeaders::using(spatie_csp::presets::GoogleFonts));
                route.get("/existing", async || {
                    Response::new("existing")
                        .with_header("content-security-policy", "default-src 'none'")
                });
                route.get("/existing-report", async || {
                    Response::new("existing")
                        .with_header("content-security-policy-report-only", "default-src 'none'")
                });
                route.get("/error", async || laravel::abort(500));
                route.get("/view", async || laravel::view::view("csp::nonce", ()));
            });
        })
        .with_views(|views, _| {
            views.namespace("csp", laravel::embed!("tests/fixtures/views"));
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn native_nonce_is_used_by_policy_template_and_vite(app: Application) {
    let response = app.get("/view").await;
    response.assert_ok();
    let body = response.text();
    let nonce = body
        .split("data-nonce=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(!nonce.is_empty());
    response.assert_header_contains(
        "content-security-policy",
        &format!("script-src 'self' 'nonce-{nonce}'"),
    );
    response.assert_header_contains(
        "content-security-policy",
        &format!("style-src 'self' 'nonce-{nonce}'"),
    );
    assert!(body.contains(&format!("nonce=\"{nonce}\"")));
    let next = app.get("/host").await;
    assert_ne!(nonce, next.text());
    next.assert_header_contains(
        "content-security-policy",
        &format!("'nonce-{}'", next.text()),
    );
}

#[laravel::test]
async fn production_vite_tags_share_the_request_nonce() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("public/build/.vite")).unwrap();
    std::fs::write(
        root.path().join("public/build/.vite/manifest.json"),
        r#"{"resources/js/app.js":{"file":"assets/app.js","css":["assets/app.css"]}}"#,
    )
    .unwrap();
    let app = configure()
        .for_testing(root.path())
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/assets", async || {
                    laravel::view::vite(["resources/js/app.js"])
                });
            });
        })
        .create();
    let response = app.get("/assets").await;
    response.assert_ok();
    let body = response.text();
    let nonce = body
        .split("nonce=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert_eq!(body.matches(&format!("nonce=\"{nonce}\"")).count(), 2);
    response.assert_header_contains("content-security-policy", &format!("'nonce-{nonce}'"));
}

#[laravel::test]
async fn concurrent_requests_have_isolated_nonces() {
    let app = create();
    let (first, second) = tokio::join!(app.get("/host"), app.get("/host"));
    assert_ne!(first.text(), second.text());
    first.assert_header_contains(
        "content-security-policy",
        &format!("'nonce-{}'", first.text()),
    );
    second.assert_header_contains(
        "content-security-policy",
        &format!("'nonce-{}'", second.text()),
    );
}

#[laravel::test]
async fn package_configuration_reads_environment_and_application_overrides() {
    let app = configure().with_env("CSP_ENABLED", "false").create();
    app.get("/host")
        .await
        .assert_ok()
        .assert_header_missing("content-security-policy")
        .assert_see("");
    let app = configure()
        .with_env("CSP_ENABLED", "false")
        .with_config(|config, _| {
            config.section_mut::<Config>().enabled = true;
            config.section_mut::<Config>().nonce_enabled = false;
        })
        .create();
    app.get("/host").await.assert_ok().assert_header(
        "content-security-policy",
        include_str!("fixtures/presets/Basic.txt"),
    );
}

#[laravel::test]
#[should_panic(expected = "CSP_ENABLED")]
fn malformed_environment_settings_stop_startup() {
    configure().with_env("CSP_ENABLED", "invalid").create();
}

#[laravel::test(app = create)]
async fn route_and_existing_headers_take_precedence(app: Application) {
    app.get("/widget").await.assert_ok().assert_header(
        "content-security-policy",
        include_str!("fixtures/presets/GoogleFonts.txt"),
    );
    app.get("/existing")
        .await
        .assert_header("content-security-policy", "default-src 'none'");
    app.get("/existing-report")
        .await
        .assert_header("content-security-policy-report-only", "default-src 'none'")
        .assert_header_missing("content-security-policy");
    app.get("/host")
        .await
        .assert_header_contains("content-security-policy", "object-src 'none'");
}

#[laravel::test]
async fn report_only_and_reporting_use_separate_settings_and_fallbacks() {
    for separate in [false, true] {
        let app = configure()
            .with_env("CSP_REPORT_URI", "https://reports.example/enforce")
            .with_env("CSP_REPORT_TO", "enforce")
            .with_config(move |config, _| {
                let config = config.section_mut::<Config>();
                config.report_only.preset(Basic);
                config
                    .policy
                    .directives
                    .add(Directive::Script, "cdn.example")
                    .unwrap();
                config
                    .report_only
                    .directives
                    .add(Directive::Script, Keyword::StrictDynamic)
                    .unwrap();
                if separate {
                    config.report_only_uri = "https://reports.example/reportOnly".into();
                    config.report_only_to = "observe".into();
                }
                config.reporting_endpoints = vec![
                    ("enforce".into(), "https://reports.example/enforce".into()),
                    (
                        "observe".into(),
                        "https://reports.example/reportOnly".into(),
                    ),
                ];
            })
            .create();
        let response = app.get("/host").await;
        let nonce = response.text();
        response.assert_header_contains(
            "content-security-policy",
            "report-uri https://reports.example/enforce;report-to enforce",
        );
        response.assert_header_contains(
            "content-security-policy",
            &format!("'nonce-{nonce}' cdn.example"),
        );
        response.assert_header_contains(
            "content-security-policy-report-only",
            &format!("'nonce-{nonce}' 'strict-dynamic'"),
        );
        response.assert_header_contains(
            "content-security-policy-report-only",
            if separate {
                "report-uri https://reports.example/reportOnly;report-to observe"
            } else {
                "report-uri https://reports.example/enforce;report-to enforce"
            },
        );
        response.assert_header("reporting-endpoints", "enforce=\"https://reports.example/enforce\", observe=\"https://reports.example/reportOnly\"");
    }
}

#[derive(Debug)]
struct FixedNonce;
impl NonceGenerator for FixedNonce {
    fn generate(&self) -> Result<String, Error> {
        Ok("dGVzdC1ub25jZS1nZW5lcmF0b3I=".into())
    }
}

#[derive(Debug)]
struct CustomPolicy;
impl PolicyBuilder for CustomPolicy {
    fn build(&self, nonce: Option<&str>) -> Result<Policy, Error> {
        let mut policy = Policy::new();
        policy
            .add(Directive::Script, Keyword::StrictDynamic)?
            .add_nonce(Directive::Script, nonce)?;
        Ok(policy)
    }
}

#[laravel::test]
async fn custom_nonce_generators_and_policy_builders_are_used() {
    let app = configure()
        .with_config(|config, _| {
            let config = config.section_mut::<Config>();
            config.nonce_generator = Arc::new(FixedNonce);
            config.custom_policy = Some(Arc::new(CustomPolicy));
        })
        .create();
    app.get("/host").await.assert_ok().assert_header(
        "content-security-policy",
        "script-src 'strict-dynamic' 'nonce-dGVzdC1ub25jZS1nZW5lcmF0b3I='",
    );
}

#[middleware]
async fn upstream_nonce(request: Request, next: Next) -> Response {
    laravel::view::use_csp_nonce("dXBzdHJlYW0tbm9uY2U=");
    next.run(request).await
}

#[laravel::test]
async fn reuses_nonces_registered_by_earlier_native_middleware() {
    let app = configure()
        .with_middleware(|middleware, _| {
            middleware.prepend(upstream_nonce);
        })
        .create();
    app.get("/host")
        .await
        .assert_see("dXBzdHJlYW0tbm9uY2U=")
        .assert_header_contains("content-security-policy", "'nonce-dXBzdHJlYW0tbm9uY2U='");
}

#[laravel::test]
async fn debug_errors_and_hot_reloading_skip_headers() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("public")).unwrap();
    std::fs::write(root.path().join("public/hot"), "http://localhost:5173").unwrap();
    let app = configure().with_env("APP_DEBUG", "true").create();
    app.get("/error")
        .await
        .assert_status(500)
        .assert_header_missing("content-security-policy");
    let app = configure()
        .for_testing(root.path())
        .with_env("APP_DEBUG", "true")
        .create();
    app.get("/host")
        .await
        .assert_ok()
        .assert_header_missing("content-security-policy");
    let app = configure()
        .for_testing(root.path())
        .with_env("APP_DEBUG", "true")
        .with_env("CSP_ENABLED_WHILE_HOT_RELOADING", "true")
        .create();
    app.get("/host")
        .await
        .assert_ok()
        .assert_header_present("content-security-policy");
}

#[derive(Debug)]
struct BrokenNonce;
impl NonceGenerator for BrokenNonce {
    fn generate(&self) -> Result<String, Error> {
        Err(Error::Nonce("entropy unavailable".into()))
    }
}

#[laravel::test]
async fn nonce_generation_failure_never_serves_an_unprotected_page() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<Config>().nonce_generator = Arc::new(BrokenNonce);
        })
        .create();
    app.get("/host").await.assert_status(500);
}

#[laravel::test]
async fn empty_policies_do_not_emit_headers() {
    let app = configure()
        .with_env("CSP_REPORT_URI", "https://reports.example")
        .with_config(|config, _| {
            config.section_mut::<Config>().policy.presets.clear();
        })
        .create();
    app.get("/host")
        .await
        .assert_ok()
        .assert_header_missing("content-security-policy")
        .assert_header_missing("content-security-policy-report-only")
        .assert_header_missing("reporting-endpoints");
}
