//! PHP preset snapshots exercised through the public Rust API.
use spatie_csp::{Policy, presets::*};
#[test]
fn adobe_fonts() {
    let mut policy = Policy::new();
    policy.preset(&AdobeFonts, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/AdobeFonts.txt")
    );
}
#[test]
fn alchemer() {
    let mut policy = Policy::new();
    policy.preset(&Alchemer, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Alchemer.txt")
    );
}
#[test]
fn algolia() {
    let mut policy = Policy::new();
    policy.preset(&Algolia, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Algolia.txt")
    );
}
#[test]
fn basic() {
    let mut policy = Policy::new();
    policy.preset(&Basic, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Basic.txt")
    );
}
#[test]
fn bootstrap() {
    let mut policy = Policy::new();
    policy.preset(&Bootstrap, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Bootstrap.txt")
    );
}
#[test]
fn bunny_fonts() {
    let mut policy = Policy::new();
    policy.preset(&BunnyFonts, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/BunnyFonts.txt")
    );
}
#[test]
fn chargebee() {
    let mut policy = Policy::new();
    policy.preset(&Chargebee, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Chargebee.txt")
    );
}
#[test]
fn clarity() {
    let mut policy = Policy::new();
    policy.preset(&Clarity, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Clarity.txt")
    );
}
#[test]
fn cloudflare_cdn() {
    let mut policy = Policy::new();
    policy.preset(&CloudflareCdn, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/CloudflareCdn.txt")
    );
}
#[test]
fn cloudflare_turnstile() {
    let mut policy = Policy::new();
    policy.preset(&CloudflareTurnstile, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/CloudflareTurnstile.txt")
    );
}
#[test]
fn cloudflare_web_analytics() {
    let mut policy = Policy::new();
    policy.preset(&CloudflareWebAnalytics, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/CloudflareWebAnalytics.txt")
    );
}
#[test]
fn cookiebot() {
    let mut policy = Policy::new();
    policy.preset(&Cookiebot, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Cookiebot.txt")
    );
}
#[test]
fn fathom() {
    let mut policy = Policy::new();
    policy.preset(&Fathom, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Fathom.txt")
    );
}
#[test]
fn featurebase() {
    let mut policy = Policy::new();
    policy.preset(&Featurebase, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Featurebase.txt")
    );
}
#[test]
fn firebase() {
    let mut policy = Policy::new();
    policy.preset(&Firebase, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Firebase.txt")
    );
}
#[test]
fn google_ads() {
    let mut policy = Policy::new();
    policy.preset(&GoogleAds, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleAds.txt")
    );
}
#[test]
fn google_analytics() {
    let mut policy = Policy::new();
    policy.preset(&GoogleAnalytics, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleAnalytics.txt")
    );
}
#[test]
fn google_fonts() {
    let mut policy = Policy::new();
    policy.preset(&GoogleFonts, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleFonts.txt")
    );
}
#[test]
fn google_looker_studio() {
    let mut policy = Policy::new();
    policy.preset(&GoogleLookerStudio, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleLookerStudio.txt")
    );
}
#[test]
fn google_maps() {
    let mut policy = Policy::new();
    policy.preset(&GoogleMaps, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleMaps.txt")
    );
}
#[test]
fn google_recaptcha() {
    let mut policy = Policy::new();
    policy.preset(&GoogleRecaptcha, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleRecaptcha.txt")
    );
}
#[test]
fn google_tag_manager() {
    let mut policy = Policy::new();
    policy.preset(&GoogleTagManager, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleTagManager.txt")
    );
}
#[test]
fn google_tlds() {
    let mut policy = Policy::new();
    policy.preset(&GoogleTlds, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/GoogleTlds.txt")
    );
}
#[test]
fn hcaptcha() {
    let mut policy = Policy::new();
    policy.preset(&Hcaptcha, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Hcaptcha.txt")
    );
}
#[test]
fn heap_analytics() {
    let mut policy = Policy::new();
    policy.preset(&HeapAnalytics, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/HeapAnalytics.txt")
    );
}
#[test]
fn hireroad() {
    let mut policy = Policy::new();
    policy.preset(&Hireroad, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Hireroad.txt")
    );
}
#[test]
fn hot_jar() {
    let mut policy = Policy::new();
    policy.preset(&HotJar, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/HotJar.txt")
    );
}
#[test]
fn hub_spot() {
    let mut policy = Policy::new();
    policy.preset(&HubSpot, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/HubSpot.txt")
    );
}
#[test]
fn intercom() {
    let mut policy = Policy::new();
    policy.preset(&Intercom, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Intercom.txt")
    );
}
#[test]
fn j_query() {
    let mut policy = Policy::new();
    policy.preset(&JQuery, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/JQuery.txt")
    );
}
#[test]
fn js_delivr() {
    let mut policy = Policy::new();
    policy.preset(&JsDelivr, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/JsDelivr.txt")
    );
}
#[test]
fn laravel_pulse() {
    let mut policy = Policy::new();
    policy.preset(&LaravelPulse, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/LaravelPulse.txt")
    );
}
#[test]
fn maze() {
    let mut policy = Policy::new();
    policy.preset(&Maze, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Maze.txt")
    );
}
#[test]
fn meta_pixel() {
    let mut policy = Policy::new();
    policy.preset(&MetaPixel, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/MetaPixel.txt")
    );
}
#[test]
fn plain() {
    let mut policy = Policy::new();
    policy.preset(&Plain, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Plain.txt")
    );
}
#[test]
fn plausible_analytics() {
    let mut policy = Policy::new();
    policy.preset(&PlausibleAnalytics, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/PlausibleAnalytics.txt")
    );
}
#[test]
fn posthog() {
    let mut policy = Policy::new();
    policy.preset(&Posthog, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Posthog.txt")
    );
}
#[test]
fn rollbar() {
    let mut policy = Policy::new();
    policy.preset(&Rollbar, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Rollbar.txt")
    );
}
#[test]
fn sentry() {
    let mut policy = Policy::new();
    policy.preset(&Sentry, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Sentry.txt")
    );
}
#[test]
fn stripe() {
    let mut policy = Policy::new();
    policy.preset(&Stripe, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Stripe.txt")
    );
}
#[test]
fn survey_monkey() {
    let mut policy = Policy::new();
    policy.preset(&SurveyMonkey, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/SurveyMonkey.txt")
    );
}
#[test]
fn there_there() {
    let mut policy = Policy::new();
    policy.preset(&ThereThere, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/ThereThere.txt")
    );
}
#[test]
fn ticket_tailor() {
    let mut policy = Policy::new();
    policy.preset(&TicketTailor, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/TicketTailor.txt")
    );
}
#[test]
fn tolt() {
    let mut policy = Policy::new();
    policy.preset(&Tolt, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Tolt.txt")
    );
}
#[test]
fn track_js() {
    let mut policy = Policy::new();
    policy.preset(&TrackJs, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/TrackJs.txt")
    );
}
#[test]
fn vimeo() {
    let mut policy = Policy::new();
    policy.preset(&Vimeo, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Vimeo.txt")
    );
}
#[test]
fn visual_website_optimizer() {
    let mut policy = Policy::new();
    policy.preset(&VisualWebsiteOptimizer, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/VisualWebsiteOptimizer.txt")
    );
}
#[test]
fn whereby() {
    let mut policy = Policy::new();
    policy.preset(&Whereby, None).unwrap();
    assert_eq!(
        policy.to_string(),
        include_str!("fixtures/presets/Whereby.txt")
    );
}
