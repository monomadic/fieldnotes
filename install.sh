#!/bin/bash
set -eu

: "${HOME:?Set HOME before installing skills}"
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
result=0

for dir in "$HOME/.agents/skills" "$HOME/.claude/skills"; do
    mkdir -p "$dir"
    for skill in "$root"/skills/*; do
        [[ -f "$skill/SKILL.md" ]] || continue
        link="$dir/${skill##*/}"
        if [[ -L "$link" && "$link" -ef "$skill" ]]; then
            printf 'Already linked %s\n' "$link"
        elif [[ -e "$link" || -L "$link" ]]; then
            printf 'Skipping existing path %s\n' "$link" >&2
            result=1
        else
            ln -s "$skill" "$link"
            printf 'Linked %s\n' "$link"
        fi
    done
done

exit "$result"
