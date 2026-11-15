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
        export function on_hash(cb) { addEventListener('popstate', cb); addEventListener('hashchange', cb); }
        // iOS shows the keyboard only for a focus made inside the tap itself. Rune focuses its hidden text
        // field a frame later and only if it already had focus, so on a tap of the search button a native
        // listener focuses a throwaway input (the keyboard comes up), and once the dialog is open hands the
        // focus to Rune's field; moving focus between inputs keeps the keyboard.
        export function search_keyboard() {
            const button = () => [...document.querySelectorAll('[data-rune-a11y] button')].find(b => (b.textContent || '').startsWith('Search documentation'));
            addEventListener('touchend', e => {
                const b = button(), t = e.changedTouches[0];
                if (!b || !t) return;
                const r = b.getBoundingClientRect();
                if (t.clientX < r.left || t.clientX > r.right || t.clientY < r.top || t.clientY > r.bottom) return;
                const h = document.createElement('input');
                h.type = 'text'; h.spellcheck = false; h.tabIndex = -1; h.setAttribute('aria-hidden', 'true');
                h.setAttribute('autocapitalize', 'off'); h.setAttribute('autocomplete', 'off'); h.setAttribute('autocorrect', 'off');
                h.style.cssText = 'position:fixed;left:0;top:0;width:1px;height:1px;opacity:0;font-size:16px;border:0;padding:0;pointer-events:none;';
                document.body.append(h);
                h.focus({ preventScroll: true });
                const start = performance.now();
                const hand = setInterval(() => {
                    // The dialog is modal: the page's header leaves the mirror once it is up.
                    const up = !document.querySelector('[data-rune-a11y] header');
                    if (!up && performance.now() - start < 8000) return;
                    clearInterval(hand);
                    const ta = document.querySelector('textarea');
                    if (up && ta) { ta.inputMode = 'text'; ta.focus({ preventScroll: true }); }
                    h.remove();
                }, 100);
            }, { capture: true, passive: true });
        }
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
        pub fn push_hash(hash: &str);
        pub fn set_title(title: &str);
        pub fn on_hash(cb: &Closure<dyn FnMut()>);
        pub fn set_chrome(bg: &str, dark: bool);
        pub fn search_keyboard();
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

/// Makes a tap on the search button bring up a phone's keyboard (see the JS above).
pub fn search_keyboard() {
    #[cfg(target_arch = "wasm32")]
    imp::search_keyboard();
}
