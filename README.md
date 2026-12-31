# palette

The shared colour scheme for my apps. The canonical theme lives in the NixOS config (`themes/<slug>.nix` in KaheroH/nixos, with `themes/default.nix` selecting the active one). home-manager writes it to `~/.config/theme/palette.toml`, and this crate loads it.

```rust
let _watch = palette::watch().ok(); // live reload; keep the guard alive
// in draw:
Style::new().fg(palette::tui::fg()).bg(palette::tui::bg())
```

- `palette::current()` returns the active `Theme`: `base16`, `ansi`, `extras` and `roles`.
- `palette::tui::<role>()` returns a ratatui `Color` from the live theme (feature `ratatui`, on by default). `tui::base(0xD)` and `tui::extra("pink")` cover the cases no role fits.
- `palette::watch()` watches the file's directory, because home-manager replaces the link rather than writing through it. A changed file swaps in the new theme and bumps `palette::generation()`. A file that fails to parse is logged and ignored.
- If the file is missing or broken at startup, the crate falls back to compiled-in Carnation and logs why.
- `$PALETTE_FILE` overrides the path.

`palette::tui::chrome` is the shared look of my TUIs, taken from spyglass: `frame` splits the screen into a one-row header and footer around the body, `bar` puts a line on `surface`, `header("app", segments)` joins segments with ` │ `, `hints` and `problem` fill the footer (a warning or error replaces the hints for `PROBLEM_SECS`), `block(title, focused)` is a square-bordered pane in `accent` or `selection`, `selected(focused)` is the selected-row style, and `Mark` is the `● ○ ◌ ▲ ✖` health marks.

Roles: `bg`, `surface`, `selection`, `muted`, `subtle`, `fg`, `fg_bright`, `error`, `warn`, `ok`, `info`, `accent`, `highlight`. To add one, add it to the `roles!` list in `src/lib.rs`, to `src/carnation.rs`, and to every theme file's `roles`.

`tests/nix.rs` evaluates `~/.config/nixos/themes/carnation.nix` (or `$PALETTE_NIX_THEME`) and fails if the compiled-in fallback has drifted from it. KaheroH/nixos is private, so set `PALETTE_SKIP_NIX_CHECK=1` where it isn't checked out.

Spans on `palette.load` carry `peer = "theme_file"`, so a flowmap topology with a `theme_file` node draws the edge to the file.

`cargo run --example show` prints the active roles and reprints them on every reload.
