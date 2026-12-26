# fieldnotes

fieldnotes exists so that what one project learned reaches the agents working
on the next. README.md lists the topics and how skills are installed. This file
is how to use the notes and how to add to them.

## Using the notes

- Read the `SKILL.md` for the task, then only the cases it points to.
- The project's own AGENTS.md and the user's instructions win over anything
  here. Say so when they conflict.
- A case is evidence from one machine, version and date. Check that it still
  holds before relying on it.
- Before you tell the user something is impossible or already optimal, read the
  matching skill and its cases. Then say what you tried, what you measured and
  what is left untried. "I found no way" and "there is no way" are different
  claims.

## What belongs here

- Knowledge that would help a different project. Facts about one project stay in
  that project's repo.
- Things an agent would not already know or would get wrong. Leave out textbook
  material.
- Lessons from finished work. Do not write a skill in advance from general
  knowledge; a planned topic stays in the README table until there is something
  real to put in it.
- Files that get copied into new projects belong in a template or a script, not
  pasted into prose.

Extend an existing skill before adding a new one.

## Writing a skill

`skills/<topic>/SKILL.md` starts with frontmatter:

```yaml
---
name: gpu-optimisation
description: What it covers, and the situations that should make an agent load it.
---
```

- `name` matches the folder. The description is all an agent sees when deciding
  whether to load the skill, so name the situations, including the moment it is
  about to give up. If a skill applies only sometimes, say when it does not.
- Keep `SKILL.md` under 500 lines. It holds the method; detail goes in `cases/`,
  linked with a line on when to open each one.
- Mark which statements are rules and which are the user's preferences. Give the
  reason for each, so an agent can judge a case the rule did not foresee.
- For topics where agents give up early, include a "Before you say it can't be
  done" checklist of concrete things to try.

## Writing a case

One file per piece of work, `skills/<topic>/cases/<short-name>.md`:

- **Problem:** what was wanted, and what made it look impossible or finished.
- **Setup:** date, hardware, OS and the versions that matter.
- **What worked:** the steps, with before and after numbers and how they were
  measured.
- **What failed:** each dead end and why it failed, so nobody repeats it and
  somebody can retry it when the reason goes away.
- **Source:** the repo and commit it came from.

## Keep it honest

- Evidence, not encouragement. "It was done before" needs the case that shows it.
- Never invent or round up a result. Label anything unmeasured or remembered as
  such.
- Correct or delete a note that turns out to be wrong. Do not add a second note
  that contradicts it.

## Never commit

- Model weights or vendor files, original or derived. Topaz-derived weights and
  model files never leave this computer. Describe the technique and point to
  where the data lives.
- Vendor binaries, or code copied out of them.
- Keys, tokens or personal data.
- Captures, renders and other bulky output. This repo is text.

## Finishing a change

- Update the topics table in README.md when a skill is added, renamed or removed.
- Check that every relative link resolves.
- Commit when the change is done. Do not add a remote or push unless the user
  asks.
