
// shadcn-rune: appended to Rune's built bridge.js by scripts/web-build.sh, called at the end of `mount`.
// iOS raises the keyboard only for a focus() made inside the user's touch, and touchend and the tap's click
// are the events it is known to honour. Rune focuses its hidden field from the tap's pointerup, skips focus()
// when the field is already focused (the call WebKit uses to re-raise a keyboard that isn't showing), and a
// field that takes the key a frame later (a dialog's autofocus) never gets the page's focus at all. So when a
// tap on the canvas ends, and again on its click: if no field has the key, let Rune run the frames the tap set
// off, synchronously; then, if a field has it, focus it with the text keyboard.
function iosKeyboard(h, listen) {
    let start = null, tapped = 0;
    const raise = () => {
        // An event kind Rune doesn't know still runs a frame and syncs the field (`input_event`'s fallthrough).
        for (let i = 0; i < 3 && !h.key && !h.disposed; i++) h.send({ kind: 'settle' });
        if (!h.key || h.disposed) return;
        h.field.inputMode = 'text';
        h.field.focus({ preventScroll: true });
    };
    listen(window, 'touchstart', e => {
        const t = e.touches.length === 1 && e.target === h.canvas ? e.touches[0] : null;
        start = t && { x: t.clientX, y: t.clientY, at: performance.now() };
    }, { passive: true, capture: true });
    listen(window, 'touchend', e => {
        const s = start, t = e.changedTouches[0];
        start = null;
        // A tap: one finger that didn't pan (Rune's slop is 8 pt) or turn into a long press (its menu, 0.5 s).
        if (!s || !t || e.touches.length || Math.hypot(t.clientX - s.x, t.clientY - s.y) > 8 || performance.now() - s.at > 500) return;
        tapped = performance.now();
        raise();
    }, { passive: true });
    listen(window, 'click', e => {
        if (e.target !== h.canvas || performance.now() - tapped > 1000) return;
        tapped = 0;
        raise();
    }, { capture: true });
}
