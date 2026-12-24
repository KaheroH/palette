//! The shared colour scheme for my apps.
//!
//! The canonical theme lives in the NixOS config (`themes/<slug>.nix` in KaheroH/nixos). NixOS
//! writes the active one to `~/.config/theme/palette.toml`, and this crate loads it:
//!
//! - [`current`] returns the active [`Theme`]. The first call loads the file, or falls back to
//!   compiled-in Carnation if it is missing or does not parse.
//! - [`watch`] starts a file watcher that swaps in the new theme when the file changes. Keep the
//!   returned [`Watch`] alive for as long as reloads should happen.
//! - [`tui`] (feature `ratatui`, on by default) has one function per role returning a ratatui
//!   `Color` from the live theme, so a redraw picks up a change without the app doing anything.
//!
//! `$PALETTE_FILE` overrides the path.

use std::{
    collections::BTreeMap,
    fmt,
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

use arc_swap::ArcSwap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tracing::{debug, info, instrument, warn};

mod carnation;
pub use carnation::{CARNATION_ANSI, CARNATION_BASE16, CARNATION_ROLES};

#[cfg(feature = "ratatui")]
pub mod tui;

/// One sRGB colour.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn hex(v: u32) -> Self {
        Self {
            r: (v >> 16) as u8,
            g: (v >> 8) as u8,
            b: v as u8,
        }
    }

    pub const fn array(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    /// Parses `rrggbb` or `#rrggbb`.
    pub fn parse(s: &str) -> Result<Self, String> {
        let h = s.strip_prefix('#').unwrap_or(s);
        if h.len() != 6 {
            return Err(format!("{s:?} is not a 6-digit hex colour"));
        }
        u32::from_str_radix(h, 16)
            .map(Self::hex)
            .map_err(|e| format!("{s:?}: {e}"))
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl fmt::Debug for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for Rgb {
    /// As `rrggbb`, the form the NixOS theme files use.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b))
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// The 16 base16 slots (<https://github.com/tinted-theming/home/blob/main/styling.md>).
#[allow(non_snake_case)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Base16 {
    pub base00: Rgb,
    pub base01: Rgb,
    pub base02: Rgb,
    pub base03: Rgb,
    pub base04: Rgb,
    pub base05: Rgb,
    pub base06: Rgb,
    pub base07: Rgb,
    pub base08: Rgb,
    pub base09: Rgb,
    pub base0A: Rgb,
    pub base0B: Rgb,
    pub base0C: Rgb,
    pub base0D: Rgb,
    pub base0E: Rgb,
    pub base0F: Rgb,
}

/// The terminal's ANSI 16.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ansi {
    pub black: Rgb,
    pub red: Rgb,
    pub green: Rgb,
    pub yellow: Rgb,
    pub blue: Rgb,
    pub magenta: Rgb,
    pub cyan: Rgb,
    pub white: Rgb,
    pub bright_black: Rgb,
    pub bright_red: Rgb,
    pub bright_green: Rgb,
    pub bright_yellow: Rgb,
    pub bright_blue: Rgb,
    pub bright_magenta: Rgb,
    pub bright_cyan: Rgb,
    pub bright_white: Rgb,
}

/// Declares [`Roles`] and, with the `ratatui` feature, one `tui::<role>()` function per role.
/// A role added here must also be added to every theme file's `roles`.
macro_rules! roles {
    ($($(#[doc = $doc:literal])* $name:ident),* $(,)?) => {
        /// Semantic names mapped onto the theme's colours. Use these before raw slots.
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
        pub struct Roles {
            $($(#[doc = $doc])* pub $name: Rgb,)*
        }

        /// Re-exported from [`tui`].
        #[cfg(feature = "ratatui")]
        mod role_fns {
            $(
                $(#[doc = $doc])*
                pub fn $name() -> ::ratatui::style::Color {
                    crate::tui::color(crate::current().roles.$name)
                }
            )*
        }
    };
}

roles! {
    /// Background.
    bg,
    /// Raised surfaces: status bars, gutters.
    surface,
    /// Selected row or region.
    selection,
    /// De-emphasised text: comments, borders, inactive items.
    muted,
    /// Secondary text, one step brighter than `muted`.
    subtle,
    /// Body text.
    fg,
    /// Emphasised text.
    fg_bright,
    /// Errors and failures.
    error,
    /// Warnings and in-progress states.
    warn,
    /// Success and healthy states.
    ok,
    /// Informational accents and neutral data series.
    info,
    /// Focus and primary accent.
    accent,
    /// Secondary highlight, distinct from `accent`.
    highlight,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Polarity {
    Dark,
    Light,
}

/// A complete theme, as written to `palette.toml`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub author: Option<String>,
    pub polarity: Polarity,
    pub base16: Base16,
    pub ansi: Ansi,
    #[serde(default)]
    pub extras: BTreeMap<String, Rgb>,
    pub roles: Roles,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("reading {path}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("parsing {path}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("{path} has no parent directory to watch")]
    NoParent { path: PathBuf },
    #[error("watching {dir}")]
    Watch {
        dir: PathBuf,
        #[source]
        source: notify::Error,
    },
}

impl Error {
    fn is_not_found(&self) -> bool {
        matches!(self, Error::Read { source, .. } if source.kind() == std::io::ErrorKind::NotFound)
    }
}

impl Theme {
    /// The compiled-in fallback. `tests/nix.rs` checks it against `themes/carnation.nix`.
    pub fn carnation() -> Self {
        carnation::theme()
    }

    pub fn from_toml(s: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(s)
    }

    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("a Theme always serializes")
    }

    #[instrument(
        level = "info",
        name = "palette.load",
        fields(path = %path.display(), peer = "theme_file"),
        err(level = "debug")
    )]
    pub fn load(path: &Path) -> Result<Self, Error> {
        let text = std::fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.into(),
            source,
        })?;
        let theme = Self::from_toml(&text).map_err(|source| Error::Parse {
            path: path.into(),
            source,
        })?;
        debug!(theme = %theme.slug, bytes = text.len(), "parsed theme file");
        Ok(theme)
    }
}

/// `$PALETTE_FILE`, else `$XDG_CONFIG_HOME/theme/palette.toml`, else `~/.config/theme/palette.toml`.
pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("PALETTE_FILE") {
        return p.into();
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    config.join("theme").join("palette.toml")
}

/// Loads `path`, or returns Carnation if that fails. Logs which one it chose and why.
#[instrument(name = "palette.load_or_fallback", fields(path = %path.display()))]
pub fn load_or_fallback(path: &Path) -> Theme {
    match Theme::load(path) {
        Ok(t) => {
            info!(theme = %t.slug, "using the theme from the palette file");
            t
        }
        Err(e) => {
            warn!(
                error = %e,
                cause = %std::error::Error::source(&e).map(|s| s.to_string()).unwrap_or_default(),
                fallback = "carnation",
                "chose compiled-in Carnation because the palette file could not be loaded"
            );
            Theme::carnation()
        }
    }
}

struct Global {
    path: PathBuf,
    theme: ArcSwap<Theme>,
    generation: AtomicU64,
}

static GLOBAL: OnceLock<Global> = OnceLock::new();

fn global() -> &'static Global {
    GLOBAL.get_or_init(|| {
        let path = default_path();
        let theme = load_or_fallback(&path);
        Global {
            path,
            theme: ArcSwap::from_pointee(theme),
            generation: AtomicU64::new(0),
        }
    })
}

/// The active theme. Cheap: call it once per frame, or per use.
pub fn current() -> Arc<Theme> {
    global().theme.load_full()
}

/// Bumped each time [`watch`] swaps in a changed theme. Apps that cache derived styles can
/// compare it to know when to rebuild them.
pub fn generation() -> u64 {
    global().generation.load(Ordering::Acquire)
}

/// The file [`current`] was loaded from (or would have been).
pub fn path() -> &'static Path {
    &global().path
}

/// Keeps the watcher running. Dropping it stops reloads.
pub struct Watch {
    _watcher: notify::RecommendedWatcher,
}

/// Watches the palette file's directory and swaps in the new theme when the file changes.
///
/// The directory rather than the file, because home-manager replaces the symlink on a switch
/// instead of writing through it. Fails if the directory does not exist (no theme installed);
/// [`current`] then keeps the fallback.
#[instrument(name = "palette.watch", err(level = "warn"))]
pub fn watch() -> Result<Watch, Error> {
    use notify::Watcher as _;

    let g = global();
    let dir = g
        .path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .ok_or_else(|| Error::NoParent {
            path: g.path.clone(),
        })?;
    let file_name = g.path.file_name().map(|n| n.to_os_string());
    let span = tracing::Span::current();

    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        let _enter = span.enter();
        match res {
            Ok(ev) if ev.paths.iter().any(|p| p.file_name().map(|n| n.to_os_string()) == file_name) => reload(&ev.kind),
            Ok(ev) => debug!(kind = ?ev.kind, paths = ?ev.paths, "ignored event for another file in the theme directory"),
            Err(e) => warn!(error = %e, "file watcher reported an error; the current theme stays"),
        }
    })
    .map_err(|source| Error::Watch { dir: dir.into(), source })?;
    watcher
        .watch(dir, notify::RecursiveMode::NonRecursive)
        .map_err(|source| Error::Watch {
            dir: dir.into(),
            source,
        })?;
    info!(dir = %dir.display(), "watching the palette file for changes");
    Ok(Watch { _watcher: watcher })
}

#[instrument(level = "debug", name = "palette.reload", skip_all, fields(kind = ?kind))]
fn reload(kind: &notify::EventKind) {
    let g = global();
    match Theme::load(&g.path) {
        Ok(t) if *g.theme.load_full() == t => {
            debug!(theme = %t.slug, "file event left the theme unchanged; nothing to swap")
        }
        Ok(t) => {
            let generation = g.generation.fetch_add(1, Ordering::AcqRel) + 1;
            info!(theme = %t.slug, generation, "palette file changed; swapped in the new theme");
            g.theme.store(Arc::new(t));
        }
        // home-manager removes the old link before creating the new one.
        Err(e) if e.is_not_found() => {
            debug!("palette file is gone for now; keeping the current theme until it reappears")
        }
        Err(e) => warn!(
            error = %e,
            cause = %std::error::Error::source(&e).map(|s| s.to_string()).unwrap_or_default(),
            "chose to keep the current theme because the changed palette file could not be loaded"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_parses_with_and_without_hash() {
        assert_eq!(Rgb::parse("0d1412").unwrap(), Rgb::hex(0x0d1412));
        assert_eq!(Rgb::parse("#D46673").unwrap(), Rgb::hex(0xd46673));
        assert!(Rgb::parse("abc").is_err());
        assert!(Rgb::parse("zzzzzz").is_err());
        assert_eq!(Rgb::hex(0x0d1412).to_string(), "#0d1412");
    }

    #[test]
    fn missing_file_falls_back_to_carnation() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            load_or_fallback(&dir.path().join("nope.toml")),
            Theme::carnation()
        );
    }

    #[test]
    fn missing_role_is_a_parse_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("palette.toml");
        std::fs::write(&p, "name = \"x\"\nslug = \"x\"\npolarity = \"dark\"\n").unwrap();
        assert!(matches!(Theme::load(&p), Err(Error::Parse { .. })));
        assert_eq!(load_or_fallback(&p), Theme::carnation());
    }
}
