//! Carnation, compiled in as the fallback. These are the only hex literals outside the NixOS
//! theme file, and `tests/nix.rs` fails if they drift from `themes/carnation.nix`.

use std::collections::BTreeMap;

use crate::{Ansi, Base16, Polarity, Rgb, Roles, Theme};

const fn h(v: u32) -> Rgb {
    Rgb::hex(v)
}

pub const CARNATION_BASE16: Base16 = Base16 {
    base00: h(0x0d1412),
    base01: h(0x162326),
    base02: h(0x22343a),
    base03: h(0x52646c),
    base04: h(0x8a9aa3),
    base05: h(0xd2c0c8),
    base06: h(0xe2d6db),
    base07: h(0xf0e8ea),
    base08: h(0xd46673),
    base09: h(0xe48d5d),
    base0A: h(0xe4ad71),
    base0B: h(0x458a72),
    base0C: h(0x41897f),
    base0D: h(0x537fb9),
    base0E: h(0xa391c3),
    base0F: h(0xae6591),
};

pub const CARNATION_ANSI: Ansi = Ansi {
    black: h(0x162326),
    red: h(0xd46673),
    green: h(0x458a72),
    yellow: h(0xe4ad71),
    blue: h(0x537fb9),
    magenta: h(0xd87f9c),
    cyan: h(0x41897f),
    white: h(0xd2c0c8),
    bright_black: h(0x52646c),
    bright_red: h(0xf07f8b),
    bright_green: h(0x5ea38a),
    bright_yellow: h(0xffc78a),
    bright_blue: h(0x6a97d3),
    bright_magenta: h(0xf398b5),
    bright_cyan: h(0x5aa297),
    bright_white: h(0xf0e8ea),
};

const PINK: Rgb = h(0xd87f9c);

pub const CARNATION_ROLES: Roles = {
    let b = CARNATION_BASE16;
    Roles {
        bg: b.base00,
        surface: b.base01,
        selection: b.base02,
        muted: b.base03,
        subtle: b.base04,
        fg: b.base05,
        fg_bright: b.base07,
        error: b.base08,
        warn: b.base0A,
        ok: b.base0B,
        info: b.base0D,
        accent: b.base0E,
        highlight: PINK,
    }
};

pub(crate) fn theme() -> Theme {
    Theme {
        name: "Carnation".into(),
        slug: "carnation".into(),
        author: Some("kharriot, from John Singer Sargent (1885–86)".into()),
        polarity: Polarity::Dark,
        base16: CARNATION_BASE16,
        ansi: CARNATION_ANSI,
        extras: BTreeMap::from([
            ("orange".into(), h(0xe48d5d)),
            ("pink".into(), PINK),
            ("lilac".into(), h(0xa391c3)),
            ("cursor".into(), h(0xe4ad71)),
        ]),
        roles: CARNATION_ROLES,
    }
}
