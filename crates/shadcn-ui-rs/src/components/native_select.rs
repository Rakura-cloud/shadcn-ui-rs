//! shadcn/ui `NativeSelect`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/native-select.tsx`.
//!
//! The `<select>` box with its chevron, as a [`Select`] with [`Select::native`] set: its options, size and states are the
//! `Select`'s own methods, and [`Select::label`] stands for an `<optgroup>`.
//! Gap: Rune draws on a canvas and has no system popup to open, so the list is the `Select`'s, also on a phone.

use super::select::Select;

/// `NativeSelect::new("status")`: a [`Select`] with the look of a system select. Chain the `Select`'s methods on it.
pub struct NativeSelect;

impl NativeSelect {
    #[allow(clippy::new_ret_no_self)] // a native select is a `Select`, as a table cell is a `Part`
    pub fn new(key: impl Into<String>) -> Select {
        Select::new(key).native(true)
    }
}
