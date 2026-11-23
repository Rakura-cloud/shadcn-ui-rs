# Changelog

## 0.1.0 (unreleased)

First release. Built against Rune `09ab92a`.

- 54 shadcn/ui (new-york-v4) components as Rust builders, from Accordion to Tooltip, light and dark, with the
  upstream animations, keyboard handling and accessibility names.
- `shadcn_rune::tw`: a Tailwind subset for `class` strings, with `hover:`, `focus-visible:`, `disabled:`, `dark:` and
  `data-[state=…]:` variants.
- `shadcn_rune::create`: the theme model of ui.shadcn.com/create (base color, accent theme, chart colors, radius, menu
  accent), the registry's presets, and a `theme.rs` export.
- The Geist fonts (`shadcn_rune::fonts`) and the Lucide icons the components use (`shadcn_rune::icons`).
- Docs: a page per component, and a docs site built with the components (native and web, phone layout, `#/create`).
