---
name: macos-rust-development
description: Use when implementing native macOS window behavior in Rust apps using winit or AppKit, especially fast or fake fullscreen, staying in the current Space, restoring window state, or removing a Tahoe window outline. For packaging and signing use macos-app-bundle.
---

# macOS Rust development

## Fullscreen in the current Space

| Case | Open it when |
|---|---|
| [Broadlands](cases/broadlands.md) | A winit window changes Spaces or keeps a thin outline on Tahoe |
| [Bonbon](cases/bonbon.md) | AppKit owns the window and the toolbar, focus or split position needs to survive the toggle |

**Preference.** When the user asks for “fake fullscreen” or the Broadlands behavior, fill the
current display immediately. Keep the window in its Space and restore its
previous position and size on exit. Preserve native fullscreen if the user
wants a separate Space.

### Rules for the window owner

Find the code that owns the window. A Rust executable may use AppKit directly.

- **winit 0.30** — Import `winit::platform::macos::WindowExtMacOS` under
  `#[cfg(target_os = "macos")]`. Use
  `window.set_simple_fullscreen(!window.simple_fullscreen())`. Only change
  the shadow if the call succeeds. On Tahoe the shadow can draw a visible
  contour around a fullscreen window. Restore the app's original shadow
  preference on exit.
- **AppKit** — Save the window frame, style, toolbar, focus and application
  presentation options. Auto-hide the Dock and menu bar, remove the title
  bar and use the window's own `screen.frame`. The visible frame reserves
  space for desktop controls. Keep the borderless window eligible for key
  input so the same shortcut can exit. Restore presentation options even
  when closing the window.

Handle the shortcut once per key press. Leave text entry alone. Check entry
and exit on the same display, including a window that starts off centre.

## Before you say it can't be done

1. If the window still changes Spaces, check which API actually runs.
   In winit, `Fullscreen::Borderless(None)` still uses native fullscreen
   on macOS. Check `simple_fullscreen()` separately from `fullscreen()`.
2. If the menu bar or Dock leaves a gap, compare the target rectangle
   with `window.screen.frame` and `window.screen.visibleFrame`. Using the
   main screen can also move a window off its original display.
3. If the exit key stops working, check whether the borderless window can
   become key and whether the original first responder survived the change.
