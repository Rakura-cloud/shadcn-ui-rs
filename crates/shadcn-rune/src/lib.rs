//! shadcn/ui components for Rune.
//!
//! Every component lives in its own file here and is re-exported below; adding one means adding
//! the file, one line in [`components`], and a gallery scene.

pub mod components;
pub mod fonts;
pub mod icons;
pub mod motion;
pub mod theme;
pub mod tw;

pub use theme::Colors;
pub use theme::Theme;
pub use tw::Style;
