//! shadcn/ui components for Rune.
//!
//! Every component lives in its own file in [`components`], registered there with a `pub mod` and
//! its `pub use` lines. `CONTRIBUTING.md` at the repo root lists the rest of adding one.

// A failing unwrap is the failure in a test.
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod components;
pub mod create;
pub mod fonts;
pub mod icons;
pub mod motion;
pub mod theme;
pub mod tw;

pub use theme::Colors;
pub use theme::Theme;
pub use tw::Style;
