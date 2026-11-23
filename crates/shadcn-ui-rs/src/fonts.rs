//! Geist, the typeface shadcn/ui sets (`--font-sans` / `--font-mono` in the v4 app), for
//! [`rune::AppSpec`]: `fonts: shadcn_ui_rs::fonts::GEIST, families: shadcn_ui_rs::fonts::FAMILIES`.
//! SIL Open Font License 1.1, see `assets/fonts/Geist-LICENSE.txt`.

pub const GEIST: &[&[u8]] = &[
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Geist-Bold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
];

/// The sans and mono family names in [`GEIST`].
pub const FAMILIES: (&str, &str) = ("Geist", "Geist Mono");
