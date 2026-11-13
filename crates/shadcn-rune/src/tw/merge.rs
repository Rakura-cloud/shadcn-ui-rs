//! tailwind-merge-lite: drop a class when a later class in the same variant context writes the
//! same property group, as `cn()` does on the web.
//!
//! This runs on the class *string* before [`Style::parse`](super::Style::parse), which also
//! applies last-wins field by field. Merging keeps component class strings readable (the
//! consumer's `px-2` replaces the default's `px-4` instead of both being passed to the parser)
//! and makes the conflict rules testable on their own.
//!
//! ```ignore
//! assert_eq!(merge_classes(["px-4 py-2", "px-2"]), "py-2 px-2");
//! ```

/// Merge class lists left to right. Earlier tokens in a conflicting group are dropped; unknown
/// classes are always kept so the parser can warn about them.
pub fn merge_classes<'a>(class_lists: impl IntoIterator<Item = &'a str>) -> String {
    // (variant prefix, group, class). A class with no known group never conflicts.
    let mut kept: Vec<(&str, Option<&'static str>, &str)> = Vec::new();
    for list in class_lists {
        for class in list.split_whitespace() {
            let (variants, utility) = split_variants(class);
            let group = property(utility);
            if let Some(group) = group {
                let overridden = conflicts(group);
                kept.retain(|(v, g, _)| !(*v == variants && g.is_some_and(|g| overridden.contains(&g))));
            }
            kept.push((variants, group, class));
        }
    }
    let mut out = String::new();
    for (_, _, class) in kept {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(class);
    }
    out
}

/// The property a utility writes, or `None` when the subset doesn't know it.
fn property(utility: &str) -> Option<&'static str> {
    match utility {
        "flex" | "inline-flex" | "block" | "inline-block" | "grid" | "inline" | "hidden" => {
            return Some("display");
        }
        "flex-row" | "flex-col" => return Some("flex-direction"),
        "shrink" | "shrink-0" | "grow" | "grow-0" => return Some("flex"),
        "aspect-square" | "aspect-video" => return Some("aspect"),
        "border" => return Some("border-width"),
        "rounded" => return Some("radius"),
        "ring" => return Some("ring-width"),
        "shadow" => return Some("shadow"),
        "truncate" | "whitespace-nowrap" | "outline-none" => return None,
        _ => {}
    }
    if utility.starts_with("items-") {
        return Some("items");
    }
    if utility.starts_with("justify-") {
        return Some("justify");
    }
    if utility.starts_with("gap-") {
        return Some("gap");
    }
    if let Some(group) = spacing_group(utility) {
        return Some(group);
    }
    for (prefix, group) in [
        ("min-w-", "min-w"),
        ("max-w-", "max-w"),
        ("min-h-", "min-h"),
        ("max-h-", "max-h"),
        ("size-", "size"),
        ("w-", "w"),
        ("h-", "h"),
    ] {
        if utility.starts_with(prefix) {
            return Some(group);
        }
    }
    if utility.starts_with("rounded") {
        return Some("radius");
    }
    if let Some(v) = utility.strip_prefix("border-") {
        if is_width(v) {
            return Some("border-width");
        }
        return Some("border-color");
    }
    if utility.starts_with("bg-") {
        return Some("background");
    }
    if let Some(v) = utility.strip_prefix("font-") {
        return Some(if matches!(
            v,
            "thin" | "extralight" | "light" | "normal" | "medium" | "semibold" | "bold" | "extrabold" | "black"
        ) {
            "font-weight"
        } else {
            "font-family"
        });
    }
    if utility.starts_with("leading-") {
        return Some("leading");
    }
    if utility.starts_with("tracking-") {
        return Some("tracking");
    }
    if let Some(v) = utility.strip_prefix("text-") {
        // `text-sm/relaxed` is a size with its line height.
        let size = v.split_once('/').map_or(v, |(size, _)| size);
        return Some(if is_text_size(size) || is_length(v) {
            "text-size"
        } else if matches!(v, "left" | "center" | "right" | "justify" | "start" | "end") {
            "text-align"
        } else if matches!(v, "balance" | "pretty" | "wrap" | "nowrap") {
            "text-wrap"
        } else {
            "text-color"
        });
    }
    if utility.starts_with("shadow-") {
        return Some("shadow");
    }
    if utility.starts_with("opacity-") {
        return Some("opacity");
    }
    if let Some(v) = utility.strip_prefix("ring-") {
        return Some(if is_width(v) { "ring-width" } else { "ring-color" });
    }
    None
}

fn spacing_group(utility: &str) -> Option<&'static str> {
    for (prefix, group) in [
        ("p-", "p"),
        ("px-", "px"),
        ("py-", "py"),
        ("pt-", "pt"),
        ("pr-", "pr"),
        ("pb-", "pb"),
        ("pl-", "pl"),
        ("m-", "m"),
        ("mx-", "mx"),
        ("my-", "my"),
        ("mt-", "mt"),
        ("mr-", "mr"),
        ("mb-", "mb"),
        ("ml-", "ml"),
    ] {
        if utility.starts_with(prefix) {
            return Some(group);
        }
    }
    // Negative margins (`-mt-2`) share their positive counterpart's group.
    utility
        .strip_prefix('-')
        .and_then(|rest| spacing_group(rest))
}

/// Groups a later class in `group` replaces. Padding and margin follow CSS's cascade:
/// `p-4 px-2` keeps both, `px-2 p-4` leaves only `p-4`.
fn conflicts(group: &str) -> &'static [&'static str] {
    match group {
        "p" => &["p", "px", "py", "pt", "pr", "pb", "pl"],
        "px" => &["px", "pr", "pl"],
        "py" => &["py", "pt", "pb"],
        "m" => &["m", "mx", "my", "mt", "mr", "mb", "ml"],
        "mx" => &["mx", "mr", "ml"],
        "my" => &["my", "mt", "mb"],
        "size" => &["size", "w", "h"],
        "display" => &["display"],
        "flex-direction" => &["flex-direction"],
        "flex" => &["flex"],
        "items" => &["items"],
        "justify" => &["justify"],
        "gap" => &["gap"],
        "min-w" => &["min-w"],
        "max-w" => &["max-w"],
        "min-h" => &["min-h"],
        "max-h" => &["max-h"],
        "w" => &["w"],
        "h" => &["h"],
        "radius" => &["radius"],
        "border-width" => &["border-width", "border-x", "border-y", "border-t", "border-r", "border-b", "border-l"],
        "border-color" => &["border-color"],
        "background" => &["background"],
        "font-weight" => &["font-weight"],
        "font-family" => &["font-family"],
        "text-size" => &["text-size"],
        "text-color" => &["text-color"],
        "text-align" => &["text-align"],
        "text-wrap" => &["text-wrap"],
        "leading" => &["leading"],
        "tracking" => &["tracking"],
        "shadow" => &["shadow"],
        "opacity" => &["opacity"],
        "ring-width" => &["ring-width"],
        "ring-color" => &["ring-color"],
        _ => &[],
    }
}

fn is_width(spec: &str) -> bool {
    matches!(spec, "0" | "1" | "2" | "4" | "8") || is_length(spec)
}

/// A `[12px]` arbitrary length (as opposed to a `[#fff]` arbitrary colour).
fn is_length(spec: &str) -> bool {
    let Some(inner) = spec.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else { return false };
    inner.trim().chars().next().is_some_and(|c| c.is_ascii_digit() || c == '.')
}

fn is_text_size(name: &str) -> bool {
    matches!(name, "xs" | "sm" | "base" | "lg" | "xl" | "2xl" | "3xl" | "4xl")
}

/// The variant prefix (`hover:dark`) and the utility, splitting only on top-level colons.
fn split_variants(class: &str) -> (&str, &str) {
    let mut depth = 0i32;
    let mut split = 0;
    for (i, ch) in class.char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => depth -= 1,
            ':' if depth == 0 => split = i + 1,
            _ => {}
        }
    }
    class.split_at(split)
}
