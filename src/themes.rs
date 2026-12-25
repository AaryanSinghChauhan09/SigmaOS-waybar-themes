// SPDX-License-Identifier: GPL-3.0-or-later
//! Waybar theme engine: palette tokens → `style.css` + `config.jsonc`.
//!
//! Ships SigmaOS persona themes (dark/light/high-contrast) and renders
//! the CSS selectors waybar modules consume. Mechanism only — no waybar
//! process management.

use std::collections::BTreeMap;
use std::fmt;

/// Errors from theme operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeError {
    /// Unknown theme name.
    UnknownTheme(String),
    /// Color token is not `#rrggbb` or `#rrggbbaa`.
    BadColor {
        /// Token name.
        token: String,
        /// Offending value.
        value: String,
    },
    /// Rendered CSS failed structural validation.
    InvalidCss(String),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTheme(t) => write!(f, "unknown theme: {t}"),
            Self::BadColor { token, value } => {
                write!(f, "bad color for {token}: {value:?}")
            }
            Self::InvalidCss(d) => write!(f, "invalid css: {d}"),
        }
    }
}

impl std::error::Error for ThemeError {}

/// Color palette tokens consumed by the renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    /// Bar background.
    pub bg: String,
    /// Default foreground/text.
    pub fg: String,
    /// Accent color (active workspace, highlights).
    pub accent: String,
    /// Urgent/error color.
    pub urgent: String,
    /// Active workspace background.
    pub ws_active_bg: String,
    /// Active workspace text.
    pub ws_active_fg: String,
    /// Inactive workspace background.
    pub ws_inactive_bg: String,
    /// Inactive workspace text.
    pub ws_inactive_fg: String,
    /// Battery/low-power warning.
    pub warning: String,
    /// Transparent overlay/padding color.
    pub overlay: String,
}

impl Palette {
    /// Validate all color tokens.
    pub fn validate(&self) -> Result<(), ThemeError> {
        for (name, v) in [
            ("bg", &self.bg),
            ("fg", &self.fg),
            ("accent", &self.accent),
            ("urgent", &self.urgent),
            ("ws_active_bg", &self.ws_active_bg),
            ("ws_active_fg", &self.ws_active_fg),
            ("ws_inactive_bg", &self.ws_inactive_bg),
            ("ws_inactive_fg", &self.ws_inactive_fg),
            ("warning", &self.warning),
            ("overlay", &self.overlay),
        ] {
            if !is_color(v) {
                return Err(ThemeError::BadColor {
                    token: name.to_string(),
                    value: v.clone(),
                });
            }
        }
        Ok(())
    }
}

fn is_color(s: &str) -> bool {
    let hex = s.strip_prefix('#').unwrap_or(s);
    matches!(hex.len(), 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit())
}

/// A named theme: palette + metadata.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Theme name (kebab-case id).
    pub name: String,
    /// Human description.
    pub description: String,
    /// Base font family hint for config.
    pub font: String,
    /// The palette.
    pub palette: Palette,
}

impl Theme {
    /// Validate palette colors.
    pub fn validate(&self) -> Result<(), ThemeError> {
        self.palette.validate()
    }
}

/// Built-in SigmaOS persona themes.
pub fn builtin_themes() -> Vec<Theme> {
    vec![
        Theme {
            name: "sigmaos-dark".into(),
            description: "Default SigmaOS dark persona".into(),
            font: "monospace".into(),
            palette: Palette {
                bg: "#1a1b26".into(),
                fg: "#c0caf5".into(),
                accent: "#7aa2f7".into(),
                urgent: "#f7768e".into(),
                ws_active_bg: "#7aa2f7".into(),
                ws_active_fg: "#1a1b26".into(),
                ws_inactive_bg: "#24283b".into(),
                ws_inactive_fg: "#a9b1d6".into(),
                warning: "#e0af68".into(),
                overlay: "#ffffff14".into(),
            },
        },
        Theme {
            name: "sigmaos-light".into(),
            description: "SigmaOS light persona".into(),
            font: "monospace".into(),
            palette: Palette {
                bg: "#e6e9ef".into(),
                fg: "#343b58".into(),
                accent: "#2e7de9".into(),
                urgent: "#f52a65".into(),
                ws_active_bg: "#2e7de9".into(),
                ws_active_fg: "#ffffff".into(),
                ws_inactive_bg: "#dcdfe4".into(),
                ws_inactive_fg: "#5c6370".into(),
                warning: "#b25e09".into(),
                overlay: "#00000010".into(),
            },
        },
        Theme {
            name: "sigmaos-hc".into(),
            description: "High-contrast accessibility persona".into(),
            font: "monospace".into(),
            palette: Palette {
                bg: "#000000".into(),
                fg: "#ffffff".into(),
                accent: "#ffff00".into(),
                urgent: "#ff0000".into(),
                ws_active_bg: "#ffff00".into(),
                ws_active_fg: "#000000".into(),
                ws_inactive_bg: "#404040".into(),
                ws_inactive_fg: "#ffffff".into(),
                warning: "#ff8800".into(),
                overlay: "#ffffff33".into(),
            },
        },
    ]
}

/// Look up a builtin theme by name.
pub fn get_theme(name: &str) -> Result<Theme, ThemeError> {
    builtin_themes()
        .into_iter()
        .find(|t| t.name == name)
        .ok_or_else(|| ThemeError::UnknownTheme(name.to_string()))
}

/// Render waybar `style.css` for a theme.
pub fn render_css(theme: &Theme) -> Result<String, ThemeError> {
    theme.validate()?;
    let p = &theme.palette;
    let css = format!(
        r#"/* SigmaOS waybar theme: {name} */
* {{
  font-family: {font};
  font-size: 13px;
  border: none;
  border-radius: 0;
}}

window#waybar {{
  background-color: {bg};
  color: {fg};
}}

#workspaces {{
  background: transparent;
}}
#workspaces button {{
  padding: 0 8px;
  background: {ws_inactive_bg};
  color: {ws_inactive_fg};
}}
#workspaces button.active {{
  background: {ws_active_bg};
  color: {ws_active_fg};
}}
#workspaces button.urgent {{
  background: {urgent};
  color: {ws_active_fg};
}}

#clock,
#battery,
#network,
#pulseaudio,
#tray,
#cpu,
#memory,
#custom-media,
#temperature,
#backlight {{
  padding: 0 10px;
  background: {overlay};
}}
#battery.charging {{
  color: {accent};
}}
#battery.critical,
#battery.low {{
  color: {urgent};
}}
#network.disconnected {{
  color: {warning};
}}
#pulseaudio.muted {{
  color: {warning};
}}
#custom-media {{
  color: {accent};
}}
"#,
        name = theme.name,
        font = theme.font,
        bg = p.bg,
        fg = p.fg,
        ws_inactive_bg = p.ws_inactive_bg,
        ws_inactive_fg = p.ws_inactive_fg,
        ws_active_bg = p.ws_active_bg,
        ws_active_fg = p.ws_active_fg,
        urgent = p.urgent,
        overlay = p.overlay,
        accent = p.accent,
        warning = p.warning,
    );
    validate_css(&css)?;
    Ok(css)
}

/// Render waybar `config.jsonc` skeleton for a theme.
pub fn render_config(theme: &Theme) -> String {
    format!(
        r#"// SigmaOS waybar config — theme: {name}
// Generated by SigmaOS-waybar-themes; edit modules as needed.
{{
  "layer": "top",
  "position": "top",
  "height": 26,
  "modules-left": [
    "hyprland/workspaces",
    "custom/media",
    "group/network",
    "pulseaudio",
    "custom/temperature"
  ],
  "modules-center": [
    "clock",
    "custom/now-playing"
  ],
  "modules-right": [
    "group/cpu",
    "memory",
    "backlight",
    "battery",
    "tray",
    "clock#uptime"
  ],
  "hyprland/workspaces": {{
    "disable-scroll": false,
    "all-outputs": true,
    "persistent-workspaces": {{
      "1": ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]
    }},
    "format": "{{icon}}",
    "format-icons": {{
      "1": "1", "2": "2", "3": "3", "4": "4", "5": "5",
      "6": "6", "7": "7", "8": "8", "9": "9", "10": "10"
    }}
  }},
  "clock": {{
    "format": "{{:%Y-%m-%d %H:%M}}",
    "format-alt": "{{icon}}",
    "tooltip-format": "<tt>{{:%Y-%m-%d %H:%M:%S}}</tt>"
  }},
  "clock#uptime": {{
    "format": "up {{duration}}",
    "interval": 60,
    "tooltip": false
  }},
  "battery": {{
    "interval": 30,
    "states": {{
      "warning": 30,
      "critical": 10
    }},
    "format": "{{icon}} {{capacity}}%",
    "format-charging": "{{icon}} {{capacity}}%",
    "format-plugged": "{{icon}} {{capacity}}%"
  }},
  "network": {{
    "format-wifi": "{{essid}} {{signalStrength}}%",
    "format-ethernet": "{{ipaddr}}",
    "format-disconnected": "offline",
    "interval": 30
  }},
  "pulseaudio": {{
    "format": "{{icon}} {{volume}}%",
    "format-muted": "{{icon}}",
    "scroll-step": 5,
    "on-click": "pavucontrol"
  }},
  "group/network": {{
    "modules": ["network", "network#vpn"]
  }},
  "group/cpu": {{
    "modules": ["cpu", "cpu#freq"],
    "format": "{{icon}} {{usage}}%"
  }},
  "custom/media": {{
    "exec": "playerctl metadata --format '{{{{title}}}} - {{{{artist}}}}' 2>/dev/null || echo ''",
    "return-type": "json",
    "format": "{{output}}",
    "escape": true,
    "interval": 5
  }},
  "custom/temperature": {{
    "exec": "cat /sys/class/thermal/thermal_zone0/temp 2>/dev/null | awk '{{printf \"%.0f°C\", $1/1000}}'",
    "interval": 10,
    "return-type": "text"
  }},
  "tray": {{
    "icon-size": 16,
    "spacing": 10
  }}
}}
"#,
        name = theme.name
    )
}

/// Structural validation: balanced braces and presence of required
/// selectors.
fn validate_css(css: &str) -> Result<(), ThemeError> {
    let opens = css.matches('{').count();
    let closes = css.matches('}').count();
    if opens != closes {
        return Err(ThemeError::InvalidCss(format!(
            "unbalanced braces: {opens} open vs {closes} close"
        )));
    }
    for sel in ["window#", "#workspaces", "#clock", "#battery"] {
        if !css.contains(sel) {
            return Err(ThemeError::InvalidCss(format!("missing selector {sel}")));
        }
    }
    Ok(())
}

/// Module inventory the themes style (for docs/listing).
pub fn styled_modules() -> &'static [&'static str] {
    &[
        "workspaces",
        "clock",
        "battery",
        "network",
        "pulseaudio",
        "tray",
        "cpu",
        "memory",
        "custom-media",
        "temperature",
        "backlight",
    ]
}

/// Palette token → css variable map (for tooling consumers).
pub fn css_variables(p: &Palette) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("--waybar-bg".into(), p.bg.clone()),
        ("--waybar-fg".into(), p.fg.clone()),
        ("--waybar-accent".into(), p.accent.clone()),
        ("--waybar-urgent".into(), p.urgent.clone()),
        ("--waybar-warning".into(), p.warning.clone()),
        ("--waybar-overlay".into(), p.overlay.clone()),
        ("--ws-active-bg".into(), p.ws_active_bg.clone()),
        ("--ws-active-fg".into(), p.ws_active_fg.clone()),
        ("--ws-inactive-bg".into(), p.ws_inactive_bg.clone()),
        ("--ws-inactive-fg".into(), p.ws_inactive_fg.clone()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_validate() {
        for t in builtin_themes() {
            t.validate().unwrap();
            render_css(&t).unwrap();
        }
    }

    #[test]
    fn get_theme_and_unknown() {
        assert_eq!(get_theme("sigmaos-dark").unwrap().name, "sigmaos-dark");
        assert!(matches!(
            get_theme("nope"),
            Err(ThemeError::UnknownTheme(_))
        ));
    }

    #[test]
    fn css_contains_module_selectors() {
        let t = get_theme("sigmaos-dark").unwrap();
        let css = render_css(&t).unwrap();
        for sel in ["#workspaces", "#clock", "#battery", "#network", "#tray"] {
            assert!(css.contains(sel), "missing {sel}");
        }
        assert!(css.contains("#1a1b26")); // bg token rendered
    }

    #[test]
    fn config_mentions_theme() {
        let t = get_theme("sigmaos-light").unwrap();
        let cfg = render_config(&t);
        assert!(cfg.contains("sigmaos-light"));
        assert!(cfg.contains("hyprland/workspaces"));
        assert!(cfg.contains("battery"));
    }

    #[test]
    fn bad_color_rejected() {
        let mut t = get_theme("sigmaos-dark").unwrap();
        t.palette.bg = "red".into();
        assert!(matches!(t.validate(), Err(ThemeError::BadColor { .. })));
    }

    #[test]
    fn css_variables_map() {
        let t = get_theme("sigmaos-dark").unwrap();
        let vars = css_variables(&t.palette);
        assert_eq!(vars["--waybar-bg"], "#1a1b26");
        assert_eq!(vars.len(), 10);
    }
}
