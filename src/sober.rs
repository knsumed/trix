//! Everything that touches Sober (org.vinegarhq.Sober flatpak).
use crate::flags::Val;
use serde_json::{Map, Value};
use std::{fs, io, path::{Path, PathBuf}, process::Command};

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

pub fn config_path() -> PathBuf {
    home().join(".var/app/org.vinegarhq.Sober/config/sober/config.json")
}

pub fn basic_settings_path() -> PathBuf {
    home().join(".var/app/org.vinegarhq.Sober/data/sober/appData/GlobalBasicSettings_13.xml")
}

/// Sober's config.json is JSON with comments (it starts with a `// !!!` warning). Blank out
/// `//` and `/* */` comments outside strings so serde_json can read it.
fn strip_comments(s: &str) -> String {
    let (mut out, mut chars) = (String::with_capacity(s.len()), s.chars().peekable());
    let (mut in_str, mut esc) = (false, false);
    while let Some(c) = chars.next() {
        if in_str {
            out.push(c);
            if esc { esc = false } else if c == '\\' { esc = true } else if c == '"' { in_str = false }
            continue;
        }
        match (c, chars.peek()) {
            ('"', _) => { in_str = true; out.push(c) }
            ('/', Some('/')) => while chars.next_if(|&n| n != '\n').is_some() {},
            ('/', Some('*')) => {
                chars.next();
                let mut prev = ' ';
                for n in chars.by_ref() {
                    if prev == '*' && n == '/' { break }
                    prev = n;
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Replace `fflags` and `graphics_optimization_mode` in Sober's config, keep every other key
/// and the comment header above the JSON.
pub fn merge_config(existing: Option<&str>, flags: &[(&str, Val)], mode: &str) -> Result<String, String> {
    let existing = existing.unwrap_or("").trim_start_matches('\u{feff}');
    let header = existing.find('{').map_or("", |i| &existing[..i]);
    let header = if strip_comments(header).trim().is_empty() { header } else { "" };
    let clean = strip_comments(existing);
    let mut root: Map<String, Value> = if clean.trim().is_empty() {
        Map::new()
    } else {
        serde_json::from_str(&clean).map_err(|e| format!("Sober config.json is not valid JSON, not touching it ({e}). If it is corrupted, delete it: Sober recreates it on next start."))?
    };
    let fflags: Map<String, Value> = flags
        .iter()
        .map(|(k, v)| (k.to_string(), match v { Val::Bool(b) => Value::from(*b), Val::Int(i) => Value::from(*i) }))
        .collect();
    root.insert("fflags".into(), Value::Object(fflags));
    root.insert("graphics_optimization_mode".into(), Value::from(mode));
    Ok(format!("{header}{}", serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?))
}

/// Set `<int name="FramerateCap">N</int>`. None if the tag is missing.
pub fn set_fps_cap(xml: &str, cap: u32) -> Option<String> {
    let tag = "<int name=\"FramerateCap\">";
    let start = xml.find(tag)? + tag.len();
    let end = start + xml[start..].find("</int>")?;
    Some(format!("{}{}{}", &xml[..start], cap, &xml[end..]))
}

/// Write through a temp file so a crash never leaves a half-written config.
fn write_atomic(path: &Path, data: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("trix-tmp");
    fs::write(&tmp, data)?;
    fs::rename(tmp, path)
}

pub fn apply(flags: &[(&str, Val)], mode: &str, fps_cap: Option<u32>) -> Result<Vec<String>, String> {
    let mut notes = vec![];
    let path = config_path();
    let existing = fs::read_to_string(&path).ok();
    let out = merge_config(existing.as_deref(), flags, mode)?;
    write_atomic(&path, &out).map_err(|e| format!("writing {}: {e}", path.display()))?;
    notes.push(format!("{} flags written to Sober config", flags.len()));

    if let Some(cap) = fps_cap {
        let p = basic_settings_path();
        match fs::read_to_string(&p).ok().and_then(|x| set_fps_cap(&x, cap)) {
            Some(x) => {
                write_atomic(&p, &x).map_err(|e| format!("writing {}: {e}", p.display()))?;
                notes.push(format!("FPS cap set to {cap}"));
            }
            None => notes.push("FPS cap not set: join a game in Sober once so GlobalBasicSettings_13.xml exists".into()),
        }
    }
    Ok(notes)
}

pub fn is_running() -> bool {
    Command::new("flatpak")
        .args(["ps", "--columns=application"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| l.trim() == "org.vinegarhq.Sober"))
        .unwrap_or(false)
}

pub fn launch() -> io::Result<()> {
    Command::new("flatpak").args(["run", "org.vinegarhq.Sober"]).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_keeps_other_keys_and_replaces_flags() {
        let old = r#"{"close_on_leave":false,"fflags":{"Old":1},"use_opengl":true}"#;
        let out = merge_config(Some(old), &[("FFlagDebugSkyGray", Val::Bool(true))], "performance").unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["close_on_leave"], false);
        assert_eq!(v["use_opengl"], true);
        assert_eq!(v["fflags"], serde_json::json!({"FFlagDebugSkyGray": true}));
        assert_eq!(v["graphics_optimization_mode"], "performance");
    }

    #[test]
    fn merge_refuses_broken_json() {
        assert!(merge_config(Some("{nope"), &[], "balanced").is_err());
        assert!(merge_config(None, &[], "balanced").is_ok());
    }

    #[test]
    fn merge_reads_sober_comments_and_keeps_header() {
        let old = "\u{feff}// !!! WARNING: read the docs before editing !!!\n// second line\n{\n  \"url\": \"https://x.y/a//b\", // trailing\n  /* block */ \"close_on_leave\": true\n}\n";
        let out = merge_config(Some(old), &[], "balanced").unwrap();
        assert!(out.starts_with("// !!! WARNING: read the docs before editing !!!\n// second line\n{"));
        let v: Value = serde_json::from_str(&strip_comments(&out)).unwrap();
        assert_eq!(v["url"], "https://x.y/a//b");
        assert_eq!(v["close_on_leave"], true);
    }

    #[test]
    fn fps_cap() {
        let xml = r#"<x><int name="FramerateCap">60</int><int name="Other">1</int></x>"#;
        assert_eq!(set_fps_cap(xml, 240).unwrap(), r#"<x><int name="FramerateCap">240</int><int name="Other">1</int></x>"#);
        assert!(set_fps_cap("<x/>", 240).is_none());
    }
}
