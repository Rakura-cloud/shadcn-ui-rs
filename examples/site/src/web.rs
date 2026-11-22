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
        export function set_chrome(bg, dark) {
            if (chrome === bg) return;
            chrome = bg;
            document.documentElement.style.background = bg;
            document.body.style.background = bg;
            let m = document.querySelector('meta[name=theme-color]');
            if (!m) { m = document.createElement('meta'); m.name = 'theme-color'; document.head.append(m); }
            m.content = bg;
            const cs = document.querySelector('meta[name=color-scheme]');
            if (cs) cs.content = dark ? 'dark' : 'light';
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
