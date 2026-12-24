//! Live reload, the way home-manager changes the file on a switch: the link is removed and a new
//! one pointing at a different store path takes its place.
//!
//! One test per binary, because the global theme is initialised once per process.

use std::{
    os::unix::fs::symlink,
    time::{Duration, Instant},
};

use palette::{Rgb, Theme};

#[test]
fn swapping_the_link_reloads_the_theme() {
    let dir = tempfile::tempdir().unwrap();
    let store = tempfile::tempdir().unwrap();
    let link = dir.path().join("palette.toml");

    let first = Theme::carnation();
    let mut second = Theme::carnation();
    second.slug = "second".into();
    second.roles.bg = Rgb::hex(0x102030);

    let a = store.path().join("a-palette.toml");
    let b = store.path().join("b-palette.toml");
    std::fs::write(&a, first.to_toml()).unwrap();
    std::fs::write(&b, second.to_toml()).unwrap();
    symlink(&a, &link).unwrap();

    // SAFETY: set before any other thread exists and before the global is first read.
    unsafe { std::env::set_var("PALETTE_FILE", &link) };

    assert_eq!(*palette::current(), first);
    assert_eq!(palette::generation(), 0);
    let _watch = palette::watch().expect("watching the temp dir");

    // A broken file must not replace the current theme.
    let bad = store.path().join("bad-palette.toml");
    std::fs::write(&bad, "this is not a theme").unwrap();
    std::fs::remove_file(&link).unwrap();
    symlink(&bad, &link).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        *palette::current(),
        first,
        "a broken file replaced the theme"
    );

    std::fs::remove_file(&link).unwrap();
    symlink(&b, &link).unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    while palette::current().slug != "second" {
        assert!(
            Instant::now() < deadline,
            "theme was not reloaded within 5 s"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(*palette::current(), second);
    assert_eq!(palette::generation(), 1);
    #[cfg(feature = "ratatui")]
    assert_eq!(
        palette::tui::bg(),
        ratatui::style::Color::Rgb(0x10, 0x20, 0x30)
    );
}
