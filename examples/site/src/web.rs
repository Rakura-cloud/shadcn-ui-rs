//! The address bar. Each page has a hash, `#/button`, so links, reloads and the back button work.
//! Native builds have no address bar: every function here is a no-op there.

use rune::Waker;
use shadcn_ui_rs::components::Date;

#[cfg(target_arch = "wasm32")]
mod imp {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = "
        export function get_hash() { return location.hash; }
        export function push_hash(h) { if (location.hash !== h) history.pushState(null, '', h); }
        export function set_title(t) { document.title = t; }
        export function is_phone() { return location.search.includes('doc') || matchMedia('(pointer: coarse)').matches && Math.min(screen.width, screen.height) < 768; }
        export function scroll_top() { scrollTo(0, 0); }
        let tap = 0;
        addEventListener('pointerdown', e => { tap = e.pageY; }, true);
        export function reveal(top, height) {
            // A dialog or a sheet, which fills the screen.
            if (height > viewport_h() - 60) return;
            // Rune reports a popup above its trigger when it ends below the canvas, but draws it below while the page
            // has room there: then it starts under the finger.
            const bottom = (top >= tap ? top : tap + 30) + height + 8;
            const over = bottom - scrollY - viewport_h();
            if (over > 0 && bottom < document.documentElement.scrollHeight) scrollBy({ top: over, behavior: still() ? 'auto' : 'smooth' });
        }
        export function random_u32() { return (Math.random() * 4294967296) >>> 0; }
        export function still() { return matchMedia('(prefers-reduced-motion: reduce)').matches; }
        export function today() { const d = new Date(); return d.getFullYear() * 10000 + (d.getMonth() + 1) * 100 + d.getDate(); }
        // Storage throws where the browser blocks it (private windows, strict settings): the choice then lasts one visit.
        export function save_theme(t) { try { localStorage.setItem('theme', t); } catch {} }
        export function saved_theme() { try { return localStorage.getItem('theme') ?? ''; } catch { return ''; } }
        export function on_hash(cb) { addEventListener('popstate', cb); addEventListener('hashchange', cb); }
        let chrome = '';
        let bar = null, panel = null, shade = null, themeButton = null, icons = null, queue = [], dark = false;
        function paint() {
            if (!bar || !panel) return;
            const [fg, line] = dark ? ['#fafafa', '#262626'] : ['#0a0a0a', '#e5e5e5'];
            bar.style.background = dark ? 'rgba(10,10,10,0.85)' : 'rgba(255,255,255,0.85)';
            bar.style.color = fg;
            bar.style.borderColor = line;
            themeButton.innerHTML = icons[dark ? 'sun' : 'moon'];
            panel.style.background = dark ? '#0a0a0a' : '#ffffff';
            panel.style.color = fg;
            panel.style.borderColor = line;
            for (const h of panel.querySelectorAll('[data-heading]')) h.style.color = dark ? '#a1a1a1' : '#737373';
            current();
        }
        // The page the address names gets the highlight.
        function current() {
            const here = location.hash || '#/';
            for (const a of panel.querySelectorAll('a')) a.style.background = a.getAttribute('href') === here ? (dark ? '#262626' : '#f5f5f5') : '';
        }
        function setPanel(open) {
            panel.style.display = shade.style.display = open ? 'block' : 'none';
            if (open) current();
        }
        export function set_chrome(bg, isDark) {
            dark = isDark;
            paint();
            if (chrome === bg) return;
            chrome = bg;
            document.documentElement.style.background = bg;
            document.body.style.background = bg;
            let m = document.querySelector('meta[name=theme-color]');
            if (!m) { m = document.createElement('meta'); m.name = 'theme-color'; document.head.append(m); }
            m.content = bg;
            const cs = document.querySelector('meta[name=color-scheme]');
            if (cs) cs.content = isDark ? 'dark' : 'light';
        }
        // The header of the phone's document: the browser scrolls the canvas, so a header drawn on it would
        // scroll away. This one is a fixed page element; what it is told to do waits in `queue` for `take_action`.
        export function mount_bar(menu, search, sun, moon, nav, wake) {
            const svg = (body) => `<svg viewBox='0 0 24 24' width='20' height='20' aria-hidden='true'>${body}</svg>`;
            icons = { menu: svg(menu), search: svg(search), sun: svg(sun), moon: svg(moon) };
            bar = document.createElement('div');
            bar.setAttribute('role', 'banner');
            bar.style.cssText = 'position:fixed;top:0;left:0;right:0;height:56px;z-index:5;display:flex;align-items:center;gap:8px;padding:0 28px;box-sizing:border-box;border-bottom:1px solid;backdrop-filter:blur(6px);-webkit-backdrop-filter:blur(6px);font:600 16px system-ui,sans-serif;user-select:none;-webkit-user-select:none;touch-action:manipulation';
            const button = (action, label, html) => {
                const b = document.createElement('button');
                b.type = 'button';
                b.setAttribute('aria-label', label);
                b.innerHTML = html;
                b.style.cssText = 'all:unset;box-sizing:border-box;width:36px;height:36px;display:flex;align-items:center;justify-content:center;border-radius:8px;-webkit-tap-highlight-color:transparent';
                b.addEventListener('click', () => {
                    // The panel covers the canvas: the search would open under it, and it over the search.
                    if (action !== 'theme') setPanel(action === 'menu' && panel.style.display === 'none');
                    queue.push(action);
                    wake();
                });
                return b;
            };
            const title = document.createElement('a');
            title.href = '#/';
            title.textContent = 'shadcn-ui-rs';
            title.style.cssText = 'color:inherit;text-decoration:none;padding:0 8px;-webkit-tap-highlight-color:transparent';
            const spacer = document.createElement('div');
            spacer.style.flex = '1';
            // The menu is a fixed panel the browser scrolls itself (a Rune sheet would be as tall as the whole document).
            panel = document.createElement('nav');
            panel.setAttribute('aria-label', 'Documentation');
            panel.style.cssText = 'position:fixed;top:56px;left:0;bottom:0;width:min(80vw,320px);z-index:4;box-sizing:border-box;overflow-y:auto;-webkit-overflow-scrolling:touch;overscroll-behavior:contain;padding:12px 12px 96px;display:none;border-right:1px solid;font:500 14px system-ui,sans-serif';
            shade = document.createElement('div');
            shade.style.cssText = 'position:fixed;top:56px;left:0;right:0;bottom:0;z-index:3;background:rgba(0,0,0,0.5);display:none;touch-action:none';
            shade.addEventListener('click', () => setPanel(false));
            for (const line of nav.split('\\n')) {
                const [kind, text, href] = line.split('\\t');
                if (kind === 'H') {
                    const h = document.createElement('div');
                    h.dataset.heading = '';
                    h.textContent = text;
                    h.style.cssText = 'font-size:12px;padding:16px 8px 6px';
                    panel.append(h);
                } else {
                    const a = document.createElement('a');
                    a.href = href;
                    a.textContent = text;
                    a.style.cssText = 'display:block;padding:8px;border-radius:6px;color:inherit;text-decoration:none;-webkit-tap-highlight-color:transparent';
                    a.addEventListener('click', () => setPanel(false));
                    panel.append(a);
                }
            }
            addEventListener('hashchange', () => setPanel(false));
            themeButton = button('theme', 'Toggle theme', '');
            bar.append(button('menu', 'Toggle menu', icons.menu), title, spacer, button('search', 'Search components', icons.search), themeButton);
            document.body.append(shade, panel, bar);
            paint();
        }
        export function take_action() { return queue.shift() ?? ''; }
        export function scroll_y() { return window.scrollY || 0; }
        export function viewport_h() { return window.visualViewport ? window.visualViewport.height : innerHeight; }
        // While a sheet or the search is open the page behind it must not scroll with it. Overflow:hidden on the page
        // also stopped the sheet's own scrolling, so the canvas (and its text copy) stop taking the browser's pan
        // instead: touches reach Rune, which scrolls the sheet, and the page stays put.
        let locked = false;
        export function lock_scroll(on) {
            if (locked === on) return;
            locked = on;
            for (const el of document.querySelectorAll('canvas, [data-rune-a11y]')) {
                if (el.dataset.touchAction === undefined) el.dataset.touchAction = el.style.touchAction;
                el.style.touchAction = on ? 'none' : el.dataset.touchAction;
            }
        }
        // A page one screen tall (the create page): Rune's canvas is taller than the screen, so without this the
        // browser scrolls past the page's end.
        let pinned = false;
        export function pin_page(on) {
            if (pinned === on) return;
            pinned = on;
            for (const el of [document.documentElement, document.body]) {
                el.style.overflow = on ? 'hidden' : '';
                el.style.overscrollBehavior = on ? 'none' : '';
            }
            if (on) scrollTo(0, 0);
        }
    ")]
    extern "C" {
        pub fn get_hash() -> String;
        pub fn is_phone() -> bool;
        pub fn scroll_top();
        pub fn reveal(top: f32, height: f32);
        pub fn random_u32() -> u32;
        pub fn still() -> bool;
        pub fn today() -> u32;
        pub fn save_theme(theme: &str);
        pub fn saved_theme() -> String;
        pub fn push_hash(hash: &str);
        pub fn set_title(title: &str);
        pub fn on_hash(cb: &Closure<dyn FnMut()>);
        pub fn set_chrome(bg: &str, dark: bool);
        pub fn mount_bar(menu: &str, search: &str, sun: &str, moon: &str, nav: &str, wake: &Closure<dyn FnMut()>);
        pub fn take_action() -> String;
        pub fn scroll_y() -> f32;
        pub fn viewport_h() -> f32;
        pub fn lock_scroll(on: bool);
        pub fn pin_page(on: bool);
    }
}

/// The current `location.hash`, `None` without an address bar.
pub fn hash() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return Some(imp::get_hash());
    #[cfg(not(target_arch = "wasm32"))]
    None
}

/// Adds a history entry for this hash.
pub fn push(_hash: &str) {
    #[cfg(target_arch = "wasm32")]
    imp::push_hash(_hash);
}

pub fn title(_title: &str) {
    #[cfg(target_arch = "wasm32")]
    imp::set_title(_title);
}

/// Wakes the app when the back or forward button (or a typed hash) changes the address.
pub fn listen(_wake: Waker) {
    #[cfg(target_arch = "wasm32")]
    {
        let cb = wasm_bindgen::closure::Closure::wrap(Box::new(move || _wake()) as Box<dyn FnMut()>);
        imp::on_hash(&cb);
        cb.forget();
    }
}

/// Colours the browser's own bars (Safari's status bar and toolbar, the page behind the canvas) to
/// match the theme: they follow `theme-color` and the page's background, not what the canvas draws.
pub fn chrome(_dark: bool) {
    #[cfg(target_arch = "wasm32")]
    imp::set_chrome(if _dark { "#0a0a0a" } else { "#ffffff" }, _dark);
}

/// A phone (a touch screen under 768 pt): the site is a scrolling document there, see `lib.rs::start`.
pub fn is_phone() -> bool {
    #[cfg(target_arch = "wasm32")]
    return imp::is_phone();
    #[cfg(not(target_arch = "wasm32"))]
    false
}

/// A new page starts at the top (a document keeps its scroll position across pages, unlike a scroll area keyed by page).
pub fn scroll_top() {
    #[cfg(target_arch = "wasm32")]
    imp::scroll_top();
}

/// A random number, to pick this page load's look. Native builds always get 0, so a snapshot is the same every time.
pub fn random() -> u32 {
    #[cfg(target_arch = "wasm32")]
    return imp::random_u32();
    #[cfg(not(target_arch = "wasm32"))]
    0
}

/// Whether the landing page may play its entrances: not for a reader who asked for less motion, nor in a snapshot,
/// which shows the first frame.
pub fn motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    return !imp::still();
    #[cfg(not(target_arch = "wasm32"))]
    !std::env::args().any(|a| a == "--snap")
}

/// Today's date where the reader is. Native builds always get the same day, for the same reason.
pub fn today() -> Date {
    #[cfg(target_arch = "wasm32")]
    {
        let d = imp::today();
        Date::new((d / 10000) as i32, d / 100 % 100, d % 100)
    }
    #[cfg(not(target_arch = "wasm32"))]
    Date::new(2026, 12, 9)
}

/// Remembers the light or dark choice for the next visit.
pub fn save_dark(_dark: bool) {
    #[cfg(target_arch = "wasm32")]
    imp::save_theme(if _dark { "dark" } else { "light" });
}

/// The choice made on an earlier visit; `None` follows the system.
pub fn saved_dark() -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    return match imp::saved_theme().as_str() {
        "dark" => Some(true),
        "light" => Some(false),
        _ => None,
    };
    #[cfg(not(target_arch = "wasm32"))]
    None
}

/// Puts the phone's fixed header and menu on the page (see `mount_bar` above). `nav` is the menu's lines: `H<TAB>heading` or
/// `L<TAB>label<TAB>#/address`. `wake` runs when a button other than the menu's is pressed.
pub fn mount_bar(_wake: Waker, _nav: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use shadcn_ui_rs::icons;
        let cb = wasm_bindgen::closure::Closure::wrap(Box::new(move || _wake()) as Box<dyn FnMut()>);
        imp::mount_bar(icons::MENU.body, icons::SEARCH.body, icons::SUN.body, icons::MOON.body, _nav, &cb);
        cb.forget();
    }
}

/// The next press on the fixed header: "menu", "search" or "theme".
pub fn take_action() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return Some(imp::take_action()).filter(|a| !a.is_empty());
    #[cfg(not(target_arch = "wasm32"))]
    None
}

/// Stops the page scrolling behind an open sheet or search (the document is the browser's to scroll).
pub fn lock_scroll(_on: bool) {
    #[cfg(target_arch = "wasm32")]
    imp::lock_scroll(_on);
}

/// Keeps the browser from scrolling the document at all, for a page exactly one screen tall.
pub fn pin_page(_on: bool) {
    #[cfg(target_arch = "wasm32")]
    imp::pin_page(_on);
}

/// Scrolls a document until the popup that starts at `top` is all in sight.
pub fn reveal(top: f32, height: f32) {
    #[cfg(target_arch = "wasm32")]
    imp::reveal(top, height);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (top, height);
}

/// How far the page is scrolled and how tall the visible part is: where a window-level popup belongs in a
/// document (a native window has no scroll, so it is the whole of an 800 pt window).
pub fn visible() -> (f32, f32) {
    #[cfg(target_arch = "wasm32")]
    return (imp::scroll_y(), imp::viewport_h());
    #[cfg(not(target_arch = "wasm32"))]
    (0.0, 800.0)
}
