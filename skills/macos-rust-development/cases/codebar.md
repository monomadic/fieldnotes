# CodeBar list selection and code blocks

**Problem.** CodeBar's list selected whatever the pointer crossed. Once search
gained a preview panel beside the list, that changed the preview by accident.
The preview also ran tool output together as Markdown prose.

**Setup.** 2026-12-29, Apple M4 Pro, macOS 26.5, Rust with objc2-app-kit 0.3.2.
A custom-drawn NSView list in a nonactivating NSPanel, an NSTextField for
search and an NSTextView with a layout manager (TextKit 1) for the preview.

**What worked.**

- Remove the mouse tracking area and the selection change on scroll. The first
  click selects and a click on the selected row opens it. Suggestions still
  complete on one click.
- After a click on a result, mark the list as focused so Return, the arrow keys
  and Escape match what is on screen.
- Before completing a clicked suggestion, focus the field again and move the
  caret to the end. The completion edits through `currentEditor`, which needs
  the field to be focused.
- Codex approval reviews store tool calls as text such as
  `[9] tool exec call: …`, one per content block. Match that prefix and keep the
  body literal. Markdown joins its lines and removes backticks.
- Render each content block separately. When formatting would hide a search
  match, only that block falls back to its source.

**What failed.**

- An `NSTextBlock` with padding but no content width drew one character per
  line. The unit tests and UI assertions passed. Only the screenshot showed it.
  A 100 percent content width fixed it.
- Six-point block margins were filled with the background colour, so the box
  touched its heading. Paragraph spacing on the heading made the gap instead.
- Focusing the field selected the whole query. The next typed text replaced it.
  Sending a mouse event and then typing in the offscreen check exposed this.

The checks ran offscreen with in-process events. Live clicks in the visible
panel were not tested. One offscreen run exited early with no output and the
cause is unknown. 25 repeat runs passed.

**Source.** CodeBar commit `505ed0d`: `click` in `src/ui.rs`, `render_preview`
in `src/ui/preview.rs`, `tool_entry` in `src/history/markdown.rs` and the events
in `src/ui/offscreen.rs`.
