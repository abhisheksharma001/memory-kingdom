f="$HOME/.claude/settings.json"; fp() { jq -S 'del(.hooks.SessionStart)' "$1" | shasum -a 256 | cut -c1-16; }
if jq -e '[.hooks.SessionStart[]?.hooks[]? | (.command // "")] | any(startswith("printf '"'"'FAUNA canary"))' "$f" >/dev/null; then echo "canary already installed"; else
B="$f.bak-f51-5-$(date +%Y%m%d-%H%M%S)"; cp -p "$f" "$B" && echo "backup: $B"
NONCE=$(openssl rand -hex 4); echo "nonce: $NONCE   (write it down)"
tmp=$(mktemp) && jq --arg cmd "printf 'FAUNA canary $NONCE source=%s\\n' \"\$(/usr/bin/jq -r .source)\"" \
  '.hooks.SessionStart = ((.hooks.SessionStart // []) + [{"matcher": "startup|resume|clear|compact", "hooks": [{"type": "command", "command": $cmd, "timeout": 5}]}])' \
  "$f" > "$tmp" && if [ "$(fp "$tmp")" = "$(fp "$f")" ]; then cat "$tmp" > "$f" && echo "canary installed"; else echo "refused: something other than hooks.SessionStart would change"; fi; rm -f "$tmp"; fi
