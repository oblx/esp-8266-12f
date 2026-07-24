#!/usr/bin/env bash
# Fail if workflow YAML hardcodes infra names / IPs / public git host strings.
# Patterns live here so workflow YAML stays free of the needles it bans.
set -euo pipefail
TARGET="${1:-.gitea/workflows}"
# shellcheck disable=SC2016
NEEDLES=(
	'github.com'
	'gaston'
	'sleipnir'
	'pochtli'
	'mjolnir'
	'quetzal'
	'192.168.'
	'10.'
)
fail=0
while IFS= read -r -d '' f; do
	for n in "${NEEDLES[@]}"; do
		if grep -Fn -- "$n" "$f" >/dev/null; then
			echo "hardcode '$n' in $f"
			grep -Fn -- "$n" "$f" || true
			fail=1
		fi
	done
done < <(find "$TARGET" -type f \( -name '*.yml' -o -name '*.yaml' \) -print0)
exit "$fail"
