#!/bin/sh
# After Edit/Write: format the one file that changed, so fmt never fails a check. Silent, never blocks.
input=$(cat)
file=$(printf '%s' "$input" | sed -n 's/.*"file_path"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1 | sed 's/\\\\/\//g')
[ -n "$file" ] && [ -f "$file" ] || exit 0
case "$file" in
  *.rs) rustfmt --edition 2024 "$file" >/dev/null 2>&1 ;;
  *.luau) command -v stylua >/dev/null 2>&1 && stylua "$file" >/dev/null 2>&1 ;;
  *.toml) command -v taplo >/dev/null 2>&1 && (cd "${CLAUDE_PROJECT_DIR:-.}" && taplo fmt "$file" >/dev/null 2>&1) ;;
esac
exit 0
