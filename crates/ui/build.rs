//! Every Carbon icon as a static in `icons::carbon`, from `icons/carbon.json` (Iconify's
//! `@iconify-json/carbon`, Apache-2.0). Each is a static of its own, so an app carries only the
//! icons it names: the linker strips the rest. Nothing may list them all outside a gallery that
//! only Studio's own app builds, or every app would carry every icon.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=icons/carbon.json");
    let text = std::fs::read_to_string("icons/carbon.json").expect("icons/carbon.json");
    let set: serde_json::Value = serde_json::from_str(&text).expect("icons/carbon.json is JSON");
    let (w, h) = (set["width"].as_u64().unwrap_or(32), set["height"].as_u64().unwrap_or(32));
    let icons = set["icons"].as_object().expect("icons");
    let aliases = set["aliases"].as_object().expect("aliases");

    // Each by the name it is called by in Rust, with its own name and its drawing.
    let mut all: BTreeMap<String, (&str, &str)> = BTreeMap::new();
    let named = aliases.iter().map(|(name, parent)| (name, &icons[parent.as_str().expect("an alias's parent")]));
    for (name, body) in icons.iter().chain(named) {
        let body = body.as_str().expect("an icon's body is a string");
        if let Some((was, _)) = all.insert(ident(name), (name, body)) {
            panic!("{name} and {was} are both {}", ident(name));
        }
    }

    let mut out = String::new();
    for (ident, (name, body)) in &all {
        let svg = format!(r#"<svg viewBox="0 0 {w} {h}" fill="currentColor">{body}</svg>"#);
        writeln!(out, "/// Carbon's `{name}`.\npub static {ident}: Icon = Icon::svg({:?}, {svg:?});", format!("carbon-{name}")).unwrap();
    }
    // A build script is not an app: Cargo hands it its folder in the environment, and Rune's own
    // reader is not a dependency it has.
    #[allow(clippy::disallowed_methods)]
    let dest = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("carbon.rs");
    std::fs::write(dest, out).unwrap();
}

/// `workflow-automation` as `WORKFLOW_AUTOMATION`; one that starts with a digit (`3d-cursor`)
/// with a `_` before it, as a name cannot.
fn ident(name: &str) -> String {
    let upper: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
    if upper.starts_with(|c: char| c.is_ascii_digit()) { format!("_{upper}") } else { upper }
}
