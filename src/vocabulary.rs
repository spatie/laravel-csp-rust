//! CSP directives, keywords and schemes.

/// A Content Security Policy directive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Directive {
    /// `base-uri`.
    Base,
    /// `block-all-mixed-content`.
    BlockAllMixedContent,
    /// `child-src`.
    Child,
    /// `connect-src`.
    Connect,
    /// `default-src`.
    Default,
    /// `font-src`.
    Font,
    /// `form-action`.
    FormAction,
    /// `frame-src`.
    Frame,
    /// `frame-ancestors`.
    FrameAncestors,
    /// `img-src`.
    Img,
    /// `manifest-src`.
    Manifest,
    /// `media-src`.
    Media,
    /// `object-src`.
    Object,
    /// `plugin-types`.
    Plugin,
    /// `prefetch-src`.
    Prefetch,
    /// `report-uri`.
    Report,
    /// `report-to`.
    ReportTo,
    /// `require-trusted-types-for`.
    RequireTrustedTypesFor,
    /// `sandbox`.
    Sandbox,
    /// `script-src`.
    Script,
    /// `script-src-attr`.
    ScriptAttr,
    /// `script-src-elem`.
    ScriptElem,
    /// `style-src`.
    Style,
    /// `style-src-attr`.
    StyleAttr,
    /// `style-src-elem`.
    StyleElem,
    /// `trusted-types`.
    TrustedTypes,
    /// `upgrade-insecure-requests`.
    UpgradeInsecureRequests,
    /// `webrtc-src`.
    WebRtc,
    /// `worker-src`.
    Worker,
}
impl Directive {
    /// The CSP wire representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Base => "base-uri",
            Self::BlockAllMixedContent => "block-all-mixed-content",
            Self::Child => "child-src",
            Self::Connect => "connect-src",
            Self::Default => "default-src",
            Self::Font => "font-src",
            Self::FormAction => "form-action",
            Self::Frame => "frame-src",
            Self::FrameAncestors => "frame-ancestors",
            Self::Img => "img-src",
            Self::Manifest => "manifest-src",
            Self::Media => "media-src",
            Self::Object => "object-src",
            Self::Plugin => "plugin-types",
            Self::Prefetch => "prefetch-src",
            Self::Report => "report-uri",
            Self::ReportTo => "report-to",
            Self::RequireTrustedTypesFor => "require-trusted-types-for",
            Self::Sandbox => "sandbox",
            Self::Script => "script-src",
            Self::ScriptAttr => "script-src-attr",
            Self::ScriptElem => "script-src-elem",
            Self::Style => "style-src",
            Self::StyleAttr => "style-src-attr",
            Self::StyleElem => "style-src-elem",
            Self::TrustedTypes => "trusted-types",
            Self::UpgradeInsecureRequests => "upgrade-insecure-requests",
            Self::WebRtc => "webrtc-src",
            Self::Worker => "worker-src",
        }
    }
}
/// A Content Security Policy keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Keyword {
    /// `allow-duplicates`.
    AllowDuplicates,
    /// `none`.
    None,
    /// `report-sample`.
    ReportSample,
    /// `script`.
    Script,
    /// `self`.
    Self_,
    /// `strict-dynamic`.
    StrictDynamic,
    /// `unsafe-eval`.
    UnsafeEval,
    /// `unsafe-hashes`.
    UnsafeHashes,
    /// `unsafe-inline`.
    UnsafeInline,
    /// `wasm-unsafe-eval`.
    UnsafeWebAssemblyExecution,
}
impl Keyword {
    /// The CSP wire representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AllowDuplicates => "allow-duplicates",
            Self::None => "none",
            Self::ReportSample => "report-sample",
            Self::Script => "script",
            Self::Self_ => "self",
            Self::StrictDynamic => "strict-dynamic",
            Self::UnsafeEval => "unsafe-eval",
            Self::UnsafeHashes => "unsafe-hashes",
            Self::UnsafeInline => "unsafe-inline",
            Self::UnsafeWebAssemblyExecution => "wasm-unsafe-eval",
        }
    }
}
/// Source expression schemes.
#[derive(Debug)]
pub struct Scheme;
impl Scheme {
    /// `blob:`.
    pub const BLOB: &'static str = "blob:";
    /// `data:`.
    pub const DATA: &'static str = "data:";
    /// `http:`.
    pub const HTTP: &'static str = "http:";
    /// `https:`.
    pub const HTTPS: &'static str = "https:";
    /// `ws:`.
    pub const WS: &'static str = "ws:";
    /// `wss:`.
    pub const WSS: &'static str = "wss:";
}
