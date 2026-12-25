# SigmaOS-waybar-themes

Waybar theme engine: palette tokens to style.css + config.jsonc, SigmaOS persona themes.

## Status & Architecture
- **Maturity:** `Beta`
- **Provides:** `waybar-themes`, `waybar-css-renderer`, `waybar-config`
- **Depends On:** None declared
- **Test Evidence:** 17 tests green; CLI e2e verified (demo all themes, css/config/vars render)
- **Source Modules:** `src/lib.rs`, `src/main.rs`, `src/themes.rs`

## Verification
```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
