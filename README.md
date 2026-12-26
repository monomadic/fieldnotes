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
| [`macos-app-bundle`](skills/macos-app-bundle/SKILL.md) | packaging a Rust .app or fixing a white icon border | cargo bundle, safe local installs, Finder custom icons and signing |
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

**Automatically, on this Mac.** Once a skill exists, link it from the root of
this repo so Claude Code finds it in every project:

```sh
mkdir -p ~/.claude/skills
for d in "$PWD"/skills/*/; do ln -sfn "${d%/}" ~/.claude/skills/; done
```

Edits here then apply everywhere; run it again after adding a skill. Codex
looks in `~/.agents/skills` instead; linking there the same way is untested.
Cloud sessions see neither folder.

## Adding to it

When a piece of work teaches something the next project would want, ask the
agent that did it:

> Record what we learned here in ~/src/fieldnotes, following its AGENTS.md.
