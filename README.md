# fieldnotes

What building my apps has taught me, written for the agents that work on the
next one.

Agents start every project knowing the textbook and none of the history. They
set up a repository their own way, or say "this is as optimised as it gets" or
"this can't be reverse engineered" about something that has already been done.
fieldnotes keeps the method and the evidence in one place, so neither dies with
the project it came from.

## Topics

Each topic is a skill: a folder an agent loads only when the work calls for it.
Linked topics are written. The others are planned.

| Skill | Use it when | Covers |
|---|---|---|
| `new-rust-app` | starting a repository | repo conventions, figleaf for graphics, how to write AGENTS.md, a CLAUDE.md that links it |
| [`macos-rust-development`](skills/macos-rust-development/SKILL.md) | implementing macOS windows, lists, text or graphics in Rust | fullscreen in the current Space with winit or AppKit, Tahoe shadows and window restoration, click selection beside a preview, code blocks in NSTextView, native Metal draws inside a Figleaf pass |
| [`macos-app-bundle`](skills/macos-app-bundle/SKILL.md) | packaging a Rust .app, adding Update to its Dock menu or fixing a white icon border | cargo bundle, local installs, dock-update, Finder custom icons and signing |
| [`headless-ui-testing`](skills/headless-ui-testing/SKILL.md) | testing app interactions or checking a UI against a design | offscreen rendering, screenshot checks and a native macOS case |
| [`rust-ios`](skills/rust-ios/SKILL.md) | porting a Rust desktop app to iPad or iPhone | [Cargo packaging template](skills/rust-ios/template), signing, UIKit scenes, Files and hardware decoding |
| `plugin-system` | an app actually needs plugins | how I design plugin systems |
| [`gpu-optimisation`](skills/gpu-optimisation/SKILL.md) | model inference on a GPU is too slow, or is said to be at its limit | the method, what worked and what failed, with measurements from four cases |
| `reverse-engineering` | a format, binary or model has to be understood | techniques that worked, and what they recovered |

## Layout

```
AGENTS.md                    how agents use and update this repo
CLAUDE.md                    links AGENTS.md
skills/<topic>/SKILL.md      the method, short enough to read in full
skills/<topic>/template/     files to copy into a new project
skills/<topic>/cases/*.md    the evidence: one past piece of work per file
```

An agent sees only a skill's name and description until it needs the skill. It
then reads `SKILL.md`, and opens a case when it needs the detail.

## Using it

**In any project, by hand.** Point the agent at the file:

> Read ~/src/fieldnotes/skills/gpu-optimisation/SKILL.md before you start.

**For all local projects.** Run the [installer](install.sh) from this checkout
to link each skill into Codex and Claude Code.

```sh
./install.sh
```

The links in `~/.agents/skills` and `~/.claude/skills` point back to this
checkout. Edits apply through the links. Run the installer again after adding
a skill. It leaves existing links to the same skill alone. If another file,
directory or link occupies a name, it reports the conflict, installs the
remaining skills and exits with status 1.

## Adding to it

When a piece of work teaches something the next project would want, ask the
agent that did it:

> Record what we learned here in ~/src/fieldnotes, following its AGENTS.md.
