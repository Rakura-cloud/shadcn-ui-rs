//! The shapes `pages.rs` (generated from `docs/`) is made of.

use rune::El;
use shadcn_ui_rs::{Theme, components::Menu};

use crate::State;

/// `(start, end, kind)` byte ranges of a paragraph; kind 0 is inline code.
pub type Spans = &'static [(u32, u32, u8)];

pub enum Block {
    Lead(&'static str, Spans),
    P(&'static str, Spans),
    H2(&'static str),
    H3(&'static str),
    Code(&'static str),
    /// A snippet that builds a live element (`None` when it builds something that isn't one).
    Example(&'static str, fn(&Theme, &mut Vec<El>, &State) -> Option<El>),
    Table(&'static [&'static str], &'static [&'static [&'static str]]),
}

pub struct Page {
    pub slug: &'static str,
    pub title: &'static str,
    /// The sidebar group the generated page belongs to ("Get started", "Components").
    pub group: &'static str,
    pub blocks: &'static [Block],
}

/// What a docs snippet evaluates to: an element is shown live, anything else only as code.
pub trait Preview {
    fn preview(self) -> Option<El>;
}

impl Preview for El {
    fn preview(self) -> Option<El> {
        Some(self)
    }
}

impl Preview for () {
    fn preview(self) -> Option<El> {
        None
    }
}

impl Preview for Menu {
    fn preview(self) -> Option<El> {
        None
    }
}

impl Preview for Theme {
    fn preview(self) -> Option<El> {
        None
    }
}
