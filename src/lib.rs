#![forbid(unsafe_code)]
//! SigmaOS-default-application-manager — MIME default-app registry.
//!
//! Parses mimeapps.list ([Default Applications] + per-mimetype
//! [Added Associations]), ~/.local/share/applications/*.desktop
//! MimeType= keys, and resolves the default app for a MIME type
//! with XDG precedence (~/.config > ~/.local > /etc > /usr).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct MimeApps {
    /// mimetype → desktop-id (e.g. "text/plain" → "org.gnome.gedit.desktop")
    pub defaults: BTreeMap<String, String>,
    /// mimetype → ordered added associations
    pub added: BTreeMap<String, Vec<String>>,
    /// mimetype → removed associations
    pub removed: BTreeMap<String, Vec<String>>,
}

/// Parse mimeapps.list content.
pub fn parse_mimeapps(text: &str) -> MimeApps {
    let mut m = MimeApps::default();
    let mut section = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_string();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        match section.as_str() {
            "Default Applications" => {
                if let Some(first) = v.split(';').map(str::trim).find(|s| !s.is_empty()) {
                    m.defaults.insert(k.to_string(), first.to_string());
                }
            }
            "Added Associations" => {
                let list: Vec<String> = v
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                m.added.insert(k.to_string(), list);
            }
            "Removed Associations" => {
                let list: Vec<String> = v
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                m.removed.insert(k.to_string(), list);
            }
            _ => {}
        }
    }
    m
}

/// Merge multiple mimeapps sources; earlier entries win for defaults.
pub fn merge(sources: &[MimeApps]) -> MimeApps {
    let mut out = MimeApps::default();
    for s in sources {
        for (k, v) in &s.defaults {
            out.defaults.entry(k.clone()).or_insert_with(|| v.clone());
        }
        for (k, v) in &s.added {
            out.added.entry(k.clone()).or_insert_with(|| v.clone());
        }
        for (k, v) in &s.removed {
            out.removed.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    out
}

/// Resolve default app for mimetype; falls back to added[0].
pub fn resolve(m: &MimeApps, mimetype: &str) -> Option<String> {
    if let Some(d) = m.defaults.get(mimetype) {
        return Some(d.clone());
    }
    m.added.get(mimetype).and_then(|v| v.first().cloned())
}

/// Extract MimeType= list from a .desktop file.
pub fn desktop_mimetypes(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("MimeType="))
        .flat_map(|v| v.split(';').map(|s| s.trim().to_string()))
        .filter(|s| !s.is_empty())
        .collect()
}

/// XDG config dirs for mimeapps.list (precedence order).
pub fn mimeapps_paths(
    config_home: &Path,
    data_home: &Path,
    xdg_config_dirs: &[PathBuf],
    xdg_data_dirs: &[PathBuf],
) -> Vec<PathBuf> {
    let mut out = vec![
        config_home.join("mimeapps.list"),
        data_home.join("applications/mimeapps.list"),
    ];
    for d in xdg_config_dirs {
        out.push(d.join("mimeapps.list"));
    }
    for d in xdg_data_dirs {
        out.push(d.join("applications/mimeapps.list"));
    }
    out
}

/// Load all mimeapps.list files that exist; returns merged view
/// plus per-file reports.
pub fn load_all(paths: &[PathBuf]) -> (MimeApps, Vec<(PathBuf, MimeApps)>) {
    let mut merged = Vec::new();
    let mut per_file = Vec::new();
    for p in paths {
        if let Ok(t) = std::fs::read_to_string(p) {
            let m = parse_mimeapps(&t);
            merged.push(m.clone());
            per_file.push((p.clone(), m));
        }
    }
    (merge(&merged), per_file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_defaults_and_added() {
        let t = "[Default Applications]\ntext/plain=gedit.desktop\n\n\
                 [Added Associations]\nimage/png=eog.desktop;gimp.desktop;\n\n\
                 [Removed Associations]\ntext/html=old.desktop;\n";
        let m = parse_mimeapps(t);
        assert_eq!(m.defaults.get("text/plain").unwrap(), "gedit.desktop");
        assert_eq!(m.added.get("image/png").unwrap().len(), 2);
        assert_eq!(m.removed.get("text/html").unwrap()[0], "old.desktop");
    }

    #[test]
    fn resolve_priority() {
        let m = parse_mimeapps("[Default Applications]\nx/y=a.desktop\n[Added Associations]\nx/z=b.desktop;c.desktop\n");
        assert_eq!(resolve(&m, "x/y").unwrap(), "a.desktop");
        assert_eq!(resolve(&m, "x/z").unwrap(), "b.desktop");
        assert!(resolve(&m, "x/none").is_none());
    }

    #[test]
    fn merge_first_wins() {
        let a = parse_mimeapps("[Default Applications]\nx/y=a.desktop\n");
        let b = parse_mimeapps("[Default Applications]\nx/y=b.desktop\n");
        let m = merge(&[a, b]);
        assert_eq!(m.defaults.get("x/y").unwrap(), "a.desktop");
    }

    #[test]
    fn desktop_mimetypes_parse() {
        let t = "[Desktop Entry]\nMimeType=text/plain;text/html;image/png;\n";
        let v = desktop_mimetypes(t);
        assert_eq!(v, vec!["text/plain", "text/html", "image/png"]);
    }
}
