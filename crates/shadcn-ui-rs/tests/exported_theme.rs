//! The Rust the create page exports must build and mean what the design says.
//!
//! Each sample in `tests/exported/` is a real export. It is compiled here as a module (so a file that
//! does not build fails this test), its `light()` and `dark()` are compared with the same design built
//! in memory, and the file is compared with what the generator writes today. Refresh the files after
//! changing the generator with `BLESS=1 cargo test -p shadcn-ui-rs --test exported_theme`.

use shadcn_ui_rs::create::{Config, MenuAccent};

#[path = "exported/neutral.rs"]
mod neutral;
#[path = "exported/olive_rose_square.rs"]
mod olive_rose_square;
#[path = "exported/zinc_blue_bold.rs"]
mod zinc_blue_bold;

fn samples() -> [(&'static str, Config); 3] {
    [
        ("neutral", Config::default()),
        (
            "zinc_blue_bold",
            Config { base_color: "zinc", theme: "blue", chart_color: "amber", radius: "large", menu_accent: MenuAccent::Bold },
        ),
        (
            "olive_rose_square",
            Config { base_color: "olive", theme: "rose", chart_color: "rose", radius: "none", menu_accent: MenuAccent::Subtle },
        ),
    ]
}

#[test]
fn the_exported_files_are_what_the_generator_writes() {
    for (name, config) in samples() {
        let path = format!("{}/tests/exported/{name}.rs", env!("CARGO_MANIFEST_DIR"));
        let fresh = config.rust_source();
        if std::env::var_os("BLESS").is_some() {
            assert!(std::fs::write(&path, &fresh).is_ok(), "write {path}");
        }
        let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(on_disk, fresh, "{path} is stale: BLESS=1 cargo test -p shadcn-ui-rs --test exported_theme");
    }
}

#[test]
fn the_exported_themes_equal_the_designs_they_came_from() {
    let built = [
        (neutral::light(), neutral::dark()),
        (zinc_blue_bold::light(), zinc_blue_bold::dark()),
        (olive_rose_square::light(), olive_rose_square::dark()),
    ];
    for ((name, config), (light, dark)) in samples().into_iter().zip(built) {
        assert_eq!(light, config.theme(false), "{name} light");
        assert_eq!(dark, config.theme(true), "{name} dark");
        assert!(!light.dark && dark.dark, "{name}");
    }
}

#[test]
fn components_build_with_an_exported_theme() {
    use shadcn_ui_rs::components::{Button, Card, CardContent, CardHeader, CardTitle, Chart, ChartKind, ChartSeries, Variant};
    for theme in [zinc_blue_bold::light(), zinc_blue_bold::dark(), olive_rose_square::light(), neutral::dark()] {
        let _ = Button::new("Save").variant(Variant::Default).build(&theme);
        let _ = Card::new()
            .child(CardHeader::new().child(CardTitle::new("Title").build(&theme)).build(&theme))
            .child(CardContent::new().build(&theme))
            .build(&theme);
        let series = (0..3).map(|i| ChartSeries::new(format!("s{i}"), theme.colors.chart[i])).collect();
        let _ = Chart::new(ChartKind::Bar, series, vec![("Jan".to_string(), vec![1.0, 2.0, 3.0])]).size(200.0, 120.0).build(&theme);
    }
}
