# SigmaOS-waybar-themes

Waybar theme engine: palette tokens to style.css + config.jsonc, SigmaOS persona themes

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `waybar-themes`, `waybar-css-renderer`, `waybar-config`
- **Depends on:** none declared
- **Test evidence:** `17 tests green; CLI e2e verified (demo all themes, css/config/vars render)`
- **Next milestone:** install command, wallust palette import, per-module overrides, reload hook

## Modules

- `themes`

## Overview

Waybar theme engine — palette tokens rendered to `style.css` and
`config.jsonc` for the SigmaOS desktop persona.

- **Category:** Desktop/UI
- **Engine:** waybar-themes
- **Tier:** 2
- **Language:** Rust
- **Provides:** waybar themes, palette renderer, config generator

## What it does

- **3 builtin persona themes** — `sigmaos-dark`, `sigmaos-light`,
  `sigmaos-hc` (high-contrast accessibility), each a 10-token `Palette`
  (bg/fg/accent/urgent/warning/overlay + workspace active/inactive
  pairs).
- **`render_css`** — real waybar selectors: `window#waybar`,
  `#workspaces` (+`button.active`/`urgent`), `#clock`, `#battery`
  (charging/critical/low states), `#network` (disconnected),
  `#pulseaudio` (muted), `#tray`, `#cpu`, `#memory`, `#custom-media`,
  `#temperature`, `#backlight`; structural validation (balanced
  braces, required selectors).
- **`render_config`** — `config.jsonc` skeleton: hyprland/workspaces
  (persistent 1–10), clock+uptime, battery states, grouped
  network/cpu, pulseaudio, custom media/temperature exec modules,
  tray.
- **`css_variables`** — `--waybar-*` token map for tooling.
- Typed `ThemeError` — `UnknownTheme`, `BadColor` (`#rrggbb[aa]`
  validation), `InvalidCss`.

## CLI

```sh
sigmaos-waybar-themes list|modules|demo
sigmaos-waybar-themes css sigmaos-dark > style.css
sigmaos-waybar-themes config sigmaos-dark > config.jsonc
sigmaos-waybar-themes render sigmaos-hc
sigmaos-waybar-themes vars sigmaos-light
```

## Honest limits

Theme *generation* only — does not install into `~/.config/waybar/`
or manage the waybar process. No quickshell/gtk themes (see
`SigmaOS-theme-*` published family for the general engine).

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-waybar-themes)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
