
// shadcn-ui-rs: appended to Rune's built bridge.js by scripts/web-build.sh, called at the end of `mount`.
// iOS raises the keyboard only for a focus() made inside the user's touch, and touchend and the tap's click
// are the events it is known to honour. Rune focuses its hidden field from the tap's pointerup, skips focus()
// when the field is already focused (the call WebKit uses to re-raise a keyboard that isn't showing), and a
// field that takes the key a frame later (a dialog's autofocus) never gets the page's focus at all. So when a
// tap on the canvas ends, and again on its click: if no field has the key, let Rune run the frames the tap set
// off, synchronously; then, if a field has it, focus it with the text keyboard.
//
// The keyboard covers the bottom of the screen: `visualViewport` shrinks, the layout viewport (what the canvas
// fills) does not. So the canvas is fitted to what is visible, and the page is wheeled until the caret clears
// the keyboard (Rune scrolls nothing into view by itself, and a focus made with preventScroll lets iOS pan nothing).
function iosKeyboard(h, listen) {
    let start = null, tapped = 0, revealing = 0;
    const raise = () => {
        // An event kind Rune doesn't know still runs a frame and syncs the field (`input_event`'s fallthrough).
        for (let i = 0; i < 3 && !h.key && !h.disposed; i++) h.send({ kind: 'settle' });
        if (!h.key || h.disposed) return;
        h.field.inputMode = 'text';
        h.field.focus({ preventScroll: true });
        // A tap on another field while the keyboard is up resizes nothing, so look again here.
        revealing = setTimeout(reveal, 120);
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
    const canvases = () => [...document.querySelectorAll('body > canvas')];
    const reveal = (tries = 8) => {
        clearTimeout(revealing);
        const vv = window.visualViewport, [, y, , height] = h.caret ?? [];
        if (!vv || !h.key || h.disposed || height === undefined) return;
        // Window points, as the caret is: the canvas starts at the visual viewport's top.
        const over = y + height + 56 - vv.height;
        if (over <= 0 || tries <= 0) return;
        // Rune wheels what is under its cursor, and the last touch is now below the canvas, behind the keyboard.
        const at = { clientX: h.caret[0], clientY: Math.min(h.caret[1], vv.height / 2), bubbles: true, cancelable: true };
        h.canvas.dispatchEvent(new PointerEvent('pointermove', { ...at, pointerType: 'mouse', pointerId: 1, isPrimary: true }));
        h.canvas.dispatchEvent(new WheelEvent('wheel', { ...at, deltaY: over, deltaMode: 0 }));
        revealing = setTimeout(() => reveal(tries - 1), 150);
    };
    const fit = () => {
        const vv = window.visualViewport;
        if (!vv) return;
        const open = vv.scale === 1 && innerHeight - vv.height - vv.offsetTop > 80;
        for (const canvas of canvases()) {
            canvas.style.height = open ? `${vv.height}px` : '100%';
            canvas.style.top = open ? `${vv.offsetTop}px` : '0px';
        }
        if (open) revealing = setTimeout(reveal, 100);
    };
    for (const target of [window.visualViewport, window]) if (target) listen(target, 'resize', fit);
    if (window.visualViewport) listen(window.visualViewport, 'scroll', fit);
}
