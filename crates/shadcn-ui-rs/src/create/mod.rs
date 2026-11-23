//! The model behind ui.shadcn.com/create: pick a base colour, an accent theme, chart colours, a radius
//! and a menu accent, get a [`Theme`] for both appearances, and the Rust source of that theme to paste
//! into a project.
//!
//! The merging follows `buildRegistryTheme` in `ref/ui/apps/v4/registry/config.ts` exactly: the base
//! colour's variables first, the accent theme's over them, the chart colour theme's `chart-1` to
//! `chart-5` over those, `accent` made the `primary` pair when the menu accent is bold, and the radius
//! last. The data is `presets.rs`, generated from the registry by `cargo xtask gen-presets`.
//!
//! ```
//! use shadcn_ui_rs::create::Config;
//! let config = Config { theme: "blue", ..Config::default() };
//! let dark = config.theme(true);          // a Theme, ready to build components with
//! let source = config.rust_source();      // a `theme.rs` for your project
//! assert!(source.contains("pub fn light() -> Theme"));
//! ```

mod presets;
mod source;

pub use presets::{BASE_COLORS, Preset, THEMES};
pub use source::rust_source;

use rune::{Color, oklcha};

use crate::{Colors, Theme};

/// A radius choice of the create page: its name, its label and its value in rem (`None`: the base's own).
pub const RADII: [(&str, &str, Option<f32>); 5] = [
    ("default", "Default", None),
    ("none", "None", Some(0.0)),
    ("small", "Small", Some(0.45)),
    ("medium", "Medium", Some(0.625)),
    ("large", "Large", Some(0.875)),
];

/// `--radius` in CSS px per rem.
const PX_PER_REM: f32 = 16.0;

/// How the menus and the accent colour look: `Subtle` keeps the theme's accent, `Bold` makes it the primary colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuAccent {
    #[default]
    Subtle,
    Bold,
}

/// One design: names from [`BASE_COLORS`] and [`THEMES`], and a radius name from [`RADII`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub base_color: &'static str,
    pub theme: &'static str,
    pub chart_color: &'static str,
    pub radius: &'static str,
    pub menu_accent: MenuAccent,
}

impl Default for Config {
    /// The create page's own default: neutral, with no accent.
    fn default() -> Self {
        Config { base_color: "neutral", theme: "neutral", chart_color: "neutral", radius: "default", menu_accent: MenuAccent::Subtle }
    }
}

/// The preset named `name`.
pub fn preset(name: &str) -> Option<&'static Preset> {
    THEMES.iter().find(|p| p.name == name)
}

/// The themes that can go with `base_color` (`getThemesForBaseColor`): the base colour's own and every accent theme.
pub fn themes_for(base_color: &str) -> impl Iterator<Item = &'static Preset> + '_ {
    THEMES.iter().filter(move |t| t.name == base_color || !BASE_COLORS.contains(&t.name))
}

impl Config {
    /// Whether every name is known and the theme and chart colour go with the base colour.
    pub fn is_valid(&self) -> bool {
        BASE_COLORS.contains(&self.base_color)
            && themes_for(self.base_color).any(|t| t.name == self.theme)
            && themes_for(self.base_color).any(|t| t.name == self.chart_color)
            && RADII.iter().any(|r| r.0 == self.radius)
    }

    /// The merged CSS variables of one appearance, in the order they are first set.
    pub fn vars(&self, dark: bool) -> Vec<(&'static str, String)> {
        let pick = |name: &str| preset(name).map(|p| if dark { p.dark } else { p.light }).unwrap_or(&[]);
        let mut vars: Vec<(&'static str, String)> = Vec::new();
        for (k, v) in pick(self.base_color).iter().chain(pick(self.theme)) {
            put(&mut vars, k, v.to_string());
        }
        for (k, v) in pick(self.chart_color).iter().filter(|(k, _)| k.starts_with("chart-")) {
            put(&mut vars, k, v.to_string());
        }
        if self.menu_accent == MenuAccent::Bold {
            for (to, from) in [("accent", "primary"), ("accent-foreground", "primary-foreground")] {
                if let Some(v) = pick_var(&vars, from) {
                    put(&mut vars, to, v);
                }
            }
        }
        vars
    }

    /// `--radius` in points: the radius choice's, else the base colour's (the `radius` variable, light only).
    pub fn radius_px(&self) -> f32 {
        let chosen = RADII.iter().find(|r| r.0 == self.radius).and_then(|r| r.2);
        let own = pick_var(&self.vars(false), "radius").and_then(|v| parse_rem(&v));
        chosen.or(own).map_or(10.0, |rem| rem * PX_PER_REM)
    }

    /// The [`Theme`] of this design in one appearance.
    pub fn theme(&self, dark: bool) -> Theme {
        let mut theme = if dark { Theme::dark() } else { Theme::light() };
        theme.radius = self.radius_px();
        for (key, value) in self.vars(dark) {
            let Some(color) = parse_oklch(&value) else { continue };
            set_token(&mut theme.colors, key, color);
        }
        theme
    }

    /// A short code for this design (base 36, for a button and a message): the position of each choice in its list.
    /// It is only as stable as the lists, which follow the registry, so keep a copy of the exported file for a design you care about.
    pub fn code(&self) -> String {
        let index = |names: &[&str], name: &str| names.iter().position(|n| *n == name).unwrap_or(0);
        let themes: Vec<&str> = THEMES.iter().map(|t| t.name).collect();
        let base = index(BASE_COLORS, self.base_color);
        let theme = index(&themes, self.theme);
        let chart = index(&themes, self.chart_color);
        let radius = index(&RADII.map(|r| r.0), self.radius);
        let accent = usize::from(self.menu_accent == MenuAccent::Bold);
        let n = (((base * THEMES.len() + theme) * THEMES.len() + chart) * RADII.len() + radius) * 2 + accent;
        to_base36(n)
    }

    /// The design a [`Config::code`] names, if it names one that is valid.
    pub fn from_code(code: &str) -> Option<Config> {
        let mut n = usize::from_str_radix(code.trim(), 36).ok()?;
        let accent = n % 2;
        n /= 2;
        let radius = n % RADII.len();
        n /= RADII.len();
        let chart = n % THEMES.len();
        n /= THEMES.len();
        let theme = n % THEMES.len();
        n /= THEMES.len();
        let config = Config {
            base_color: BASE_COLORS.get(n)?,
            theme: THEMES[theme].name,
            chart_color: THEMES[chart].name,
            radius: RADII[radius].0,
            menu_accent: if accent == 1 { MenuAccent::Bold } else { MenuAccent::Subtle },
        };
        config.is_valid().then_some(config)
    }

    /// The Rust source of this design: a `theme.rs` with `light()` and `dark()` (see [`rust_source`]).
    pub fn rust_source(&self) -> String {
        rust_source(self)
    }
}

fn to_base36(mut n: usize) -> String {
    let mut digits = Vec::new();
    while n > 0 || digits.is_empty() {
        digits.push(char::from_digit((n % 36) as u32, 36).unwrap_or('0'));
        n /= 36;
    }
    digits.iter().rev().collect()
}

fn pick_var(vars: &[(&'static str, String)], key: &str) -> Option<String> {
    vars.iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())
}

/// Sets `key` to `value`, keeping the place it first had.
fn put(vars: &mut Vec<(&'static str, String)>, key: &'static str, value: String) {
    match vars.iter_mut().find(|(k, _)| *k == key) {
        Some(slot) => slot.1 = value,
        None => vars.push((key, value)),
    }
}

/// `0.625rem` as 0.625.
pub(crate) fn parse_rem(value: &str) -> Option<f32> {
    value.strip_suffix("rem")?.trim().parse().ok()
}

/// `oklch(0.205 0 0)` and `oklch(1 0 0 / 10%)` as lightness, chroma, hue and alpha.
pub(crate) fn parse_oklch_parts(value: &str) -> Option<[f32; 4]> {
    let inner = value.trim().strip_prefix("oklch(")?.strip_suffix(')')?;
    let (colour, alpha) = match inner.split_once('/') {
        Some((c, a)) => {
            (c, a.trim().strip_suffix('%').map(|p| p.parse::<f32>().map(|p| p / 100.0)).unwrap_or_else(|| a.trim().parse::<f32>()).ok()?)
        }
        None => (inner, 1.0),
    };
    let mut parts = colour.split_whitespace().map(|p| p.parse::<f32>());
    let (l, c, h) = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    parts.next().is_none().then_some([l, c, h, alpha])
}

/// One token of preset `name` in one appearance as a colour (`"primary"`, `"muted-foreground"`, `"chart-1"`), for a swatch.
pub fn color_of(name: &str, dark: bool, token: &str) -> Option<Color> {
    let preset = preset(name)?;
    let vars = if dark { preset.dark } else { preset.light };
    vars.iter().find(|(k, _)| *k == token).and_then(|(_, v)| parse_oklch(v))
}

fn parse_oklch(value: &str) -> Option<Color> {
    let [l, c, h, a] = parse_oklch_parts(value)?;
    Some(oklcha(l, c, h, a))
}

/// Writes `color` into the field of `colors` the CSS variable `key` names; other variables (`radius`) are skipped.
fn set_token(colors: &mut Colors, key: &str, color: Color) {
    let chart = key.strip_prefix("chart-").and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=5).contains(n));
    if let Some(n) = chart {
        colors.chart[n - 1] = color;
        return;
    }
    let slot = match key {
        "background" => &mut colors.background,
        "foreground" => &mut colors.foreground,
        "card" => &mut colors.card,
        "card-foreground" => &mut colors.card_foreground,
        "popover" => &mut colors.popover,
        "popover-foreground" => &mut colors.popover_foreground,
        "primary" => &mut colors.primary,
        "primary-foreground" => &mut colors.primary_foreground,
        "secondary" => &mut colors.secondary,
        "secondary-foreground" => &mut colors.secondary_foreground,
        "muted" => &mut colors.muted,
        "muted-foreground" => &mut colors.muted_foreground,
        "accent" => &mut colors.accent,
        "accent-foreground" => &mut colors.accent_foreground,
        "destructive" => &mut colors.destructive,
        "border" => &mut colors.border,
        "input" => &mut colors.input,
        "ring" => &mut colors.ring,
        "sidebar" => &mut colors.sidebar,
        "sidebar-foreground" => &mut colors.sidebar_foreground,
        "sidebar-primary" => &mut colors.sidebar_primary,
        "sidebar-primary-foreground" => &mut colors.sidebar_primary_foreground,
        "sidebar-accent" => &mut colors.sidebar_accent,
        "sidebar-accent-foreground" => &mut colors.sidebar_accent_foreground,
        "sidebar-border" => &mut colors.sidebar_border,
        "sidebar-ring" => &mut colors.sidebar_ring,
        _ => return,
    };
    *slot = color;
}

#[cfg(test)]
mod tests;
