//! ratatui colours from the live theme: one function per role, plus raw slots.
//!
//! Each call reads [`crate::current`], so a frame drawn after a reload uses the new theme.

use ratatui::style::Color;

use crate::Rgb;

pub use crate::role_fns::*;

pub mod chrome;

pub const fn color(c: Rgb) -> Color {
    Color::Rgb(c.r, c.g, c.b)
}

impl From<Rgb> for Color {
    fn from(c: Rgb) -> Self {
        color(c)
    }
}

/// A base16 slot by number, `0x0..=0xF`, for when no role fits. Out-of-range numbers wrap.
pub fn base(slot: u8) -> Color {
    let b = crate::current().base16;
    color(match slot & 0xF {
        0x0 => b.base00,
        0x1 => b.base01,
        0x2 => b.base02,
        0x3 => b.base03,
        0x4 => b.base04,
        0x5 => b.base05,
        0x6 => b.base06,
        0x7 => b.base07,
        0x8 => b.base08,
        0x9 => b.base09,
        0xA => b.base0A,
        0xB => b.base0B,
        0xC => b.base0C,
        0xD => b.base0D,
        0xE => b.base0E,
        _ => b.base0F,
    })
}

/// A theme extra (`orange`, `pink`, `lilac`, `cursor` in Carnation) by name, if the theme has it.
pub fn extra(name: &str) -> Option<Color> {
    crate::current().extras.get(name).copied().map(color)
}
