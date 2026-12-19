use ratatui::style::Color;
use std::{env, fs, path::Path, path::PathBuf};

/// Colors from the active Omarchy theme, or a dark built-in fallback (same as copyzer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub accent: Color,
    pub background: Color,
    pub foreground: Color,
    pub muted: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            accent: Color::Rgb(0x25, 0x63, 0xEB),
            background: Color::Rgb(0x0F, 0x17, 0x2A),
            foreground: Color::Rgb(0xF8, 0xFA, 0xFC),
            muted: Color::Rgb(0x64, 0x74, 0x8B),
        }
    }
}

impl Theme {
    /// Read `$XDG_STATE_HOME` (or `~/.local/state`) `/omarchy/current/theme/colors.toml`.
    /// Any missing variable, file or color gives the fallback. Never panics.
    pub fn load() -> Self {
        let state = env::var_os("XDG_STATE_HOME")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                env::var_os("HOME")
                    .filter(|s| !s.is_empty())
                    .map(|h| PathBuf::from(h).join(".local/state"))
            });
        match state {
            Some(dir) => Self::from_dir(&dir.join("omarchy/current/theme")),
            None => Self::default(),
        }
    }

    pub fn from_dir(dir: &Path) -> Self {
        fs::read_to_string(dir.join("colors.toml"))
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }

    /// Omarchy colors.toml is flat `key = "#rrggbb"`. Bad lines and bad colors keep the fallback.
    /// shortcut: not a full TOML parser (no escapes, no multi-line strings); fine for this file.
    pub fn parse(text: &str) -> Self {
        let mut t = Self::default();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                break; // flat keys only; stop at the first table
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let Some(color) = quoted(val).and_then(hex) else {
                continue;
            };
            match key.trim() {
                "accent" => t.accent = color,
                "background" => t.background = color,
                "foreground" => t.foreground = color,
                "color8" => t.muted = color,
                _ => {}
            }
        }
        t
    }
}

/// Text inside the first pair of matching quotes; anything after it (a comment) is ignored.
fn quoted(val: &str) -> Option<&str> {
    let val = val.trim();
    let q = val.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    val[1..].split_once(q).map(|(inner, _)| inner)
}

fn hex(s: &str) -> Option<Color> {
    let h = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some(Color::Rgb(p(0)?, p(2)?, p(4)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_omarchy_colors() {
        let t = Theme::parse(
            "# comment\naccent = \"#FFD60A\" # tail\nbackground = '11111B'\nforeground=\"#CDD6F4\"\ncolor8 = \"#585B70\"\ncolor1 = \"#F38BA8\"\n",
        );
        assert_eq!(t.accent, Color::Rgb(0xFF, 0xD6, 0x0A));
        assert_eq!(t.background, Color::Rgb(0x11, 0x11, 0x1B));
        assert_eq!(t.foreground, Color::Rgb(0xCD, 0xD6, 0xF4));
        assert_eq!(t.muted, Color::Rgb(0x58, 0x5B, 0x70));
    }

    #[test]
    fn bad_input_keeps_fallback() {
        let d = Theme::default();
        for bad in [
            "",
            "\u{0}\u{1}garbage",
            "accent = \"not-a-color\"",
            "accent = \"#12345\"",
            "accent = \"#ééé\"",
            "accent = #FFFFFF",
            "accent = \"#FFFFFF",
            "= = =",
            "[x]\naccent = \"#FFFFFF\"",
        ] {
            assert_eq!(Theme::parse(bad), d, "input {bad:?}");
        }
    }

    #[test]
    fn missing_dir_or_file_falls_back() {
        let nope = env::temp_dir().join("larsync-theme-test-does-not-exist");
        assert_eq!(Theme::from_dir(&nope), Theme::default());
    }

    #[test]
    fn reads_file_from_dir() {
        let dir = env::temp_dir().join(format!("larsync-theme-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("colors.toml"), "accent = \"#010203\"\n").unwrap();
        assert_eq!(Theme::from_dir(&dir).accent, Color::Rgb(1, 2, 3));
        fs::remove_dir_all(&dir).unwrap();
    }
}
