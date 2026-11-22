# Sidebar

A composable, themeable and customizable sidebar component.

Rust port of the shadcn/ui Sidebar. Source: [`sidebar.rs`](../../crates/shadcn-rune/src/components/sidebar.rs).

![Sidebar](../screenshots/scenes/sidebar.png)

_The `sidebar` gallery scene, light theme._

## Usage

A sidebar is a column of groups of menu buttons. `collapsed` shrinks it to icons only. Pass the same flag to every part that takes it.

```rust
use shadcn_rune::{components::{Sidebar, SidebarGroup, SidebarMenuButton, sidebar_content, sidebar_menu, sidebar_menu_item}, icons};

let collapsed = false;
let item = |label: &str, active: bool| {
    sidebar_menu_item(
        theme,
        SidebarMenuButton::new().icon(&icons::HOUSE).label(label.to_string()).active(active).collapsed(collapsed).on_press(|s: &mut State| s.count += 1).build(theme),
        None,
        None,
    )
};
Sidebar::new()
    .collapsed(collapsed)
    .child(sidebar_content(
        collapsed,
        [SidebarGroup::new().label("Application").collapsed(collapsed).child(sidebar_menu([item("Home", true), item("Inbox", false)])).build(theme)],
    ))
    .build(theme)
```

## Examples

### Floating and inset

`SidebarVariant::Floating` draws a bordered, rounded card; `Inset` puts the page in a card next to the sidebar (build the page with `sidebar_inset_card`).

```rust
use shadcn_rune::components::{Sidebar, SidebarVariant};

Sidebar::new().variant(SidebarVariant::Floating).build(theme)
```

### On a phone

On narrow screens shadcn shows the sidebar in a sheet. `build_sheet` does the same: it pushes it into the overlay `layer`.

```rust
use shadcn_rune::components::{Button, Sidebar, Variant};

Sidebar::new().build_sheet(theme, "sidebar", state.open, |s: &mut State| s.open = false, layer);

Button::new("Open sidebar").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Differences from React

A column laid out beside the page (`row().child(sidebar).child(SidebarInset…)`): the expanded
width is 16rem and `collapsible="icon"`'s is 3rem (`Sidebar::collapsed`). Rune has no context,
so the collapsed flag is passed to the parts that change with it (`SidebarGroup::collapsed`,
`SidebarMenuButton::collapsed`, `SidebarMenuSub::collapsed`), and the open state is the
caller's: `sidebar_trigger` only reports a press. The `--sidebar-*` colours are
`SidebarColors`. The `floating` and `inset` variants are `Sidebar::variant` with
`sidebar_inset_card` for the page, and the mobile sidebar is `Sidebar::build_sheet` (a left
`Sheet` 18 rem wide; the caller decides when the window is mobile). Gaps: the `offcanvas`
mode and the right side, the cookie and the ⌘B shortcut, the rail, hiding badges while collapsed (the caller drops them), menu actions, skeletons and the collapsed tooltips.

## API reference

### `Sidebar`

| Method | Description |
|---|---|
| `new() -> Sidebar` | Creates it with shadcn's defaults. |
| `variant(variant: SidebarVariant) -> Self` | The `variant` prop. |
| `collapsed(collapsed: bool) -> Self` | Whether the sidebar is collapsed to icons. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
| `build_sheet<S: 'static>(theme: &Theme, key: &str, open: bool, on_close: impl Fn(&mut S) + Clone + 'static, layer: &mut Vec<El>)` | Sets `build_sheet`. |

### `SidebarColors`

The `--sidebar-*` tokens of `:root` and `.dark`.

| Method | Description |
|---|---|
| `of(theme: &Theme) -> SidebarColors` | Sets `of`. |

### `SidebarVariant`

`variant`: `sidebar` (a bordered column), `floating` (a rounded card inset by 8 pt) or `inset`
(the column blends into the page, which becomes the card).

Variants: `Sidebar`, `Floating`, `Inset`.

### `SidebarGroup`

`SidebarGroup` with its `SidebarGroupLabel`: `relative flex w-full min-w-0 flex-col p-2`.

| Method | Description |
|---|---|
| `new() -> SidebarGroup` | Creates it with shadcn's defaults. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `collapsed(collapsed: bool) -> Self` | Whether the sidebar is collapsed to icons. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `SidebarMenuVariant`

Variants: `Default`, `Outline`.

### `SidebarMenuSize`

Variants: `Default`, `Sm`, `Lg`.

### `SidebarMenuButton`

`SidebarMenuButton`: icons, labels and any other children in the order they are added.

| Method | Description |
|---|---|
| `new() -> SidebarMenuButton` | Creates it with shadcn's defaults. |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `child(child: El) -> Self` | Adds one child element. |
| `variant(variant: SidebarMenuVariant) -> Self` | The `variant` prop. |
| `size(size: SidebarMenuSize) -> Self` | The `size` prop. |
| `active(active: bool) -> Self` | Which item is active. The caller owns this state. |
| `collapsed(collapsed: bool) -> Self` | Whether the sidebar is collapsed to icons. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `SidebarMenuSubButton`

`SidebarMenuSubButton`: `h-7 gap-2 rounded-md px-2 text-sm`, shifted 1 pt left.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates it with the given arguments. |
| `active(active: bool) -> Self` | Which item is active. The caller owns this state. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### Functions

| Function | Description |
|---|---|
| `sidebar_section(children: impl IntoIterator<Item = El>) -> El` | `SidebarHeader` and `SidebarFooter`: `flex flex-col gap-2 p-2`. |
| `sidebar_content(collapsed: bool, children: impl IntoIterator<Item = El>) -> El` | `SidebarContent`: `flex min-h-0 flex-1 flex-col gap-2 overflow-auto` (hidden while collapsed). |
| `sidebar_separator(theme: &Theme) -> El` | `SidebarSeparator`: `mx-2 w-auto bg-sidebar-border`, 1 pt. |
| `sidebar_menu(items: impl IntoIterator<Item = El>) -> El` | `SidebarMenu`: `flex w-full min-w-0 flex-col gap-1`. |
| `sidebar_menu_item(theme: &Theme, button: El, badge: Option<&str>, sub: Option<El>) -> El` | `SidebarMenuItem` with an optional `SidebarMenuBadge` and `SidebarMenuSub`. |
| `sidebar_menu_sub(theme: &Theme, collapsed: bool, items: impl IntoIterator<Item = El>) -> El` | `SidebarMenuSub`: `mx-3.5 flex flex-col gap-1 border-l px-2.5 py-0.5`, shifted 1 pt right. |
| `sidebar_trigger<S: 'static>(theme: &Theme, f: impl Fn(&mut S) + 'static) -> El` | `SidebarTrigger`: a ghost icon button, `size-7`. |
| `sidebar_inset(theme: &Theme, children: impl IntoIterator<Item = El>) -> El` | `SidebarInset`: the page beside the sidebar, `relative flex w-full flex-1 flex-col bg-background`. |
| `sidebar_inset_card(theme: &Theme, collapsed: bool, children: impl IntoIterator<Item = El>) -> El` | `SidebarInset` beside an `inset` sidebar: `m-2 ml-0 rounded-xl shadow-sm` (`ml-2` while collapsed). |
