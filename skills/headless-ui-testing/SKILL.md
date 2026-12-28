---
name: headless-ui-testing
description: Use when implementing or verifying app UI changes, testing keyboard or pointer interactions, capturing screenshots, comparing a design, or making a GUI test suite run without interrupting the desktop. Covers native macOS apps, Rust renderers, and web UIs. Applies even when a visible app seems necessary. Skip for backend-only tests.
---

# Headless UI testing

## User preference

Keep routine checks invisible. Build and test without raising windows, switching
Spaces, taking keyboard focus, registering global shortcuts, playing audio,
moving the pointer or reading the desktop. A request for screenshot verification
alone calls for offscreen rendering. Honour explicit requests for live interaction
or launching the finished app separately.

## Choose a test path

- Inspect the project's test entry points, build scripts and renderer before
  running a GUI command. Check for automatic launch, activation, panels and
  fallback to a visible window. Find the existing offscreen path first.
- Distinguish state-only tests, offscreen rendering in a graphical session and
  truly display-free execution. A passing command labelled headless may only
  exercise state. A hidden native window can still require WindowServer.
- Use the narrowest path that exercises the real change. For an implementation
  task, add a small test-only entry point if needed. For a review, use existing
  hooks or a disposable harness. Keep the app's normal launch behaviour intact.
- Isolate preferences, caches, pasteboards, fixtures and output. Use synthetic
  data for destructive actions, network state, private media and credentials.
  Keep captures local. Avoid overwriting baselines or capturing unrelated data.

## Drive the real UI

Dispatch events to the app's controls or feed its real event loop scripted
input. Verify the model, selection, responder and layout as appropriate. A direct
call to a hover handler verifies its appearance but leaves hit testing unproven.
Exercise entry, the requested state and exit. Include narrow windows, alternate
themes or scale factors when those can expose the bug.

Wait for the actual data, layout, fonts, render pass and GPU completion with
a bounded timeout. Use a controlled clock for animation. Fail with the last
known state if readiness never arrives. Where supported, assert during the run
that no window became visible or acquired desktop focus.

## Choose the capture source

- **AppKit and Rust with AppKit** — Suppress activation, ordering, hotkeys and
  automatic sheets before startup. Set up the real view hierarchy, lay it out
  and draw it into a bitmap at backing scale. For missing layers, table headers,
  or a working command, read [Bonbon](cases/bonbon.md).
- **SwiftUI** — Try ImageRenderer with explicit proposed size, scale, theme
  and model. For AppKit-backed or environment-dependent content, host the view
  in an offscreen NSHostingView and supply the missing environment. Check for
  placeholder rectangles and missing platform views.
- **Rust, egui, wgpu, Metal and custom renderers** — Trace the production frame
  through text, icons, clips, callbacks and overlays. Redirect its final pass
  to a readable texture. An intermediate blur target or state replay can omit
  most of the UI. Match logical size, pixel scale, colour space and alpha.
  Apply font and texture updates before painting. Resolve multisampling before
  copying. Wait for completion, strip row padding and check BGRA/RGBA order.
  For video or GPU-backed views, use a known frame and verify composition.
- **Web, Electron and other toolkits** — Use the existing headless runner or
  offscreen platform backend with an isolated profile. Capture the page or app
  surface after fonts, images and layout settle. Check native dialogs and
  secondary windows separately. Never attach to a personal browser for fixtures.

## Verify the evidence

Use a fresh output directory per run. Check exit status and every expected
state. Inspect the full image and a native-resolution crop of the affected
area using an image viewer. Look for missing layers, stale frames, doubled
insets, clipping, incorrect scale, and mismatched baselines. Compare against
the supplied design or a matched before image. Check exact geometry in logical
units and visual alignment in backing pixels.

The optional [PNG checker](scripts/check_frames.py) uses Python 3 and ImageMagick 7.
Run from this skill's directory with absolute capture paths. List every expected
file explicitly so a missing file cannot disappear from a shell glob.

```sh
python3 scripts/check_frames.py --size 1960x1312 --distinct "$run/idle.png" "$run/focus.png"
```

Use --since with a marker file created before the run if reusing a directory.
Use --region WIDTHxHEIGHT+X+Y in backing pixels to check differences in a
specific control. Use --distinct only where pixels should differ. A changing
timer can make identical controls look different in a whole-frame comparison.
When ImageMagick is absent, use the project's image decoder and equivalent checks.
Pixel variation alone cannot prove a correct render.

## Before saying it cannot be done

Check whether a hidden host, test renderer, existing export path or isolated
component can verify the requested behaviour. For registration or GPU failures,
check the runtime and permitted graphical session before retrying. Keep the same
offscreen constraints when requesting additional execution permission. If the
remaining check genuinely needs visible interaction, finish independent checks
and explain that boundary before asking to interrupt the user.

Report what ran, what was visually inspected and what remains unverified. Link
representative captures. Keep screenshots and GPU readbacks out of performance
runs. Offscreen checks cannot establish live input latency, system shortcut
delivery, compositor behaviour or real window activation.
