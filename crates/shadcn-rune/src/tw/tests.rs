use super::merge_classes;
use super::*;

fn light() -> Theme {
    Theme::light()
}

fn dark() -> Theme {
    Theme::dark()
}

// ---- Parser -------------------------------------------------------------------------------

#[test]
fn spacing_scale_is_four_points_per_unit() {
    let s = Style::parse("p-4 px-2 py-1.5 pt-[7px] pl-px", &light());
    assert_eq!(s.padding, [Some(7.0), Some(8.0), Some(6.0), Some(1.0)]);
}

#[test]
fn later_classes_win_per_group() {
    let theme = light();
    let s = Style::parse("px-4 pl-2 gap-2 gap-4 rounded-lg rounded-full", &theme);
    assert_eq!(s.padding[1], Some(16.0));
    assert_eq!(s.padding[3], Some(8.0));
    assert_eq!(s.gap, Some(16.0));
    assert_eq!(s.radius, Some(9999.0));
}

#[test]
fn background_merge_is_last_wins() {
    let s = Style::parse("w-full bg-red-500 bg-primary", &light());
    assert_eq!(s.width, Some(Length::Full));
    assert_eq!(s.background, Some(light().colors.primary));
    let red = Style::parse("bg-primary bg-red-500", &light());
    assert_eq!(red.background, Some(rune::oklch(0.637, 0.237, 25.331)));
}

#[test]
fn theme_tokens_and_opacity() {
    let t = dark();
    let s = Style::parse("bg-destructive/60 bg-background text-primary-foreground", &t);
    // Later `bg-background` wins; destructive's dark alpha was parsed too.
    assert_eq!(s.background, Some(t.colors.background));
    assert_eq!(s.text_color, Some(t.colors.primary_foreground));
    let s = Style::parse("bg-input/50", &t);
    let c = s.background.unwrap();
    assert!((c.a - 0.075).abs() < 1e-6, "{c:?}");
}

#[test]
fn dark_variant_only_applies_in_dark() {
    let classes = "bg-white dark:bg-black";
    assert_eq!(Style::parse(classes, &light()).background, Some(Color::WHITE));
    assert_eq!(Style::parse(classes, &dark()).background, Some(Color::BLACK));
}

#[test]
fn text_size_weight_and_color() {
    let s = Style::parse("text-sm font-medium text-primary-foreground", &light());
    assert_eq!(s.font_size, Some(14.0));
    assert_eq!(s.line_height, Some(20.0));
    assert_eq!(s.font_weight, Some(500.0));
    assert_eq!(s.text_color, Some(light().colors.primary_foreground));
    let t = s.text_style();
    assert_eq!((t.size, t.weight, t.line_height), (14.0, 500.0, 20.0));
}

#[test]
fn text_size_and_text_color_do_not_collide() {
    let s = Style::parse("text-xs text-white", &light());
    assert_eq!(s.font_size, Some(12.0));
    assert_eq!(s.line_height, Some(16.0));
    assert_eq!(s.text_color, Some(Color::WHITE));
}

#[test]
fn hover_and_focus_classes_are_collected() {
    let t = light();
    let s = Style::parse(
        "hover:bg-primary/90 hover:text-accent-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50",
        &t,
    );
    assert_eq!(s.hover.background, Some(t.colors.primary.alpha(0.9)));
    assert_eq!(s.hover.foreground, Some(t.colors.accent_foreground));
    assert_eq!(s.focus.ring_width, Some(3.0));
    assert_eq!(s.focus.ring_color, Some(t.colors.ring.alpha(0.5)));
}

#[test]
fn focus_ring_colour_uses_the_theme() {
    let s = Style::parse("focus-visible:ring-destructive/20", &light());
    assert_eq!(s.focus.ring_color, Some(light().colors.destructive.alpha(0.2)));
}

#[test]
fn disabled_variant_sets_opacity_without_disabling_by_itself() {
    let s = Style::parse("disabled:pointer-events-none disabled:opacity-50", &light());
    assert_eq!(s.disabled_opacity, Some(0.5));
    assert_eq!(s.opacity, None);
}

#[test]
fn svg_variants() {
    let s = Style::parse("px-4 has-[>svg]:px-3 [&_svg:not([class*='size-'])]:size-4", &light());
    assert_eq!(s.padding[1], Some(16.0));
    assert_eq!(s.has_svg_padding, Some(12.0));
    assert_eq!(s.icon_size, Some(16.0));
}

#[test]
fn arbitrary_lengths_and_radii() {
    let s = Style::parse("w-[120px] h-[2rem] rounded-[5px] gap-[6px]", &light());
    assert_eq!(s.width, Some(Length::Px(120.0)));
    assert_eq!(s.height, Some(Length::Px(32.0)));
    assert_eq!(s.radius, Some(5.0));
    assert_eq!(s.gap, Some(6.0));
}

#[test]
fn size_and_fractions() {
    let s = Style::parse("size-9 w-1/2", &light());
    assert_eq!(s.width, Some(Length::Fraction(0.5)));
    assert_eq!(s.height, Some(Length::Px(36.0)));
}

#[test]
fn percent_in_brackets_is_a_fraction() {
    let s = Style::parse("w-[60%] h-[24px]", &light());
    assert_eq!(s.width, Some(Length::Fraction(0.6)));
    assert_eq!(s.height, Some(Length::Px(24.0)));
}

#[test]
fn layout_and_alignment() {
    let s = Style::parse("inline-flex flex-col items-center justify-between", &light());
    assert_eq!(s.display, Display::InlineFlex);
    assert_eq!(s.flow, Flow::Column);
    assert_eq!(s.items, Some(Items::Center));
    assert_eq!(s.justify, Some(Justify::Between));
}

#[test]
fn unknowns_do_not_panic_and_keep_the_rest() {
    let s = Style::parse("not-a-tailwind-class w-4 some-[weird]:thing", &light());
    assert_eq!(s.width, Some(Length::Px(16.0)));
}

#[test]
fn unknown_data_variants_drop_the_class() {
    // A selector/data modifier this subset does not implement drops the whole class.
    let s = Style::parse("group-data-[disabled=true]:opacity-50 w-4", &light());
    assert_eq!(s.opacity, None);
    assert_eq!(s.width, Some(Length::Px(16.0)));
}

#[test]
fn data_state_variants_resolve_for_the_drawn_state() {
    use super::with_state;
    let classes = "data-[state=checked]:bg-primary bg-input dark:data-[state=checked]:bg-primary data-[state=unchecked]:border-input";
    assert_eq!(with_state(classes, "checked"), "bg-input bg-primary dark:bg-primary");
    assert_eq!(with_state(classes, "unchecked"), "bg-input border-input");
    // The keyed class beats a plain one whatever the order, as an attribute selector does in CSS.
    let s = Style::parse(&with_state("data-[state=on]:bg-accent bg-background", "on"), &light());
    assert_eq!(s.background, Some(light().colors.accent));
    // Unresolved, the parser drops it.
    assert_eq!(Style::parse("data-[state=checked]:bg-primary", &light()).background, None);
}

#[test]
fn aria_invalid_variants_resolve_for_the_flag() {
    use super::with_invalid;
    let classes = "border-input focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40";
    assert_eq!(with_invalid(classes, false), "border-input focus-visible:ring-ring/50");
    let s = Style::parse(&with_invalid(classes, true), &light());
    assert_eq!(s.border_color, Some(light().colors.destructive));
    assert_eq!(s.focus.ring_color, Some(light().colors.destructive.alpha(light().colors.destructive.a * 0.2)));
    let s = Style::parse(&with_invalid(classes, true), &dark());
    assert_eq!(s.focus.ring_color, Some(dark().colors.destructive.alpha(dark().colors.destructive.a * 0.4)));
}

#[test]
fn merge_keeps_side_borders_and_separate_flex_groups() {
    assert_eq!(merge_classes(["border-b border-input"]), "border-b border-input");
    assert_eq!(merge_classes(["border-b border-2"]), "border-2");
    assert_eq!(merge_classes(["border-l border-x-2"]), "border-x-2");
    assert_eq!(merge_classes(["grow shrink-0"]), "grow shrink-0");
    assert_eq!(merge_classes(["flex-1 grow-0"]), "grow-0");
    assert_eq!(merge_classes(["ring-2 ring-offset-2 ring-ring"]), "ring-2 ring-offset-2 ring-ring");
}

#[test]
fn the_last_leading_wins() {
    let s = Style::parse("text-sm leading-none leading-snug", &light());
    assert_eq!(s.text_style().line_height, 14.0 * 1.375);
    let s = Style::parse("leading-none text-sm", &light());
    assert_eq!(s.text_style().line_height, 14.0);
}

#[test]
fn aria_invalid_variants_are_dropped() {
    let s = Style::parse("aria-invalid:border-destructive aria-invalid:ring-destructive/20", &light());
    assert_eq!(s.border_color, None);
    assert_eq!(s.focus.ring_color, None);
    let s = Style::parse("dark:aria-invalid:ring-destructive/40", &dark());
    assert_eq!(s.focus.ring_color, None);
}

#[test]
fn disabled_cursor_not_allowed_and_peer_are_ignored() {
    let s = Style::parse("disabled:cursor-not-allowed peer disabled:opacity-50", &light());
    assert_eq!(s.disabled_opacity, Some(0.5));
    assert_eq!(s.width, None);
}

#[test]
fn hover_overlay_composites_over_the_backdrop() {
    let t = light();
    let s = Style::parse("hover:bg-accent", &t);
    let overlay = s.hover_background_over(t.colors.background).unwrap();
    assert!((overlay.a - 1.0).abs() < 1e-6);
    assert!((overlay.r - t.colors.accent.r).abs() < 1e-6);
    assert!((overlay.g - t.colors.accent.g).abs() < 1e-6);
    assert!((overlay.b - t.colors.accent.b).abs() < 1e-6);
}

#[test]
fn default_text_style_is_the_css_default() {
    let t = Style::default().text_style();
    assert_eq!((t.size, t.weight, t.line_height), (16.0, 400.0, 24.0));
}

// ---- Merge --------------------------------------------------------------------------------

#[test]
fn merge_drops_earlier_classes_in_a_group() {
    assert_eq!(merge_classes(["px-4 py-2", "px-2"]), "py-2 px-2");
    assert_eq!(merge_classes(["bg-primary text-white", "bg-red-500"]), "text-white bg-red-500");
    assert_eq!(merge_classes(["round rounded-md", "rounded-full"]), "round rounded-full");
}

#[test]
fn merge_keeps_different_groups_and_variants() {
    assert_eq!(merge_classes(["gap-2 px-4", "py-2"]), "gap-2 px-4 py-2");
    assert_eq!(merge_classes(["bg-primary hover:bg-primary/90", "dark:bg-input/30"]), "bg-primary hover:bg-primary/90 dark:bg-input/30");
    // Same group under different variants never conflicts.
    assert_eq!(merge_classes(["hover:bg-accent", "hover:bg-accent/50"]), "hover:bg-accent/50");
    assert_eq!(merge_classes(["focus-visible:ring-[3px]", "focus-visible:ring-ring/50"]), "focus-visible:ring-[3px] focus-visible:ring-ring/50");
}

#[test]
fn merge_padding_follows_the_cascade() {
    // `p-*` later overrides every side; `px-*` later only overrides the horizontal sides.
    assert_eq!(merge_classes(["px-2 p-4"]), "p-4");
    assert_eq!(merge_classes(["p-4 px-2"]), "p-4 px-2");
    assert_eq!(merge_classes(["px-4 pl-2"]), "px-4 pl-2");
    assert_eq!(merge_classes(["pl-2 px-4"]), "px-4");
}

#[test]
fn merge_size_replaces_width_and_height() {
    assert_eq!(merge_classes(["size-9 h-4"]), "size-9 h-4");
    assert_eq!(merge_classes(["w-4 h-4 size-9"]), "size-9");
    assert_eq!(merge_classes(["size-9 w-4"]), "size-9 w-4");
}

#[test]
fn merge_keeps_unknown_classes() {
    assert_eq!(merge_classes(["not-a-class w-4"]), "not-a-class w-4");
}

#[test]
fn merge_then_parse_matches_shadcn_defaults() {
    let classes = merge_classes([
        "px-4 bg-primary text-sm",
        "bg-secondary",
        "px-3",
        "bg-red-500 px-6",
    ]);
    assert_eq!(classes, "text-sm bg-red-500 px-6");
    let s = Style::parse(&classes, &light());
    assert_eq!(s.padding[1], Some(24.0));
    assert_eq!(s.background, Some(rune::oklch(0.637, 0.237, 25.331)));
    assert_eq!(s.font_size, Some(14.0));
}

#[test]
fn text_align_leading_grow_wrap_and_named_widths() {
    let t = Theme::light();
    let s = Style::parse("text-center flex-1 flex-wrap border border-dashed max-w-sm text-sm/relaxed", &t);
    assert_eq!(s.text_align, Some(rune::Align::Center));
    assert_eq!(s.grow, Some(1.0));
    assert!(s.wrap && s.border_dashed);
    assert_eq!(s.max_width, Some(Length::Px(384.0)));
    assert_eq!(s.text_style().line_height, 14.0 * 1.625);
    let s = Style::parse("text-sm leading-snug", &t);
    assert_eq!(s.text_style().line_height, 14.0 * 1.375);
}

#[test]
fn merge_keeps_size_color_and_wrap_apart() {
    let merged = merge_classes(["text-sm/relaxed text-muted-foreground text-balance", "text-center"]);
    for class in ["text-sm/relaxed", "text-muted-foreground", "text-balance", "text-center"] {
        assert!(merged.split_whitespace().any(|c| c == class), "{merged}");
    }
}

#[test]
fn aspect_utilities_set_the_ratio_and_override_each_other() {
    let theme = Theme::light();
    assert_eq!(Style::parse("aspect-square", &theme).aspect, Some(1.0));
    assert_eq!(Style::parse("aspect-video", &theme).aspect, Some(16.0 / 9.0));
    assert_eq!(Style::parse(&merge_classes(["aspect-video", "aspect-square"]), &theme).aspect, Some(1.0));
}
