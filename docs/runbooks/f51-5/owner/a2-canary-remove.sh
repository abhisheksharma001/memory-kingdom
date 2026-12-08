f="$HOME/.claude/settings.json"; fp() { jq -S 'del(.hooks.SessionStart)' "$1" | shasum -a 256 | cut -c1-16; }
B="$f.bak-f51-5-$(date +%Y%m%d-%H%M%S)"; cp -p "$f" "$B" && echo "backup: $B"
tmp=$(mktemp) && jq 'if .hooks.SessionStart then .hooks.SessionStart |= map(select(any(.hooks[]; (.command // "") | startswith("printf '"'"'FAUNA canary")) | not)) | (if .hooks.SessionStart == [] then del(.hooks.SessionStart) else . end) else . end' "$f" > "$tmp" \
  && if [ "$(fp "$tmp")" = "$(fp "$f")" ]; then cat "$tmp" > "$f" && echo "canary removed"; else echo "refused: something other than hooks.SessionStart would change"; fi; rm -f "$tmp"
jq -e '[.hooks.SessionStart[]?.hooks[]? | (.command // "")] | any(startswith("printf '"'"'FAUNA canary"))' "$f" >/dev/null && echo "STILL PRESENT" || echo "no canary left"
