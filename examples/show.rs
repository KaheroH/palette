//! Prints the active theme's roles, then reprints them whenever the palette file changes.
//! `RUST_LOG=palette=debug cargo run --example show` shows the crate's decisions on stderr.

use std::time::Duration;

fn print_roles() {
    let t = palette::current();
    println!(
        "{} ({}) from {} – generation {}",
        t.name,
        t.slug,
        palette::path().display(),
        palette::generation()
    );
    let r = t.roles;
    for (name, c) in [
        ("bg", r.bg),
        ("surface", r.surface),
        ("selection", r.selection),
        ("muted", r.muted),
        ("subtle", r.subtle),
        ("fg", r.fg),
        ("fg_bright", r.fg_bright),
        ("error", r.error),
        ("warn", r.warn),
        ("ok", r.ok),
        ("info", r.info),
        ("accent", r.accent),
        ("highlight", r.highlight),
    ] {
        println!("  \x1b[48;2;{};{};{}m    \x1b[0m {c} {name}", c.r, c.g, c.b);
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    print_roles();
    if std::env::args().any(|a| a == "--once") {
        return;
    }
    let _watch = palette::watch()
        .map_err(|e| eprintln!("not watching: {e}"))
        .ok();
    let mut seen = palette::generation();
    loop {
        std::thread::sleep(Duration::from_millis(250));
        if palette::generation() != seen {
            seen = palette::generation();
            print_roles();
        }
    }
}
