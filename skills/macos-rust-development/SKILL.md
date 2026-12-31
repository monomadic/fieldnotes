---
name: macos-rust-development
description: Use when implementing native macOS windows, lists or text in Rust apps using winit or AppKit, especially fast or fake fullscreen, staying in the current Space, restoring window state, removing a Tahoe window outline, choosing hover or click selection, or drawing code blocks in an NSTextView. Use also for combining Figleaf and custom wgpu or native Metal draws in one render pass. Also covers what to git-ignore on a Mac. For packaging and signing use macos-app-bundle.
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

## Custom draws in a Figleaf render pass

Read [Broadlands waveform bars](cases/figleaf-metal.md) when a graph, preview
or other custom drawing must appear between Figleaf elements. The case links
to compiled Rust examples and the matching Metal shader.

- Record the current canvas item count at each insertion. Prepare that canvas
  once. Figleaf maps the original items to GPU draws, including expanded text.
- In the host's open wgpu pass, call `draw_items(pass, first..at)`, bind the
  custom pipeline and its resources, draw the batch and set `first = at`.
  Finish with `draw_items(pass, first..item_count)`. This keeps overlay order
  without rendering a separate texture for the custom drawing.
- Rebind host state after Figleaf and restore any scissor or viewport you
  change. A leaked scissor can silently hide later controls.
- This ordering also works with a regular wgpu shader. For native MSL,
  check backend and passthrough support before device creation. Verify the
  shader interface and bounds yourself because passthrough skips validation.

## Lists beside a preview

Read [CodeBar](cases/codebar.md) before adding a preview pane or search
suggestions to a custom-drawn list, or code blocks to an NSTextView.

**Preference.** When selecting a row changes a preview beside the list, hover
and scrolling leave the selection alone. Otherwise the preview changes while
the pointer crosses other rows on its way there. The first click selects. A
click on the selected row does what Return does. Rows with nothing to preview,
such as search completions, act on the first click.

- A click moves keyboard focus to a list that accepts first responder. Decide
  what the arrow keys, Return and Escape do from there, and update any focus
  state the app keeps.
- Focusing an NSTextField in code selects all of its text, so the next key
  replaces it. Put the caret at the end when the user is continuing a query.

## Boxed code in an NSTextView

Give the code's paragraphs one shared `NSTextBlock` through their paragraph
style. Set its content width to 100 percent, or the text can wrap at every
character. Use padding for the inside. Put space around the box in the
neighbouring paragraphs, since the block's margins are filled too. Apply block
styles after list styles, because each paragraph has only one style.

## Repository

**Preference.** Put `.DS_Store` in `.gitignore` from the start. Finder creates
these files in any folder it opens and they never belong in a repository. If
one shows up as untracked, add the ignore rule without asking.

Rust projects tend to also ignore `target`.

## Before you say it can't be done

1. If the window still changes Spaces, check which API actually runs.
   In winit, `Fullscreen::Borderless(None)` still uses native fullscreen
   on macOS. Check `simple_fullscreen()` separately from `fullscreen()`.
2. If the menu bar or Dock leaves a gap, compare the target rectangle
   with `window.screen.frame` and `window.screen.visibleFrame`. Using the
   main screen can also move a window off its original display.
3. If the exit key stops working, check whether the borderless window can
   become key and whether the original first responder survived the change.
