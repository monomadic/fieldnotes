# Bonbon desktop verification

## Problem and setup

A visible test suite repeatedly activated the file browser and opened panels.
On 2026-12-28 the Rust and AppKit app ran on arm64 macOS 26.5 in a logged-in
graphical session. A 980 × 656 point window produced 1960 × 1312 pixel PNGs.

## Reproduce

From the Bonbon repository, check the current packaging script first. These
commands used the local source folder as a nonempty fixture.

```sh
./package.zsh &&
run=$(mktemp -d "$PWD/target/ui.XXXXXX") &&
TOWER_TEST=1 TOWER_TEST_VISIBLE=0 TOWER_TEST_SCREENSHOTS="$run" \
  target/release/Bonbon.app/Contents/MacOS/Bonbon "$PWD/src"
```

The test launch prohibited activation and skipped global shortcut registration.
The harness sent events to controls, retained the jump palette without showing
it, and checked window visibility, application activation and hotkey state.
The visible path separately exercises activation, system shortcuts, sheets
and previews. Keep it opt-in.

## Capture failures and fixes

- A hidden window skipped drawing. Rendering the grid into a bitmap exercised
  its draw path. For whole windows the cached view and layer captures still
  omitted most controls. Several different states produced identical PNGs.
- Draw the frame view with displayRectIgnoringOpacity:inContext: after layout
  in an NSGraphicsContext backed by a bitmap. Save and restore graphics state.
  The table scroll view still cleared most of the frame. Exclude it for that
  pass, restore it, and draw the table and header separately with clips and
  converted origins. The table's visible rectangle started at y = −23.
  Intersecting it with the bounds removed a duplicate 23-point gap.
- Verify in a crop. In the retained-search fixture, both occurrences in
  “Alpha alpha” and only the suffix in “beta ALPHA” should have amber text.
  The n and N keys change selection. Escape removes the colour.
- Inactive title buttons and selection can differ from a live window. Early
  AppKit registration can still abort in a restricted session. Defer UI work
  until the window exists and run with the required graphical session access.

## Source

Bonbon commits 7fe6eb1 (offscreen tests), 8ceb2f5 (eight distinct captures)
and 470ae9a (two additional retained-search states). Inspect src/window.m,
especially captureTestFrame, testNext and testHighlights, for working code.
