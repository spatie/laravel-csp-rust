#!/usr/bin/env python3
"""Generate CSP vocabulary, presets and snapshot tests from a pinned PHP checkout.

Usage: python3 scripts/port-presets.py /path/to/spatie/laravel-csp
Then run cargo fmt. No community-port code is used.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

REVISION = "b878b5f33160822a39129022f28e274d1d3f0808"
upstream = Path(sys.argv[1])
root = Path(__file__).resolve().parent.parent
assert subprocess.check_output(["git", "-C", str(upstream), "rev-parse", "HEAD"], text=True).strip() == REVISION

def variant(name):
    return "Self_" if name == "SELF" else "".join(part.title() for part in name.split("_"))

vocabulary = "//! CSP directives, keywords and schemes.\n\n"
for name in ["Directive", "Keyword"]:
    pairs = re.findall(r"case (\w+) = '([^']+)';", (upstream / f"src/{name}.php").read_text())
    vocabulary += f"/// A Content Security Policy {name.lower()}.\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\npub enum {name} {{\n"
    for key, value in pairs:
        vocabulary += f"    /// `{value}`.\n    {variant(key)},\n"
    vocabulary += f"}}\nimpl {name} {{\n    /// The CSP wire representation.\n    pub const fn as_str(self) -> &'static str {{ match self {{\n"
    for key, value in pairs:
        vocabulary += f"        Self::{variant(key)} => {json.dumps(value)},\n"
    vocabulary += "    } }\n}\n"
vocabulary += "/// Source expression schemes.\n#[derive(Debug)]\npub struct Scheme;\nimpl Scheme {\n"
for key, value in re.findall(r"const (\w+) = '([^']+)';", (upstream / "src/Scheme.php").read_text()):
    vocabulary += f"    /// `{value}`.\n    pub const {key}: &'static str = {json.dumps(value)};\n"
vocabulary += "}\n"
(root / "src/vocabulary.rs").write_text(vocabulary)

output = f"//! Service presets ported from spatie/laravel-csp at `{REVISION}`.\n\nuse crate::{{Directive, Keyword, Scheme, Policy, Preset, Error}};\n\n"
tests = "//! PHP preset snapshots exercised through the public Rust API.\nuse spatie_csp::{Policy, presets::*};\n"
fixtures = root / "tests/fixtures/presets"
fixtures.mkdir(parents=True, exist_ok=True)
for path in sorted((upstream / "src/Presets").glob("*.php")):
    name = path.stem
    source = re.sub(r"\s+//[^\n]*", "", path.read_text())
    output += f"/// Sources needed by {name}.\n#[derive(Debug, Clone, Copy, Default)]\npub struct {name};\nimpl Preset for {name} {{\n    fn configure(&self, policy: &mut Policy, nonce: Option<&str>) -> Result<(), Error> {{\n"
    calls = re.findall(r"->(addNonce|add)\((.*?)\)(?=\s*(?:->|;))", source, re.S)
    assert calls, name
    uses_nonce = any(method == "addNonce" for method, _ in calls)
    if not uses_nonce:
        output += "        let _ = nonce;\n"
    for method, args in calls:
        if method == "addNonce":
            directive = re.search(r"Directive::(\w+)", args)[1]
            output += f"        policy.add_nonce(Directive::{variant(directive)}, nonce)?;\n"
            continue
        match = re.match(r"\s*(\[[^]]+\]|Directive::\w+)\s*,\s*(.*)", args, re.S)
        assert match, (name, args)
        directives = re.findall(r"Directive::(\w+)", match[1])
        values = match[2]
        if "$this->getDomains()" in values:
            values = source[source.index("return ["):]
        tokens = re.findall(r"'([^']*)'|Keyword::(\w+)|Scheme::(\w+)", values)
        expressions = [f"Keyword::{variant(keyword)}.into()" if keyword else f"Scheme::{scheme}.into()" if scheme else f"{json.dumps(text)}.into()" for text, keyword, scheme in tokens]
        assert expressions, (name, values)
        for directive in directives:
            output += f"        policy.add_many(Directive::{variant(directive)}, [{', '.join(expressions)}])?;\n"
    output += "        Ok(())\n    }\n}\n\n"
    snapshot_name = {"CloudflareWebAnalytics": "Cloudflare…lytics", "VisualWebsiteOptimizer": "VisualWebs…imizer"}.get(name, name)
    snapshots = list((upstream / "tests/.pest/snapshots/PresetTest").glob(f"*_{snapshot_name}___.snap"))
    assert len(snapshots) == 1, name
    (fixtures / f"{name}.txt").write_text(snapshots[0].read_text().strip().replace("\n", ";"))
    tests += f'#[test]\nfn {re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()}() {{\n    let mut policy = Policy::new();\n    policy.preset(&{name}, None).unwrap();\n    assert_eq!(policy.to_string(), include_str!("fixtures/presets/{name}.txt"));\n}}\n'
(root / "src/presets.rs").write_text(output)
(root / "tests/presets.rs").write_text(tests)
