//! The compiled-in fallback must match the canonical theme in the NixOS config.
//!
//! Evaluates `themes/carnation.nix` with `nix eval --json` and deserializes it through the same
//! `Theme` the app reads `palette.toml` into, so a schema change on either side fails here too.
//!
//! Path: `$PALETTE_NIX_THEME`, else `~/.config/nixos/themes/carnation.nix`. KaheroH/nixos is
//! private, so where neither exists, set `PALETTE_SKIP_NIX_CHECK=1` to skip on purpose.

use std::{path::PathBuf, process::Command};

use palette::Theme;

fn theme_path() -> PathBuf {
    std::env::var_os("PALETTE_NIX_THEME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("HOME is unset"))
                .join(".config/nixos/themes/carnation.nix")
        })
}

#[test]
fn fallback_matches_carnation_nix() {
    let path = theme_path();
    if std::env::var_os("PALETTE_SKIP_NIX_CHECK").is_some() {
        eprintln!(
            "PALETTE_SKIP_NIX_CHECK is set; not comparing against {}",
            path.display()
        );
        return;
    }
    assert!(
        path.exists(),
        "{} does not exist. Set PALETTE_NIX_THEME to carnation.nix, or PALETTE_SKIP_NIX_CHECK=1 to skip.",
        path.display()
    );

    let out = Command::new("nix")
        .args([
            "--extra-experimental-features",
            "nix-command",
            "eval",
            "--json",
            "--file",
        ])
        .arg(&path)
        .output()
        .expect("running nix eval (is nix on PATH?)");
    assert!(
        out.status.success(),
        "nix eval failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let from_nix: Theme =
        serde_json::from_slice(&out.stdout).expect("carnation.nix does not fit the Theme schema");
    let fallback = Theme::carnation();

    assert_eq!(fallback.base16, from_nix.base16, "base16 drifted");
    assert_eq!(fallback.ansi, from_nix.ansi, "ansi drifted");
    assert_eq!(fallback.extras, from_nix.extras, "extras drifted");
    assert_eq!(fallback.roles, from_nix.roles, "roles drifted");
    assert_eq!(fallback, from_nix);
}
