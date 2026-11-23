# Browser proof

Every new feature and animation of the night shifts, run in **Helium 0.22 (Chromium 158)** against the built web bundle (`http://127.0.0.1:8001/site/`, 1280×800). The browser was driven with Playwright; photos are its screenshots, videos are screenshot frames stitched at the real capture speed (9 to 18 fps).

All of it ran on Rune's **CPU painter**: Helium has a WebGPU adapter (Intel gen-9) over HTTPS, but screenshots of that path hung or came back blank, so nothing here is proof of the WebGPU path.

| Feature | Sheet (photos) | Video |
|---|---|---|
| Slider thumb halo on hover, follows a drag | `sheets/slider-halo.png` | `videos/slider.mp4` |
| Input OTP blinking caret, only in the active slot | `sheets/otp-caret.png` | `videos/otp.mp4` |
| Resizable arrow keys | `sheets/resizable-keys.png` | `videos/resizable.mp4` |
| Resizable `limits` (30 to 70) by drag and keys | `sheets/resizable-limits.png` | `videos/limits.mp4` |
| Carousel `per_view(2)` and `wrap` | `sheets/carousel-per-view-wrap.png` | `videos/carousel.mp4` |
| Calendar two months, month and year dropdowns | `sheets/calendar-months-dropdowns.png` | `videos/calendar.mp4` |
| Calendar disabled days | `sheets/calendar-disabled-days.png` | `videos/disabled.mp4` |
| Command list follows the arrow keys, Home, End | `sheets/command-scroll.png` | `videos/command.mp4` |
| Select scrolls past 320 pt, typeahead, Enter | `sheets/select-scroll-typeahead.png` | `videos/select.mp4` |
| Dropdown menu scrolls past 384 pt, arrows | `sheets/dropdown-menu-scroll.png` | `videos/dropdown.mp4` |
| Sonner stack, opens on hover, swipe to dismiss | `sheets/sonner-stack-hover-swipe.png` | `videos/sonner.mp4` |
| Chart Y axis, stacked bars, pie and donut | `sheets/chart-yaxis-stacked-pie.png` | `videos/charts.mp4` |
| Item link hover | `sheets/item-link-hover.png` | `videos/item.mp4` |
| Sidebar example is visible again | `sheets/sidebar-preview.png` | `videos/sidebar.mp4` |
| Input Group (Copy button, addon weight) | `photos/inputgroup-*.png` | `videos/inputgroup.mp4` |

The animation polish (dialog, sheet, drawer, alert dialog, popover, dropdown, select, tooltip, hover card, accordion, switch, checkbox, tabs, toggle, button hover, navigation menu, sonner, context menu) is in `videos/a-*.mp4`, with key frames in `photos/a-*.png` and a 8-frame contact sheet per video in `frames/`.

Not in the browser: the accessible name of the Getting started switch (the browser's accessibility copy of the page doesn't list switches; the native audit `scripts/a11y-audit.py` covers it), and the sidebar label fade (the demo has no collapse toggle).
