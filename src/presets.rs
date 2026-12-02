//! Service presets ported from spatie/laravel-csp at `b878b5f33160822a39129022f28e274d1d3f0808`.

use crate::{Directive, Error, Keyword, Policy, Preset, Scheme};

/// Sources needed by AdobeFonts.
#[derive(Debug, Clone, Copy, Default)]
pub struct AdobeFonts;
impl Preset for AdobeFonts {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Connect, ["performance.typekit.net".into()])?;
        policy.add_many(Directive::Font, ["use.typekit.net".into()])?;
        policy.add_many(
            Directive::Img,
            [Keyword::Self_.into(), "p.typekit.net".into()],
        )?;
        policy.add_many(
            Directive::Script,
            [Keyword::Self_.into(), "use.typekit.net".into()],
        )?;
        policy.add_many(
            Directive::Style,
            [
                Keyword::Self_.into(),
                Keyword::UnsafeInline.into(),
                "p.typekit.net".into(),
                "use.typekit.net".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by Alchemer.
#[derive(Debug, Clone, Copy, Default)]
pub struct Alchemer;
impl Preset for Alchemer {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Frame, ["survey.alchemer.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Algolia.
#[derive(Debug, Clone, Copy, Default)]
pub struct Algolia;
impl Preset for Algolia {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Connect,
            [
                "https://*.algolia.net".into(),
                "https://*.algolianet.com".into(),
                "https://*.algolia.io".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by Basic.
#[derive(Debug, Clone, Copy, Default)]
pub struct Basic;
impl Preset for Basic {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        policy.add_many(Directive::Base, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Connect, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Default, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Font, [Keyword::Self_.into()])?;
        policy.add_many(Directive::FormAction, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Frame, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Img, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Media, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Object, [Keyword::None.into()])?;
        policy.add_many(Directive::Script, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Style, [Keyword::Self_.into()])?;
        policy.add_nonce(Directive::Script, nonce)?;
        policy.add_nonce(Directive::Style, nonce)?;
        Ok(())
    }
}

/// Sources needed by Bootstrap.
#[derive(Debug, Clone, Copy, Default)]
pub struct Bootstrap;
impl Preset for Bootstrap {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Style,
            ["data:".into(), "https://maxcdn.bootstrapcdn.com".into()],
        )?;
        policy.add_many(
            Directive::Font,
            ["data:".into(), "https://maxcdn.bootstrapcdn.com".into()],
        )?;
        policy.add_many(Directive::Img, [Scheme::DATA.into()])?;
        Ok(())
    }
}

/// Sources needed by BunnyFonts.
#[derive(Debug, Clone, Copy, Default)]
pub struct BunnyFonts;
impl Preset for BunnyFonts {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Style, ["fonts.bunny.net".into()])?;
        policy.add_many(Directive::Font, ["fonts.bunny.net".into()])?;
        Ok(())
    }
}

/// Sources needed by Chargebee.
#[derive(Debug, Clone, Copy, Default)]
pub struct Chargebee;
impl Preset for Chargebee {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Frame, ["js.chargebee.com".into()])?;
        policy.add_many(Directive::Script, ["js.chargebee.com".into()])?;
        policy.add_many(Directive::ScriptElem, ["js.chargebee.com".into()])?;
        policy.add_many(Directive::StyleElem, ["js.chargebee.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Clarity.
#[derive(Debug, Clone, Copy, Default)]
pub struct Clarity;
impl Preset for Clarity {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Connect, ["https://*.clarity.ms".into()])?;
        policy.add_many(Directive::Script, ["https://*.clarity.ms".into()])?;
        policy.add_many(Directive::Img, ["https://*.clarity.ms".into()])?;
        policy.add_many(Directive::Connect, ["https://c.bing.com".into()])?;
        policy.add_many(Directive::Script, ["https://c.bing.com".into()])?;
        policy.add_many(Directive::Img, ["https://c.bing.com".into()])?;
        Ok(())
    }
}

/// Sources needed by CloudflareCdn.
#[derive(Debug, Clone, Copy, Default)]
pub struct CloudflareCdn;
impl Preset for CloudflareCdn {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Style, ["https://cdnjs.cloudflare.com".into()])?;
        policy.add_many(Directive::Script, ["https://cdnjs.cloudflare.com".into()])?;
        policy.add_many(Directive::Font, ["https://cdnjs.cloudflare.com".into()])?;
        Ok(())
    }
}

/// Sources needed by CloudflareTurnstile.
#[derive(Debug, Clone, Copy, Default)]
pub struct CloudflareTurnstile;
impl Preset for CloudflareTurnstile {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Frame,
            ["https://challenges.cloudflare.com".into()],
        )?;
        policy.add_many(
            Directive::Script,
            ["https://challenges.cloudflare.com".into()],
        )?;
        Ok(())
    }
}

/// Sources needed by CloudflareWebAnalytics.
#[derive(Debug, Clone, Copy, Default)]
pub struct CloudflareWebAnalytics;
impl Preset for CloudflareWebAnalytics {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Connect, ["cloudflareinsights.com".into()])?;
        policy.add_many(Directive::Script, ["static.cloudflareinsights.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Cookiebot.
#[derive(Debug, Clone, Copy, Default)]
pub struct Cookiebot;
impl Preset for Cookiebot {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            [
                "https://consent.cookiebot.com".into(),
                "https://consentcdn.cookiebot.com".into(),
                "https://consent.cookiebot.eu".into(),
                "https://consentcdn.cookiebot.eu".into(),
            ],
        )?;
        policy.add_many(
            Directive::Connect,
            [
                "https://consent.cookiebot.com".into(),
                "https://consentcdn.cookiebot.com".into(),
                "https://consent.cookiebot.eu".into(),
                "https://consentcdn.cookiebot.eu".into(),
            ],
        )?;
        policy.add_many(
            Directive::Frame,
            [
                "https://consentcdn.cookiebot.com".into(),
                "https://consentcdn.cookiebot.eu".into(),
            ],
        )?;
        policy.add_many(Directive::Img, ["https://imgsct.cookiebot.com".into()])?;
        policy.add_many(Directive::Style, [Keyword::UnsafeInline.into()])?;
        Ok(())
    }
}

/// Sources needed by Fathom.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fathom;
impl Preset for Fathom {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Img, ["cdn.usefathom.com".into()])?;
        policy.add_many(Directive::Script, ["cdn.usefathom.com".into()])?;
        policy.add_many(Directive::Connect, ["cdn.usefathom.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Featurebase.
#[derive(Debug, Clone, Copy, Default)]
pub struct Featurebase;
impl Preset for Featurebase {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            [
                "https://do.featurebase.app".into(),
                "https://sdk.featurebase.app".into(),
            ],
        )?;
        policy.add_many(
            Directive::Style,
            [
                "https://do.featurebase.app".into(),
                "https://fonts.googleapis.com".into(),
            ],
        )?;
        policy.add_many(Directive::Font, ["https://fonts.gstatic.com".into()])?;
        policy.add_many(
            Directive::Connect,
            [
                "https://*.featurebase.app".into(),
                "wss://*.featurebase.app".into(),
            ],
        )?;
        policy.add_many(Directive::Frame, ["https://*.featurebase.app".into()])?;
        policy.add_many(
            Directive::Img,
            [
                "https://featurebase.app".into(),
                "https://*.featurebase.app".into(),
                "https://*.featurebase-attachments.com".into(),
                "https://fb-usercontent.fra1.cdn.digitaloceanspaces.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Media,
            [
                "https://*.featurebase.app".into(),
                "https://*.featurebase-attachments.com".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by Firebase.
#[derive(Debug, Clone, Copy, Default)]
pub struct Firebase;
impl Preset for Firebase {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            [
                "https://www.gstatic.com".into(),
                "https://www.googleapis.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Connect,
            [
                "https://fcmregistrations.googleapis.com".into(),
                "https://firebaseinstallations.googleapis.com".into(),
                "https://firebase.googleapis.com".into(),
                "https://fcm.googleapis.com".into(),
                "https://www.googleapis.com".into(),
            ],
        )?;
        policy.add_many(Directive::Worker, [Keyword::Self_.into()])?;
        Ok(())
    }
}

/// Sources needed by GoogleAds.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleAds;
impl Preset for GoogleAds {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        policy.add_many(
            Directive::Connect,
            [
                "www.googleadservices.com".into(),
                "pagead2.googlesyndication.com".into(),
                "googleads.g.doubleclick.net".into(),
                "www.google.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "www.googleadservices.com".into(),
                "pagead2.googlesyndication.com".into(),
                "googleads.g.doubleclick.net".into(),
                "www.google.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Script,
            [
                "www.googleadservices.com".into(),
                "pagead2.googlesyndication.com".into(),
                "googleads.g.doubleclick.net".into(),
                "www.google.com".into(),
            ],
        )?;
        policy.add_many(Directive::Img, ["www.googletagmanager.com".into()])?;
        policy.add_many(Directive::Script, ["www.googletagmanager.com".into()])?;
        policy.add_many(Directive::Connect, ["google.com".into()])?;
        policy.add_many(Directive::Img, ["google.com".into()])?;
        policy.add_many(Directive::Connect, ["ad.doubleclick.net".into()])?;
        policy.add_many(Directive::Frame, ["www.googletagmanager.com".into()])?;
        policy.add_nonce(Directive::Script, nonce)?;
        Ok(())
    }
}

/// Sources needed by GoogleAnalytics.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleAnalytics;
impl Preset for GoogleAnalytics {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        policy.add_many(
            Directive::Connect,
            [
                "*.google-analytics.com".into(),
                "*.analytics.google.com".into(),
                "*.g.doubleclick.net".into(),
                "*.google.com".into(),
                "pagead2.googlesyndication.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "*.google-analytics.com".into(),
                "*.analytics.google.com".into(),
                "*.g.doubleclick.net".into(),
                "*.google.com".into(),
                "pagead2.googlesyndication.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Script,
            [
                "*.google-analytics.com".into(),
                "*.analytics.google.com".into(),
                "*.g.doubleclick.net".into(),
                "*.google.com".into(),
                "pagead2.googlesyndication.com".into(),
            ],
        )?;
        policy.add_many(Directive::Frame, ["td.doubleclick.net".into()])?;
        policy.add_nonce(Directive::Script, nonce)?;
        Ok(())
    }
}

/// Sources needed by GoogleFonts.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleFonts;
impl Preset for GoogleFonts {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Style, ["fonts.googleapis.com".into()])?;
        policy.add_many(Directive::Font, ["fonts.gstatic.com".into()])?;
        Ok(())
    }
}

/// Sources needed by GoogleLookerStudio.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleLookerStudio;
impl Preset for GoogleLookerStudio {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Frame, ["https://lookerstudio.google.com".into()])?;
        Ok(())
    }
}

/// Sources needed by GoogleMaps.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleMaps;
impl Preset for GoogleMaps {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            [
                "https://*.googleapis.com".into(),
                "https://*.gstatic.com".into(),
                "*.google.com".into(),
                "https://*.ggpht.com".into(),
                "*.googleusercontent.com".into(),
                "blob:".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "https://*.googleapis.com".into(),
                "https://*.gstatic.com".into(),
                "*.google.com".into(),
                "*.googleusercontent.com".into(),
                "data:".into(),
            ],
        )?;
        policy.add_many(Directive::Frame, ["*.google.com".into()])?;
        policy.add_many(
            Directive::Connect,
            [
                "https://*.googleapis.com".into(),
                "*.google.com".into(),
                "https://*.gstatic.com".into(),
                "data:".into(),
                "blob:".into(),
            ],
        )?;
        policy.add_many(Directive::Font, ["https://fonts.gstatic.com".into()])?;
        policy.add_many(Directive::Style, ["https://fonts.googleapis.com".into()])?;
        policy.add_many(Directive::Worker, ["blob:".into()])?;
        Ok(())
    }
}

/// Sources needed by GoogleRecaptcha.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleRecaptcha;
impl Preset for GoogleRecaptcha {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            [
                "www.google.com/recaptcha/".into(),
                "www.gstatic.com/recaptcha/".into(),
            ],
        )?;
        policy.add_many(
            Directive::Frame,
            [
                "www.google.com/recaptcha/".into(),
                "recaptcha.google.com/recaptcha/".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by GoogleTagManager.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleTagManager;
impl Preset for GoogleTagManager {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        policy.add_many(
            Directive::Connect,
            [
                "*.googletagmanager.com".into(),
                "*.googleadservices.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "*.googletagmanager.com".into(),
                "*.googleadservices.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Frame,
            [
                "*.googletagmanager.com".into(),
                "*.googleadservices.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Script,
            [
                "*.googletagmanager.com".into(),
                "*.googleadservices.com".into(),
            ],
        )?;
        policy.add_nonce(Directive::Script, nonce)?;
        Ok(())
    }
}

/// Sources needed by GoogleTlds.
#[derive(Debug, Clone, Copy, Default)]
pub struct GoogleTlds;
impl Preset for GoogleTlds {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Connect,
            [
                "google.com".into(),
                "*.google.com".into(),
                "*.google.ad".into(),
                "*.google.ae".into(),
                "*.google.com.af".into(),
                "*.google.com.ag".into(),
                "*.google.al".into(),
                "*.google.am".into(),
                "*.google.co.ao".into(),
                "*.google.com.ar".into(),
                "*.google.as".into(),
                "*.google.at".into(),
                "*.google.com.au".into(),
                "*.google.az".into(),
                "*.google.ba".into(),
                "*.google.com.bd".into(),
                "*.google.be".into(),
                "*.google.bf".into(),
                "*.google.bg".into(),
                "*.google.com.bh".into(),
                "*.google.bi".into(),
                "*.google.bj".into(),
                "*.google.com.bn".into(),
                "*.google.com.bo".into(),
                "*.google.com.br".into(),
                "*.google.bs".into(),
                "*.google.bt".into(),
                "*.google.co.bw".into(),
                "*.google.by".into(),
                "*.google.com.bz".into(),
                "*.google.ca".into(),
                "*.google.cd".into(),
                "*.google.cf".into(),
                "*.google.cg".into(),
                "*.google.ch".into(),
                "*.google.ci".into(),
                "*.google.co.ck".into(),
                "*.google.cl".into(),
                "*.google.cm".into(),
                "*.google.cn".into(),
                "*.google.com.co".into(),
                "*.google.co.cr".into(),
                "*.google.com.cu".into(),
                "*.google.cv".into(),
                "*.google.com.cy".into(),
                "*.google.cz".into(),
                "*.google.de".into(),
                "*.google.dj".into(),
                "*.google.dk".into(),
                "*.google.dm".into(),
                "*.google.com.do".into(),
                "*.google.dz".into(),
                "*.google.com.ec".into(),
                "*.google.ee".into(),
                "*.google.com.eg".into(),
                "*.google.es".into(),
                "*.google.com.et".into(),
                "*.google.fi".into(),
                "*.google.com.fj".into(),
                "*.google.fm".into(),
                "*.google.fr".into(),
                "*.google.ga".into(),
                "*.google.ge".into(),
                "*.google.gg".into(),
                "*.google.com.gh".into(),
                "*.google.com.gi".into(),
                "*.google.gl".into(),
                "*.google.gm".into(),
                "*.google.gr".into(),
                "*.google.com.gt".into(),
                "*.google.gy".into(),
                "*.google.com.hk".into(),
                "*.google.hn".into(),
                "*.google.hr".into(),
                "*.google.ht".into(),
                "*.google.hu".into(),
                "*.google.co.id".into(),
                "*.google.ie".into(),
                "*.google.co.il".into(),
                "*.google.im".into(),
                "*.google.co.in".into(),
                "*.google.iq".into(),
                "*.google.is".into(),
                "*.google.it".into(),
                "*.google.je".into(),
                "*.google.com.jm".into(),
                "*.google.jo".into(),
                "*.google.co.jp".into(),
                "*.google.co.ke".into(),
                "*.google.com.kh".into(),
                "*.google.ki".into(),
                "*.google.kg".into(),
                "*.google.co.kr".into(),
                "*.google.com.kw".into(),
                "*.google.kz".into(),
                "*.google.la".into(),
                "*.google.com.lb".into(),
                "*.google.li".into(),
                "*.google.lk".into(),
                "*.google.co.ls".into(),
                "*.google.lt".into(),
                "*.google.lu".into(),
                "*.google.lv".into(),
                "*.google.com.ly".into(),
                "*.google.co.ma".into(),
                "*.google.md".into(),
                "*.google.me".into(),
                "*.google.mg".into(),
                "*.google.mk".into(),
                "*.google.ml".into(),
                "*.google.com.mm".into(),
                "*.google.mn".into(),
                "*.google.com.mt".into(),
                "*.google.mu".into(),
                "*.google.mv".into(),
                "*.google.mw".into(),
                "*.google.com.mx".into(),
                "*.google.com.my".into(),
                "*.google.co.mz".into(),
                "*.google.com.na".into(),
                "*.google.com.ng".into(),
                "*.google.com.ni".into(),
                "*.google.ne".into(),
                "*.google.nl".into(),
                "*.google.no".into(),
                "*.google.com.np".into(),
                "*.google.nr".into(),
                "*.google.nu".into(),
                "*.google.co.nz".into(),
                "*.google.com.om".into(),
                "*.google.com.pa".into(),
                "*.google.com.pe".into(),
                "*.google.com.pg".into(),
                "*.google.com.ph".into(),
                "*.google.com.pk".into(),
                "*.google.pl".into(),
                "*.google.pn".into(),
                "*.google.com.pr".into(),
                "*.google.ps".into(),
                "*.google.pt".into(),
                "*.google.com.py".into(),
                "*.google.com.qa".into(),
                "*.google.ro".into(),
                "*.google.ru".into(),
                "*.google.rw".into(),
                "*.google.com.sa".into(),
                "*.google.com.sb".into(),
                "*.google.sc".into(),
                "*.google.se".into(),
                "*.google.com.sg".into(),
                "*.google.sh".into(),
                "*.google.si".into(),
                "*.google.sk".into(),
                "*.google.com.sl".into(),
                "*.google.sn".into(),
                "*.google.so".into(),
                "*.google.sm".into(),
                "*.google.sr".into(),
                "*.google.st".into(),
                "*.google.com.sv".into(),
                "*.google.td".into(),
                "*.google.tg".into(),
                "*.google.co.th".into(),
                "*.google.com.tj".into(),
                "*.google.tl".into(),
                "*.google.tm".into(),
                "*.google.tn".into(),
                "*.google.to".into(),
                "*.google.com.tr".into(),
                "*.google.tt".into(),
                "*.google.com.tw".into(),
                "*.google.co.tz".into(),
                "*.google.com.ua".into(),
                "*.google.co.ug".into(),
                "*.google.co.uk".into(),
                "*.google.com.uy".into(),
                "*.google.co.uz".into(),
                "*.google.com.vc".into(),
                "*.google.co.ve".into(),
                "*.google.co.vi".into(),
                "*.google.com.vn".into(),
                "*.google.vu".into(),
                "*.google.ws".into(),
                "*.google.rs".into(),
                "*.google.co.za".into(),
                "*.google.co.zm".into(),
                "*.google.co.zw".into(),
                "*.google.cat".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "google.com".into(),
                "*.google.com".into(),
                "*.google.ad".into(),
                "*.google.ae".into(),
                "*.google.com.af".into(),
                "*.google.com.ag".into(),
                "*.google.al".into(),
                "*.google.am".into(),
                "*.google.co.ao".into(),
                "*.google.com.ar".into(),
                "*.google.as".into(),
                "*.google.at".into(),
                "*.google.com.au".into(),
                "*.google.az".into(),
                "*.google.ba".into(),
                "*.google.com.bd".into(),
                "*.google.be".into(),
                "*.google.bf".into(),
                "*.google.bg".into(),
                "*.google.com.bh".into(),
                "*.google.bi".into(),
                "*.google.bj".into(),
                "*.google.com.bn".into(),
                "*.google.com.bo".into(),
                "*.google.com.br".into(),
                "*.google.bs".into(),
                "*.google.bt".into(),
                "*.google.co.bw".into(),
                "*.google.by".into(),
                "*.google.com.bz".into(),
                "*.google.ca".into(),
                "*.google.cd".into(),
                "*.google.cf".into(),
                "*.google.cg".into(),
                "*.google.ch".into(),
                "*.google.ci".into(),
                "*.google.co.ck".into(),
                "*.google.cl".into(),
                "*.google.cm".into(),
                "*.google.cn".into(),
                "*.google.com.co".into(),
                "*.google.co.cr".into(),
                "*.google.com.cu".into(),
                "*.google.cv".into(),
                "*.google.com.cy".into(),
                "*.google.cz".into(),
                "*.google.de".into(),
                "*.google.dj".into(),
                "*.google.dk".into(),
                "*.google.dm".into(),
                "*.google.com.do".into(),
                "*.google.dz".into(),
                "*.google.com.ec".into(),
                "*.google.ee".into(),
                "*.google.com.eg".into(),
                "*.google.es".into(),
                "*.google.com.et".into(),
                "*.google.fi".into(),
                "*.google.com.fj".into(),
                "*.google.fm".into(),
                "*.google.fr".into(),
                "*.google.ga".into(),
                "*.google.ge".into(),
                "*.google.gg".into(),
                "*.google.com.gh".into(),
                "*.google.com.gi".into(),
                "*.google.gl".into(),
                "*.google.gm".into(),
                "*.google.gr".into(),
                "*.google.com.gt".into(),
                "*.google.gy".into(),
                "*.google.com.hk".into(),
                "*.google.hn".into(),
                "*.google.hr".into(),
                "*.google.ht".into(),
                "*.google.hu".into(),
                "*.google.co.id".into(),
                "*.google.ie".into(),
                "*.google.co.il".into(),
                "*.google.im".into(),
                "*.google.co.in".into(),
                "*.google.iq".into(),
                "*.google.is".into(),
                "*.google.it".into(),
                "*.google.je".into(),
                "*.google.com.jm".into(),
                "*.google.jo".into(),
                "*.google.co.jp".into(),
                "*.google.co.ke".into(),
                "*.google.com.kh".into(),
                "*.google.ki".into(),
                "*.google.kg".into(),
                "*.google.co.kr".into(),
                "*.google.com.kw".into(),
                "*.google.kz".into(),
                "*.google.la".into(),
                "*.google.com.lb".into(),
                "*.google.li".into(),
                "*.google.lk".into(),
                "*.google.co.ls".into(),
                "*.google.lt".into(),
                "*.google.lu".into(),
                "*.google.lv".into(),
                "*.google.com.ly".into(),
                "*.google.co.ma".into(),
                "*.google.md".into(),
                "*.google.me".into(),
                "*.google.mg".into(),
                "*.google.mk".into(),
                "*.google.ml".into(),
                "*.google.com.mm".into(),
                "*.google.mn".into(),
                "*.google.com.mt".into(),
                "*.google.mu".into(),
                "*.google.mv".into(),
                "*.google.mw".into(),
                "*.google.com.mx".into(),
                "*.google.com.my".into(),
                "*.google.co.mz".into(),
                "*.google.com.na".into(),
                "*.google.com.ng".into(),
                "*.google.com.ni".into(),
                "*.google.ne".into(),
                "*.google.nl".into(),
                "*.google.no".into(),
                "*.google.com.np".into(),
                "*.google.nr".into(),
                "*.google.nu".into(),
                "*.google.co.nz".into(),
                "*.google.com.om".into(),
                "*.google.com.pa".into(),
                "*.google.com.pe".into(),
                "*.google.com.pg".into(),
                "*.google.com.ph".into(),
                "*.google.com.pk".into(),
                "*.google.pl".into(),
                "*.google.pn".into(),
                "*.google.com.pr".into(),
                "*.google.ps".into(),
                "*.google.pt".into(),
                "*.google.com.py".into(),
                "*.google.com.qa".into(),
                "*.google.ro".into(),
                "*.google.ru".into(),
                "*.google.rw".into(),
                "*.google.com.sa".into(),
                "*.google.com.sb".into(),
                "*.google.sc".into(),
                "*.google.se".into(),
                "*.google.com.sg".into(),
                "*.google.sh".into(),
                "*.google.si".into(),
                "*.google.sk".into(),
                "*.google.com.sl".into(),
                "*.google.sn".into(),
                "*.google.so".into(),
                "*.google.sm".into(),
                "*.google.sr".into(),
                "*.google.st".into(),
                "*.google.com.sv".into(),
                "*.google.td".into(),
                "*.google.tg".into(),
                "*.google.co.th".into(),
                "*.google.com.tj".into(),
                "*.google.tl".into(),
                "*.google.tm".into(),
                "*.google.tn".into(),
                "*.google.to".into(),
                "*.google.com.tr".into(),
                "*.google.tt".into(),
                "*.google.com.tw".into(),
                "*.google.co.tz".into(),
                "*.google.com.ua".into(),
                "*.google.co.ug".into(),
                "*.google.co.uk".into(),
                "*.google.com.uy".into(),
                "*.google.co.uz".into(),
                "*.google.com.vc".into(),
                "*.google.co.ve".into(),
                "*.google.co.vi".into(),
                "*.google.com.vn".into(),
                "*.google.vu".into(),
                "*.google.ws".into(),
                "*.google.rs".into(),
                "*.google.co.za".into(),
                "*.google.co.zm".into(),
                "*.google.co.zw".into(),
                "*.google.cat".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by Hcaptcha.
#[derive(Debug, Clone, Copy, Default)]
pub struct Hcaptcha;
impl Preset for Hcaptcha {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            ["hcaptcha.com".into(), "*.hcaptcha.com".into()],
        )?;
        policy.add_many(
            Directive::Frame,
            ["hcaptcha.com".into(), "*.hcaptcha.com".into()],
        )?;
        policy.add_many(
            Directive::Style,
            ["hcaptcha.com".into(), "*.hcaptcha.com".into()],
        )?;
        policy.add_many(
            Directive::Connect,
            ["hcaptcha.com".into(), "*.hcaptcha.com".into()],
        )?;
        Ok(())
    }
}

/// Sources needed by HeapAnalytics.
#[derive(Debug, Clone, Copy, Default)]
pub struct HeapAnalytics;
impl Preset for HeapAnalytics {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["https://cdn.heapanalytics.com".into()])?;
        policy.add_many(Directive::Img, ["https://heapanalytics.com".into()])?;
        policy.add_many(Directive::Connect, ["https://heapanalytics.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Hireroad.
#[derive(Debug, Clone, Copy, Default)]
pub struct Hireroad;
impl Preset for Hireroad {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["*.hireroad.com".into()])?;
        policy.add_many(Directive::Font, ["*.hireroad.com".into()])?;
        policy.add_many(Directive::Style, ["*.hireroad.com".into()])?;
        policy.add_many(Directive::Script, ["*.vacancy-filler.co.uk".into()])?;
        policy.add_many(Directive::Font, ["*.vacancy-filler.co.uk".into()])?;
        policy.add_many(Directive::Style, ["*.vacancy-filler.co.uk".into()])?;
        policy.add_many(Directive::Font, ["data:".into()])?;
        Ok(())
    }
}

/// Sources needed by HotJar.
#[derive(Debug, Clone, Copy, Default)]
pub struct HotJar;
impl Preset for HotJar {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Frame, ["*.hotjar.com".into()])?;
        policy.add_many(Directive::Script, ["*.hotjar.com".into()])?;
        policy.add_many(Directive::Font, ["*.hotjar.com".into()])?;
        policy.add_many(Directive::Style, ["*.hotjar.com".into()])?;
        policy.add_many(Directive::Img, ["*.hotjar.com".into()])?;
        policy.add_many(Directive::Script, ["https://*.hotjar.io".into()])?;
        policy.add_many(Directive::Img, ["https://*.hotjar.io".into()])?;
        policy.add_many(
            Directive::Connect,
            [
                "https://*.hotjar.com".into(),
                "https://*.hotjar.io".into(),
                "wss://*.hotjar.com".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by HubSpot.
#[derive(Debug, Clone, Copy, Default)]
pub struct HubSpot;
impl Preset for HubSpot {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["*.hsadspixel.net".into()])?;
        policy.add_many(Directive::Script, ["*.hs-analytics.net".into()])?;
        policy.add_many(Directive::Connect, ["*.hubapi.com".into()])?;
        policy.add_many(
            Directive::Script,
            ["js.hscta.net".into(), "js-eu1.hscta.net".into()],
        )?;
        policy.add_many(
            Directive::Img,
            ["js.hscta.net".into(), "js-eu1.hscta.net".into()],
        )?;
        policy.add_many(
            Directive::Connect,
            ["js.hscta.net".into(), "js-eu1.hscta.net".into()],
        )?;
        policy.add_many(Directive::Img, ["no-cache.hubspot.com".into()])?;
        policy.add_many(Directive::Script, ["*.hubspot.com".into()])?;
        policy.add_many(Directive::Img, ["*.hubspot.com".into()])?;
        policy.add_many(Directive::Connect, ["*.hubspot.com".into()])?;
        policy.add_many(Directive::Frame, ["*.hubspot.com".into()])?;
        policy.add_many(
            Directive::Frame,
            ["*.hs-sites.com".into(), "*.hs-sites-eu1.com".into()],
        )?;
        policy.add_many(Directive::Script, ["static.hsappstatic.net".into()])?;
        policy.add_many(Directive::Script, ["*.usemessages.com".into()])?;
        policy.add_many(Directive::Script, ["*.hs-banner.com".into()])?;
        policy.add_many(Directive::Connect, ["*.hs-banner.com".into()])?;
        policy.add_many(
            Directive::Script,
            [
                "*.hubspotusercontent00.net".into(),
                "*.hubspotusercontent10.net".into(),
                "*.hubspotusercontent20.net".into(),
                "*.hubspotusercontent30.net".into(),
                "*.hubspotusercontent40.net".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "*.hubspotusercontent00.net".into(),
                "*.hubspotusercontent10.net".into(),
                "*.hubspotusercontent20.net".into(),
                "*.hubspotusercontent30.net".into(),
                "*.hubspotusercontent40.net".into(),
            ],
        )?;
        policy.add_many(
            Directive::Style,
            [
                "*.hubspotusercontent00.net".into(),
                "*.hubspotusercontent10.net".into(),
                "*.hubspotusercontent20.net".into(),
                "*.hubspotusercontent30.net".into(),
                "*.hubspotusercontent40.net".into(),
            ],
        )?;
        policy.add_many(Directive::Script, ["*.hubspot.net".into()])?;
        policy.add_many(Directive::Img, ["*.hubspot.net".into()])?;
        policy.add_many(Directive::Frame, ["*.hubspot.net".into()])?;
        policy.add_many(
            Directive::Frame,
            [
                "play.hubspotvideo.com".into(),
                "play-eu1.hubspotvideo.com".into(),
            ],
        )?;
        policy.add_many(Directive::Img, ["cdn2.hubspot.net".into()])?;
        policy.add_many(Directive::Style, ["cdn2.hubspot.net".into()])?;
        policy.add_many(Directive::Script, ["*.hscollectedforms.net".into()])?;
        policy.add_many(Directive::Connect, ["*.hscollectedforms.net".into()])?;
        policy.add_many(Directive::Script, ["*.hsleadflows.net".into()])?;
        policy.add_many(Directive::Script, ["*.hsforms.net".into()])?;
        policy.add_many(Directive::Img, ["*.hsforms.net".into()])?;
        policy.add_many(Directive::Frame, ["*.hsforms.net".into()])?;
        policy.add_many(Directive::Script, ["*.hsforms.com".into()])?;
        policy.add_many(Directive::Img, ["*.hsforms.com".into()])?;
        policy.add_many(Directive::Frame, ["*.hsforms.com".into()])?;
        policy.add_many(Directive::Connect, ["*.hsforms.com".into()])?;
        policy.add_many(Directive::Child, ["*.hsforms.com".into()])?;
        policy.add_many(Directive::Script, ["*.hs-scripts.com".into()])?;
        policy.add_many(Directive::Script, ["*.hubspotfeedback.com".into()])?;
        policy.add_many(Directive::Script, ["feedback.hubapi.com".into()])?;
        policy.add_many(Directive::Script, ["feedback-eu1.hubapi.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Intercom.
#[derive(Debug, Clone, Copy, Default)]
pub struct Intercom;
impl Preset for Intercom {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            [
                "https://app.intercom.io".into(),
                "https://widget.intercom.io".into(),
                "https://js.intercomcdn.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Connect,
            [
                "https://via.intercom.io".into(),
                "https://api.intercom.io".into(),
                "https://api.au.intercom.io".into(),
                "https://api.eu.intercom.io".into(),
                "https://api-iam.intercom.io".into(),
                "https://api-iam.eu.intercom.io".into(),
                "https://api-iam.au.intercom.io".into(),
                "https://api-ping.intercom.io".into(),
                "https://nexus-websocket-a.intercom.io".into(),
                "wss://nexus-websocket-a.intercom.io".into(),
                "https://nexus-websocket-b.intercom.io".into(),
                "wss://nexus-websocket-b.intercom.io".into(),
                "https://nexus-europe-websocket.intercom.io".into(),
                "wss://nexus-europe-websocket.intercom.io".into(),
                "https://nexus-australia-websocket.intercom.io".into(),
                "wss://nexus-australia-websocket.intercom.io".into(),
                "https://uploads.intercomcdn.com".into(),
                "https://uploads.intercomcdn.eu".into(),
                "https://uploads.au.intercomcdn.com".into(),
                "https://uploads.eu.intercomcdn.com".into(),
                "https://uploads.intercomusercontent.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Frame,
            [
                "https://intercom-sheets.com".into(),
                "https://www.intercom-reporting.com".into(),
                "https://www.youtube.com".into(),
                "https://player.vimeo.com".into(),
                "https://fast.wistia.net".into(),
            ],
        )?;
        policy.add_many(
            Directive::Font,
            [
                "https://js.intercomcdn.com".into(),
                "https://fonts.intercomcdn.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::FormAction,
            [
                "https://intercom.help".into(),
                "https://api-iam.intercom.io".into(),
                "https://api-iam.eu.intercom.io".into(),
                "https://api-iam.au.intercom.io".into(),
            ],
        )?;
        policy.add_many(
            Directive::Media,
            [
                "https://js.intercomcdn.com".into(),
                "https://downloads.intercomcdn.com".into(),
                "https://downloads.intercomcdn.eu".into(),
                "https://downloads.au.intercomcdn.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "https://js.intercomcdn.com".into(),
                "https://static.intercomassets.com".into(),
                "https://downloads.intercomcdn.com".into(),
                "https://downloads.intercomcdn.eu".into(),
                "https://downloads.au.intercomcdn.com".into(),
                "https://uploads.intercomusercontent.com".into(),
                "https://gifs.intercomcdn.com".into(),
                "https://video-messages.intercomcdn.com".into(),
                "https://messenger-apps.intercom.io".into(),
                "https://messenger-apps.eu.intercom.io".into(),
                "https://messenger-apps.au.intercom.io".into(),
                "https://*.intercom-attachments-1.com".into(),
                "https://*.intercom-attachments.eu".into(),
                "https://*.au.intercom-attachments.com".into(),
                "https://*.intercom-attachments-2.com".into(),
                "https://*.intercom-attachments-3.com".into(),
                "https://*.intercom-attachments-4.com".into(),
                "https://*.intercom-attachments-5.com".into(),
                "https://*.intercom-attachments-6.com".into(),
                "https://*.intercom-attachments-7.com".into(),
                "https://*.intercom-attachments-8.com".into(),
                "https://*.intercom-attachments-9.com".into(),
                "https://static.intercomassets.eu".into(),
                "https://static.au.intercomassets.com".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by JQuery.
#[derive(Debug, Clone, Copy, Default)]
pub struct JQuery;
impl Preset for JQuery {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["https://code.jquery.com".into()])?;
        Ok(())
    }
}

/// Sources needed by JsDelivr.
#[derive(Debug, Clone, Copy, Default)]
pub struct JsDelivr;
impl Preset for JsDelivr {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["cdn.jsdelivr.net".into()])?;
        policy.add_many(Directive::Style, ["cdn.jsdelivr.net".into()])?;
        policy.add_many(Directive::Font, ["cdn.jsdelivr.net".into()])?;
        policy.add_many(Directive::Connect, ["cdn.jsdelivr.net".into()])?;
        Ok(())
    }
}

/// Sources needed by LaravelPulse.
#[derive(Debug, Clone, Copy, Default)]
pub struct LaravelPulse;
impl Preset for LaravelPulse {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Base, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Connect, [Keyword::Self_.into()])?;
        policy.add_many(Directive::Default, [Keyword::None.into()])?;
        policy.add_many(
            Directive::Font,
            ["https://fonts.bunny.net/figtree/files/".into()],
        )?;
        policy.add_many(Directive::FormAction, [Keyword::None.into()])?;
        policy.add_many(Directive::FrameAncestors, [Keyword::None.into()])?;
        policy.add_many(
            Directive::Img,
            [
                Scheme::DATA.into(),
                "https://gravatar.com/avatar".into(),
                "https://gravatar.com/avatar/".into(),
                "https://unavatar.io/".into(),
            ],
        )?;
        policy.add_many(
            Directive::Style,
            [
                Keyword::UnsafeInline.into(),
                "https://fonts.bunny.net/css".into(),
            ],
        )?;
        policy.add_many(
            Directive::Script,
            [Keyword::UnsafeInline.into(), Keyword::UnsafeEval.into()],
        )?;
        Ok(())
    }
}

/// Sources needed by Maze.
#[derive(Debug, Clone, Copy, Default)]
pub struct Maze;
impl Preset for Maze {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["https://snippet.maze.co".into()])?;
        policy.add_many(
            Directive::Connect,
            [
                "https://api.maze.co".into(),
                "https://prompts.maze.co".into(),
            ],
        )?;
        policy.add_many(Directive::Frame, ["https://t.maze.co".into()])?;
        Ok(())
    }
}

/// Sources needed by MetaPixel.
#[derive(Debug, Clone, Copy, Default)]
pub struct MetaPixel;
impl Preset for MetaPixel {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["connect.facebook.net".into()])?;
        policy.add_many(Directive::Frame, ["www.facebook.com".into()])?;
        policy.add_many(Directive::FormAction, ["www.facebook.com".into()])?;
        policy.add_many(Directive::Img, ["www.facebook.com".into()])?;
        policy.add_many(Directive::Connect, ["www.facebook.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Plain.
#[derive(Debug, Clone, Copy, Default)]
pub struct Plain;
impl Preset for Plain {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["https://chat.cdn-plain.com".into()])?;
        policy.add_many(Directive::Connect, ["https://chat.uk.plain.com".into(), "https://prod-uk-services-attachm-attachmentsuploadbucket2-1l2e4906o2asm.s3.eu-west-2.amazonaws.com".into()])?;
        policy.add_many(Directive::Style, ["https://fonts.googleapis.com".into()])?;
        policy.add_many(Directive::Img, ["https://prod-uk-services-workspac-workspacefilespublicbuck-vs4gjqpqjkh6.s3.amazonaws.com".into(), "https://prod-uk-services-attachm-attachmentsbucket28b3ccf-uwfssb4vt2us.s3.eu-west-2.amazonaws.com".into(), "https://i0.wp.com".into()])?;
        Ok(())
    }
}

/// Sources needed by PlausibleAnalytics.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlausibleAnalytics;
impl Preset for PlausibleAnalytics {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["plausible.io".into()])?;
        policy.add_many(Directive::Connect, ["plausible.io".into()])?;
        Ok(())
    }
}

/// Sources needed by Posthog.
#[derive(Debug, Clone, Copy, Default)]
pub struct Posthog;
impl Preset for Posthog {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["*.posthog.com".into()])?;
        policy.add_many(
            Directive::Script,
            [
                "eu-assets.i.posthog.com".into(),
                "us-assets.i.posthog.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::ScriptElem,
            [
                "eu-assets.i.posthog.com".into(),
                "us-assets.i.posthog.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Connect,
            ["eu.i.posthog.com".into(), "us.i.posthog.com".into()],
        )?;
        Ok(())
    }
}

/// Sources needed by Rollbar.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rollbar;
impl Preset for Rollbar {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Connect, ["https://api.rollbar.com".into()])?;
        policy.add_many(Directive::Script, ["https://cdn.rollbar.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Sentry.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sentry;
impl Preset for Sentry {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Connect,
            [
                "https://*.ingest.de.sentry.io".into(),
                "https://*.ingest.us.sentry.io".into(),
            ],
        )?;
        policy.add_many(
            Directive::Worker,
            [Keyword::Self_.into(), Scheme::BLOB.into()],
        )?;
        policy.add_many(
            Directive::Child,
            [Keyword::Self_.into(), Scheme::BLOB.into()],
        )?;
        Ok(())
    }
}

/// Sources needed by Stripe.
#[derive(Debug, Clone, Copy, Default)]
pub struct Stripe;
impl Preset for Stripe {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Frame, ["https://connect-js.stripe.com".into()])?;
        policy.add_many(Directive::Script, ["https://connect-js.stripe.com".into()])?;
        policy.add_many(Directive::Frame, ["https://js.stripe.com".into()])?;
        policy.add_many(Directive::Script, ["https://js.stripe.com".into()])?;
        policy.add_many(Directive::Img, ["data:".into()])?;
        policy.add_many(Directive::Img, ["https://*.stripe.com".into()])?;
        Ok(())
    }
}

/// Sources needed by SurveyMonkey.
#[derive(Debug, Clone, Copy, Default)]
pub struct SurveyMonkey;
impl Preset for SurveyMonkey {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Frame, ["https://www.surveymonkey.com".into()])?;
        Ok(())
    }
}

/// Sources needed by ThereThere.
#[derive(Debug, Clone, Copy, Default)]
pub struct ThereThere;
impl Preset for ThereThere {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["https://files.there-there.app".into()])?;
        policy.add_many(Directive::Frame, ["https://there-there.app".into()])?;
        policy.add_many(
            Directive::Connect,
            [
                "https://there-there.app".into(),
                "wss://there-there.app".into(),
            ],
        )?;
        policy.add_many(Directive::Style, [Keyword::UnsafeInline.into()])?;
        Ok(())
    }
}

/// Sources needed by TicketTailor.
#[derive(Debug, Clone, Copy, Default)]
pub struct TicketTailor;
impl Preset for TicketTailor {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Frame, ["https://www.tickettailor.com".into()])?;
        policy.add_many(Directive::Script, ["https://www.tickettailor.com".into()])?;
        policy.add_many(Directive::Frame, ["https://cdn.tickettailor.com".into()])?;
        policy.add_many(Directive::Script, ["https://cdn.tickettailor.com".into()])?;
        policy.add_many(Directive::Font, ["https://cdn.tickettailor.com".into()])?;
        policy.add_many(Directive::Img, ["https://cdn.tickettailor.com".into()])?;
        policy.add_many(Directive::Connect, ["https://cdn.tickettailor.com".into()])?;
        policy.add_many(Directive::Object, ["https://cdn.tickettailor.com".into()])?;
        policy.add_many(Directive::Style, ["https://cdn.tickettailor.com".into()])?;
        Ok(())
    }
}

/// Sources needed by Tolt.
#[derive(Debug, Clone, Copy, Default)]
pub struct Tolt;
impl Preset for Tolt {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["cdn.tolt.io".into()])?;
        Ok(())
    }
}

/// Sources needed by TrackJs.
#[derive(Debug, Clone, Copy, Default)]
pub struct TrackJs;
impl Preset for TrackJs {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Connect, ["capture.trackjs.com".into()])?;
        policy.add_many(Directive::Img, ["usage.trackjs.com".into()])?;
        policy.add_many(Directive::Script, ["cdn.trackjs.com".into()])?;
        policy.add_many(
            Directive::ScriptElem,
            [
                "cdn.trackjs.com".into(),
                "js.trackjs.com".into(),
                "cdn.trackjs.com".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by Vimeo.
#[derive(Debug, Clone, Copy, Default)]
pub struct Vimeo;
impl Preset for Vimeo {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["player.vimeo.com".into()])?;
        policy.add_many(Directive::Frame, ["player.vimeo.com".into()])?;
        policy.add_many(Directive::Connect, ["vimeo.com".into()])?;
        policy.add_many(Directive::Img, ["*.vimeocdn.com".into()])?;
        Ok(())
    }
}

/// Sources needed by VisualWebsiteOptimizer.
#[derive(Debug, Clone, Copy, Default)]
pub struct VisualWebsiteOptimizer;
impl Preset for VisualWebsiteOptimizer {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(
            Directive::Script,
            [
                "blob:".into(),
                "https://dev.visualwebsiteoptimizer.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Img,
            [
                "blob:".into(),
                "https://dev.visualwebsiteoptimizer.com".into(),
            ],
        )?;
        policy.add_many(
            Directive::Connect,
            [
                "blob:".into(),
                "https://dev.visualwebsiteoptimizer.com".into(),
            ],
        )?;
        Ok(())
    }
}

/// Sources needed by Whereby.
#[derive(Debug, Clone, Copy, Default)]
pub struct Whereby;
impl Preset for Whereby {
    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {
        let _ = nonce;
        policy.add_many(Directive::Script, ["https://*.whereby.com".into()])?;
        policy.add_many(Directive::Frame, ["https://*.whereby.com".into()])?;
        Ok(())
    }
}
