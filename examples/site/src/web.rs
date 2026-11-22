//! The address bar. Each page has a hash, `#/button`, so links, reloads and the back button work.
//! Native builds have no address bar: every function here is a no-op there.

use rune::Waker;

#[cfg(target_arch = "wasm32")]
mod imp {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = "
        export function get_hash() { return location.hash; }
        export function push_hash(h) { if (location.hash !== h) history.pushState(null, '', h); }
        export function set_title(t) { document.title = t; }
        export function is_phone() { return location.search.includes('doc') || matchMedia('(pointer: coarse)').matches && Math.min(screen.width, screen.height) < 768; }
        export function scroll_top() { scrollTo(0, 0); }
        export function random_u32() { return (Math.random() * 4294967296) >>> 0; }
        export function on_hash(cb) { addEventListener('popstate', cb); addEventListener('hashchange', cb); }
        let chrome = '';
        let bar = null, themeButton = null, icons = null, queue = [], dark = false;
        function paint() {
            if (!bar) return;
            const [fg, line] = dark ? ['#fafafa', '#262626'] : ['#0a0a0a', '#e5e5e5'];
            // 20% black over a light blur of the page behind it, in both themes.
            bar.style.background = 'rgba(0,0,0,0.2)';
            bar.style.color = fg;
            bar.style.borderColor = line;
            themeButton.innerHTML = icons[dark ? 'sun' : 'moon'];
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
        export function mount_bar(menu, search, sun, moon, wake) {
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
                b.addEventListener('click', () => { queue.push(action); wake(); });
                return b;
            };
            const title = document.createElement('a');
            title.href = '#/';
            title.textContent = 'shadcn-rune';
            title.style.cssText = 'color:inherit;text-decoration:none;padding:0 8px;-webkit-tap-highlight-color:transparent';
            const spacer = document.createElement('div');
            spacer.style.flex = '1';
            themeButton = button('theme', 'Toggle theme', '');
            bar.append(button('menu', 'Toggle menu', icons.menu), title, spacer, button('search', 'Search documentation', icons.search), themeButton);
            document.body.append(bar);
            paint();
        }
        export function take_action() { return queue.shift() ?? ''; }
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
    ")]
    extern "C" {
        pub fn get_hash() -> String;
        pub fn is_phone() -> bool;
        pub fn scroll_top();
        pub fn random_u32() -> u32;
        pub fn push_hash(hash: &str);
        pub fn set_title(title: &str);
        pub fn on_hash(cb: &Closure<dyn FnMut()>);
        pub fn set_chrome(bg: &str, dark: bool);
        pub fn mount_bar(menu: &str, search: &str, sun: &str, moon: &str, wake: &Closure<dyn FnMut()>);
        pub fn take_action() -> String;
        pub fn lock_scroll(on: bool);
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

/// Puts the phone's fixed header on the page (see `mount_bar` above). `wake` runs when a button is pressed.
pub fn mount_bar(_wake: Waker) {
    #[cfg(target_arch = "wasm32")]
    {
        use shadcn_rune::icons;
        let cb = wasm_bindgen::closure::Closure::wrap(Box::new(move || _wake()) as Box<dyn FnMut()>);
        imp::mount_bar(icons::MENU.body, icons::SEARCH.body, icons::SUN.body, icons::MOON.body, &cb);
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
