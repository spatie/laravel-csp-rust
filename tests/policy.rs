//! Policy builder contracts, ported from the PHP policy tests.
use base64::Engine;
use spatie_csp::{
    Directive as D, Error, Keyword as K, NonceGenerator, Policy, RandomNonce, Scheme, Value,
};

#[test]
fn appends_deduplicates_and_quotes_sources_in_insertion_order() {
    let mut policy = Policy::new();
    policy
        .add(D::Script, K::Self_)
        .unwrap()
        .add_many(
            D::Script,
            [
                "cdn.example analytics.example".into(),
                K::UnsafeEval.into(),
                "sha256-aBc=".into(),
            ],
        )
        .unwrap()
        .add(D::Script, "cdn.example")
        .unwrap()
        .add(D::Img, Scheme::DATA)
        .unwrap()
        .add(D::UpgradeInsecureRequests, Value::NoValue)
        .unwrap();
    assert_eq!(
        policy.to_string(),
        "script-src 'self' cdn.example analytics.example 'unsafe-eval' 'sha256-aBc=';img-src data:;upgrade-insecure-requests"
    );
}

#[test]
fn none_replaces_sources_and_later_sources_replace_none() {
    let mut policy = Policy::new();
    policy
        .add(D::Script, "cdn.example")
        .unwrap()
        .add(D::Script, K::None)
        .unwrap();
    assert_eq!(policy.to_string(), "script-src 'none'");
    policy.add(D::Script, K::Self_).unwrap();
    assert_eq!(policy.to_string(), "script-src 'self'");
    let before = policy.clone();
    assert_eq!(
        policy.add_many(D::Script, [K::None.into(), "cdn.example".into()]),
        Err(Error::NoneWithOtherSources)
    );
    assert_eq!(policy, before);
}

#[test]
fn rejects_header_and_directive_injection_without_mutation() {
    for value in [
        "cdn.example;script-src *",
        "cdn.example\r\nX-Injected: yes",
        "cdn.example\tunsafe",
        "cdn.example\0",
        "é.example",
    ] {
        let mut policy = Policy::new();
        assert!(
            policy
                .add_many(D::Script, [K::Self_.into(), value.into()])
                .is_err()
        );
        assert!(policy.is_empty());
    }
    for nonce in ["", "hello world", "nonce';script-src *", "bad\"nonce"] {
        assert!(Policy::new().add_nonce(D::Script, Some(nonce)).is_err());
    }
}

#[test]
fn trusted_types_policy_names_are_not_quoted_or_mistaken_for_hashes() {
    let mut policy = Policy::new();
    policy
        .add_many(
            D::TrustedTypes,
            [
                "default".into(),
                "sha256-policy".into(),
                K::AllowDuplicates.into(),
            ],
        )
        .unwrap()
        .add(D::RequireTrustedTypesFor, K::Script)
        .unwrap();
    assert_eq!(
        policy.to_string(),
        "trusted-types default sha256-policy 'allow-duplicates';require-trusted-types-for 'script'"
    );
}

#[test]
fn meta_tags_escape_attributes_and_omit_unsupported_directives() {
    let mut policy = Policy::new();
    policy
        .add(D::Img, "https://images.example/a?x=1&y=\"<tag>\"")
        .unwrap()
        .add(D::FrameAncestors, K::None)
        .unwrap()
        .add(D::Sandbox, Value::NoValue)
        .unwrap()
        .report_uri("https://reports.example")
        .unwrap();
    assert_eq!(
        policy.meta_tag(),
        "<meta http-equiv=\"Content-Security-Policy\" content=\"img-src https://images.example/a?x=1&amp;y=&quot;&lt;tag&gt;&quot;\">"
    );
    assert!(Policy::new().meta_tag().is_empty());
}

#[test]
fn generated_nonces_have_256_bits_of_entropy_and_are_not_reused() {
    let first = RandomNonce.generate().unwrap();
    let second = RandomNonce.generate().unwrap();
    assert_eq!(
        base64::engine::general_purpose::STANDARD
            .decode(&first)
            .unwrap()
            .len(),
        32
    );
    assert_ne!(first, second);
}
