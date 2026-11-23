//! The Rust source of a [`Config`](super::Config): a `theme.rs` a project can drop in.

use super::{Config, MenuAccent, parse_oklch_parts};

/// The CSS variables written as fields of `Colors`, in the order the file lists them. `chart-1` to
/// `chart-5` go into the `chart` array after these.
const FIELDS: [(&str, &str); 26] = [
    ("background", "background"),
    ("foreground", "foreground"),
    ("card", "card"),
    ("card-foreground", "card_foreground"),
    ("popover", "popover"),
    ("popover-foreground", "popover_foreground"),
    ("primary", "primary"),
    ("primary-foreground", "primary_foreground"),
    ("secondary", "secondary"),
    ("secondary-foreground", "secondary_foreground"),
    ("muted", "muted"),
    ("muted-foreground", "muted_foreground"),
    ("accent", "accent"),
    ("accent-foreground", "accent_foreground"),
    ("destructive", "destructive"),
    ("border", "border"),
    ("input", "input"),
    ("ring", "ring"),
    ("sidebar", "sidebar"),
    ("sidebar-foreground", "sidebar_foreground"),
    ("sidebar-primary", "sidebar_primary"),
    ("sidebar-primary-foreground", "sidebar_primary_foreground"),
    ("sidebar-accent", "sidebar_accent"),
    ("sidebar-accent-foreground", "sidebar_accent_foreground"),
    ("sidebar-border", "sidebar_border"),
    ("sidebar-ring", "sidebar_ring"),
];

/// `oklch(0.205 0 0)` as the call that builds it: `oklch(0.205, 0.0, 0.0)`, or `oklcha(..)` with an alpha.
fn call(value: &str) -> Option<String> {
    let [l, c, h, a] = parse_oklch_parts(value)?;
    Some(if a < 1.0 { format!("oklcha({l:?}, {c:?}, {h:?}, {a:?})") } else { format!("oklch({l:?}, {c:?}, {h:?})") })
}

fn appearance(config: &Config, dark: bool) -> String {
    let (name, base) = if dark { ("dark", "Theme::dark()") } else { ("light", "Theme::light()") };
    let vars = config.vars(dark);
    let get = |key: &str| vars.iter().find(|(k, _)| *k == key).and_then(|(_, v)| call(v));
    let mut fields = String::new();
    for (var, field) in FIELDS {
        if let Some(c) = get(var) {
            fields += &format!("            {field}: {c},\n");
        }
    }
    let chart: Vec<Option<String>> = (1..=5).map(|n| get(&format!("chart-{n}"))).collect();
    if chart.iter().all(Option::is_some) {
        let list = chart.into_iter().flatten().collect::<Vec<_>>().join(", ");
        fields += &format!("            chart: [{list}],\n");
    }
    format!(
        "/// The {name} appearance.\npub fn {name}() -> Theme {{\n    Theme {{\n        colors: Colors {{\n{fields}            ..{base}.colors\n        }},\n        radius: {:?},\n        ..{base}\n    }}\n}}\n",
        config.radius_px()
    )
}

/// A `theme.rs` for `config`: `light()` and `dark()`, each a [`Theme`](crate::Theme) written out token by token.
pub fn rust_source(config: &Config) -> String {
    let accent = match config.menu_accent {
        MenuAccent::Subtle => "subtle",
        MenuAccent::Bold => "bold",
    };
    format!(
        "//! A shadcn-ui-rs theme from the create page: base color {}, theme {}, chart color {}, radius {}, menu accent {accent}.\n\
         //!\n\
         //! ```ignore\n\
         //! let theme = if dark {{ theme::dark() }} else {{ theme::light() }};\n\
         //! ```\n\
         \n\
         #![cfg_attr(rustfmt, rustfmt::skip)]\n\
         \n\
         use rune::{{oklch, oklcha}};\n\
         use shadcn_ui_rs::{{Colors, Theme}};\n\
         \n\
         {}\n\
         {}",
        config.base_color,
        config.theme,
        config.chart_color,
        config.radius,
        appearance(config, false),
        appearance(config, true),
    )
}
