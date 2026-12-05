//! Saving tuned tokens: rewrites the library's constants in its source, so the next build has
//! them (under `rune dev` the Studio rebuilds with them at once).
//!
//! `rune dev` builds from a private copy of the source under `~/.cache/rune-dev`, and syncs the
//! real files over it, so a save has to find the real files: `STUDIO_LIBRARY` if set, else by
//! walking up from where the Studio was started, else from where it was built — never the copy.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// The library's source directory, if it can be found outside rune dev's copy.
fn library() -> Result<PathBuf, String> {
    let is_lib = |p: &std::path::Path| p.join("space.rs").is_file() && p.join("text.rs").is_file();
    let copy = |p: &std::path::Path| p.components().any(|c| c.as_os_str() == "rune-dev");
    if let Some(dir) = std::env::var_os("STUDIO_LIBRARY").map(PathBuf::from) {
        return if is_lib(&dir) { Ok(dir) } else { Err(format!("STUDIO_LIBRARY {} has no tokens", dir.display())) };
    }
    let mut starts = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    starts.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    for start in starts {
        for dir in start.ancestors() {
            let lib = dir.join("crates/ui/src");
            if is_lib(&lib) && !copy(&lib) {
                return Ok(lib);
            }
        }
    }
    Err("couldn't find the library's source; set STUDIO_LIBRARY to crates/ui/src".into())
}

fn src(file: &str) -> Result<PathBuf, String> {
    Ok(library()?.join(file))
}

/// Writes every value; returns how many.
pub fn save(tuned: &BTreeMap<String, f32>) -> Result<usize, String> {
    for (key, &v) in tuned {
        let (module, name) = key.split_once('.').ok_or_else(|| format!("bad key {key}"))?;
        match module {
            "space" | "radius" => rewrite(&format!("{module}.rs"), name, |line| number(line, v))?,
            "text" => {
                let name = name.to_uppercase().replace('-', "_");
                rewrite("text.rs", &name, |line| text_size(line, v))?
            }
            _ => return Err(format!("can't save {key} yet")),
        }
    }
    Ok(tuned.len())
}

/// Rewrites the line `pub const {name}: ...` of `file` with `edit`.
fn rewrite(file: &str, name: &str, edit: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    let path = src(file)?;
    let source = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let head = format!("pub const {name}:");
    let mut found = false;
    let mut out = String::with_capacity(source.len());
    for line in source.split_inclusive('\n') {
        if line.starts_with(&head) {
            out.push_str(&edit(line).ok_or_else(|| format!("couldn't read {name} in {file}"))?);
            found = true;
        } else {
            out.push_str(line);
        }
    }
    if !found {
        return Err(format!("no {name} in {file}"));
    }
    std::fs::write(&path, out).map_err(|e| format!("{}: {e}", path.display()))
}

fn lit(v: f32) -> String {
    if v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") }
}

/// `pub const S2: f32 = 8.0;` with a new number.
fn number(line: &str, v: f32) -> Option<String> {
    let eq = line.find("= ")? + 2;
    let end = line[eq..].find(';')? + eq;
    Some(format!("{}{}{}", &line[..eq], lit(v), &line[end..]))
}

/// `TextStyle::new(14.0, 400.0)...lh(20.0)` with a new size, the line height kept in proportion.
fn text_size(line: &str, size: f32) -> Option<String> {
    let a = line.find("TextStyle::new(")? + "TextStyle::new(".len();
    let a_end = line[a..].find(',')? + a;
    let old: f32 = line[a..a_end].trim().parse().ok()?;
    let b = line.find(".lh(")? + ".lh(".len();
    let b_end = line[b..].find(')')? + b;
    let lh: f32 = line[b..b_end].trim().parse().ok()?;
    let new_lh = (size * lh / old).round();
    Some(format!("{}{}{}{}{}", &line[..a], lit(size), &line[a_end..b], lit(new_lh), &line[b_end..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_numbers_and_text_sizes() {
        assert_eq!(number("pub const S2: f32 = 8.0;\n", 10.0).unwrap(), "pub const S2: f32 = 10.0;\n");
        assert_eq!(
            text_size("pub const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);\n", 16.0).unwrap(),
            "pub const BODY: TextStyle = TextStyle::new(16.0, 400.0).lh(23.0);\n"
        );
        assert_eq!(
            text_size("pub const MONO: TextStyle = TextStyle::new(12.0, 400.0).mono().lh(18.0);\n", 13.0).unwrap(),
            "pub const MONO: TextStyle = TextStyle::new(13.0, 400.0).mono().lh(20.0);\n"
        );
    }
}
