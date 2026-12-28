# Broadlands on macOS with winit 0.30.13

**Problem.** Broadlands needed a fast fullscreen toggle that stayed in
the current Space. The existing borderless fullscreen path used the native
transition on macOS.

**Setup.** 2026-12-26, Rust and winit 0.30.13 on macOS.

**What worked.** In the non-repeating `f` handler, check `window.fullscreen().is_some()`
first. If native fullscreen is active, exit it with `set_fullscreen(None)`
and finish that key press. Otherwise toggle simple fullscreen on macOS.
Keep the existing borderless path for other platforms.

**What failed.** On Tahoe the window shadow drew an outer contour.
Broadlands disabled the shadow on entry and enabled it on exit to remove
the Tahoe contour. That exit value only fits apps that normally draw a
shadow. Bonbon starts with its shadow disabled.

**Source.** Broadlands commits `17fd05c` and `521947e`, in
`crates/bl-app/src/main.rs`. This is source evidence. No transition
timings were recorded here.
