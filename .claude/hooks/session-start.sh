#!/bin/sh
# Prints a small orientation block at session start, so a session needn't spend calls finding its bearings.
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
echo "== docs/STATUS.md (Now and Waiting; read the rest only if needed)"
awk '/^## Open branches/{exit} NR>2' docs/STATUS.md 2>/dev/null
n=$(grep -l "^status: playtest" docs/plans/*.md 2>/dev/null | wc -l | tr -d " ")
if [ "${n:-0}" -ge 3 ]; then echo "== WIP LIMIT: $n plans wait for play sign-off; no new feature until bundled (/playtest) or lifted (docs/tech/workflow.md)"; fi
echo "== git: $(git branch --show-current 2>/dev/null), $(git rev-list --count @{u}..HEAD 2>/dev/null || echo '?') commits ahead of upstream"
git status --short 2>/dev/null | head -20
git log --oneline -5 2>/dev/null
exit 0
