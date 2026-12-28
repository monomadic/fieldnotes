# Bonbon with Rust and AppKit

**Problem.** Bonbon needed Broadlands-style fullscreen. AppKit owned the
window, and either pane could receive the exit key.

**Setup.** 2026-12-28, arm64 macOS 26.5, Rust with an Objective-C window.
The starting frame measured 980 × 656 points.

**What worked.** Keep fullscreen state on the window. Before changing the style, save the
first responder and the divider fraction. Divide the first pane's extent
by the split view's extent minus the divider thickness, using width for
side-by-side panes and height for stacked panes.

Save the current application presentation options. Set AutoHideDock and
AutoHideMenuBar together. Detach the toolbar, switch to a borderless,
immovable window and fill its screen. Override `canBecomeKeyWindow` and
`canBecomeMainWindow` while borderless. On exit restore presentation options,
style and toolbar before restoring the frame. After layout, apply the divider
fraction to the new usable extent and restore focus.

**What failed.** The first round-trip check failed because the screenshot helper temporarily
hid the focused list. Saving and restoring its responder fixed the capture.
The hidden-window suite then verified frame, focus, selection and pane
geometry in single, stacked and side-by-side layouts. The single window
returned to 980 × 656 points. The suite skipped global presentation changes,
so it did not verify live menu bar, Dock or Spaces behavior.

**Source.** Bonbon commit `2cfa400`, in `src/window.m`. See
`toggleSimpleFullscreen:`, `closePane:` and `testFullscreen`.
