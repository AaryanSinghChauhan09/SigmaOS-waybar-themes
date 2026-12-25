//! waybar-themes — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use waybar_themes_lib::{Component, ComponentLifecycle};

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("waybar-themes: {e}");
        std::process::exit(1);
    }
    println!("waybar-themes: ok");
}
