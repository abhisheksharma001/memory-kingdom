f="$HOME/.claude/settings.json"; fp() { jq -S 'del(.hooks.SessionStart)' "$1" | shasum -a 256 | cut -c1-16; }
if jq -e '[.hooks.SessionStart[]?.hooks[]? | (.command // "")] | any(endswith("/fieldjay-coding"))' "$f" >/dev/null; then echo "already installed"; else
B="$f.bak-f51-5-$(date +%Y%m%d-%H%M%S)"; cp -p "$f" "$B" && echo "backup: $B"
tmp=$(mktemp) && jq --arg bin "$HOME/.fieldjay/bin/fieldjay-coding" \
  '.hooks.SessionStart = ((.hooks.SessionStart // []) + [{"matcher": "startup|resume|clear|compact", "hooks": [{"type": "command", "command": $bin, "args": ["due"], "timeout": 5, "statusMessage": "Fieldjay: due reminders"}]}])' \
  "$f" > "$tmp" && if [ "$(fp "$tmp")" = "$(fp "$f")" ]; then cat "$tmp" > "$f" && echo "hook installed"; else echo "refused: something other than hooks.SessionStart would change"; fi; rm -f "$tmp"; fi
