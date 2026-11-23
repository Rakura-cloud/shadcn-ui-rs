use super::*;

#[test]
fn every_preset_variable_parses() {
    for preset in THEMES {
        for (key, value) in preset.light.iter().chain(preset.dark) {
            if *key == "radius" {
                assert!(parse_rem(value).is_some(), "{} {key}: {value}", preset.name);
            } else {
                assert!(parse_oklch_parts(value).is_some(), "{} {key}: {value}", preset.name);
            }
        }
    }
}

#[test]
fn the_default_design_is_valid_and_so_is_every_theme_with_every_base() {
    assert!(Config::default().is_valid());
    for base in BASE_COLORS {
        for theme in themes_for(base) {
            let config = Config { base_color: base, theme: theme.name, chart_color: theme.name, ..Config::default() };
            assert!(config.is_valid(), "{base} {}", theme.name);
        }
    }
}

#[test]
fn only_the_matching_base_colour_theme_is_offered() {
    let names: Vec<_> = themes_for("zinc").map(|t| t.name).collect();
    assert!(names.contains(&"zinc") && names.contains(&"amber"));
    assert!(!names.contains(&"neutral"), "another base colour's theme: {names:?}");
}

#[test]
fn oklch_parses_with_and_without_alpha() {
    assert_eq!(parse_oklch_parts("oklch(0.205 0 0)"), Some([0.205, 0.0, 0.0, 1.0]));
    assert_eq!(parse_oklch_parts("oklch(1 0 0 / 10%)"), Some([1.0, 0.0, 0.0, 0.1]));
    assert_eq!(parse_oklch_parts("rgb(1 2 3)"), None);
}

#[test]
fn the_default_theme_is_neutral() {
    let theme = Config::default().theme(false);
    assert_eq!(theme.radius, 10.0);
    assert_eq!(theme.colors.primary, oklcha(0.205, 0.0, 0.0, 1.0));
    assert_eq!(theme.colors.chart[0], oklcha(0.87, 0.0, 0.0, 1.0));
    let dark = Config::default().theme(true);
    assert!(dark.dark);
    assert_eq!(dark.colors.border, oklcha(1.0, 0.0, 0.0, 0.1));
}

#[test]
fn an_accent_theme_replaces_the_primary_and_the_chart_colour_replaces_the_chart() {
    let config = Config { theme: "blue", chart_color: "amber", ..Config::default() };
    let blue = preset("blue").map(|p| p.light).unwrap_or(&[]);
    let primary = blue.iter().find(|(k, _)| *k == "primary").map(|(_, v)| *v).unwrap_or("");
    let [l, c, h, a] = parse_oklch_parts(primary).unwrap_or_default();
    assert_eq!(config.theme(false).colors.primary, oklcha(l, c, h, a));
    let amber = preset("amber").map(|p| p.light).unwrap_or(&[]);
    let chart1 = amber.iter().find(|(k, _)| *k == "chart-1").map(|(_, v)| *v).unwrap_or("");
    let [l, c, h, a] = parse_oklch_parts(chart1).unwrap_or_default();
    assert_eq!(config.theme(false).colors.chart[0], oklcha(l, c, h, a));
    // The base colour still gives what the accent theme does not set.
    assert_eq!(config.theme(false).colors.background, Config::default().theme(false).colors.background);
}

#[test]
fn a_bold_menu_accent_makes_the_accent_the_primary() {
    let config = Config { theme: "blue", menu_accent: MenuAccent::Bold, ..Config::default() };
    for dark in [false, true] {
        let theme = config.theme(dark);
        assert_eq!(theme.colors.accent, theme.colors.primary);
        assert_eq!(theme.colors.accent_foreground, theme.colors.primary_foreground);
    }
}

#[test]
fn the_radius_choice_wins_over_the_base_colours_own() {
    assert_eq!(Config::default().radius_px(), 10.0);
    assert_eq!(Config { radius: "none", ..Config::default() }.radius_px(), 0.0);
    assert_eq!(Config { radius: "large", ..Config::default() }.radius_px(), 14.0);
}

#[test]
fn the_source_names_both_appearances_and_every_token() {
    let source = Config { theme: "blue", ..Config::default() }.rust_source();
    assert!(source.contains("pub fn light() -> Theme") && source.contains("pub fn dark() -> Theme"));
    assert!(source.contains("border: oklcha(1.0, 0.0, 0.0, 0.1)"), "the dark border keeps its alpha");
    assert!(source.contains("chart: ["), "{source}");
    assert!(source.contains("sidebar_ring:"));
    assert!(source.contains("..Theme::dark().colors"));
}

#[test]
fn a_design_round_trips_through_its_code() {
    let designs = [
        Config::default(),
        Config { base_color: "zinc", theme: "blue", chart_color: "amber", radius: "large", menu_accent: MenuAccent::Bold },
        Config { base_color: "taupe", theme: "yellow", chart_color: "taupe", radius: "none", menu_accent: MenuAccent::Subtle },
    ];
    for design in designs {
        let code = design.code();
        assert!(code.len() <= 4, "{code}");
        assert_eq!(Config::from_code(&code), Some(design));
    }
}

#[test]
fn every_valid_design_round_trips() {
    for base in BASE_COLORS {
        for theme in themes_for(base) {
            for chart in themes_for(base) {
                let design = Config {
                    base_color: base,
                    theme: theme.name,
                    chart_color: chart.name,
                    radius: "medium",
                    menu_accent: MenuAccent::Bold,
                };
                assert_eq!(Config::from_code(&design.code()), Some(design.clone()), "{design:?}");
            }
        }
    }
}

#[test]
fn a_code_that_names_no_design_is_refused() {
    assert_eq!(Config::from_code(""), None);
    assert_eq!(Config::from_code("not a code"), None);
    assert_eq!(Config::from_code("zzzzzz"), None, "past the end of the lists");
}
