# shadcn-rune

shadcn/ui components for the [Rune](ref/rune) UI framework, styled with a Tailwind-like
class string. Runs native and in the browser (WebGPU canvas).

## Build (native)

```sh
cargo run -p gallery
# headless screenshot:
cargo run -p gallery -- --snap docs/screenshots/button-light.png --scene buttons --theme light --size 980x900
```

## Build (web)

Requires the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` (0.2.128):

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli   # if missing
scripts/web-build.sh                      # output: target/web
```

## Components

- `Button` (`crates/shadcn-rune/src/components/button.rs`)

## Adding a component

1. Read the source in `ref/ui/apps/v4/registry/new-york-v4/ui/<name>.tsx`.
2. Create `crates/shadcn-rune/src/components/<name>.rs`; copy the exact class strings.
3. Use the same prop names in `snake_case`, same variants/sizes.
4. Add `pub mod <name>;` and `pub use <name>::...;` to `components/mod.rs` (one per line, sorted).
5. Add a scene in `examples/gallery/src/lib.rs`.
6. Add unit tests for the parser/merge if new classes are used.

## Tailwind subset (`shadcn_rune::tw`)

| Group | Classes |
|---|---|
| Layout | `flex`, `inline-flex`, `block`, `inline-block`, `grid`, `inline`, `hidden`, `flex-row`, `flex-col` |
| Alignment | `items-*`, `justify-*`, `gap-*` |
| Sizing | `w-*`, `h-*`, `size-*`, `min/max-w/h-*`, fractions, `full`, `[px]` |
| Spacing | `p*`, `m*` (and negatives), `px`, `[px]` |
| Radius | `rounded`, `rounded-*`, `rounded-[px]`, `rounded-full` |
| Borders | `border`, `border-*` (width/color) |
| Colors | `bg-*`, `text-*` (theme tokens + Tailwind palette + hex) with `/opacity` |
| Type | `text-xs..4xl`, `font-thin..black`, `font-sans/mono` |
| Effects | `shadow-xs/sm/md`, `opacity-*` |
| Variants | `hover:`, `focus-visible:`, `disabled:`, `dark:`, `has-[>svg]:`, `[&_svg...]:` |

Unknown classes warn in debug builds and never panic.
