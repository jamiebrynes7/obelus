#!/usr/bin/env bash
# Shared state and helpers for the task-orchestrator scripts.
#
# The ledger lives under the git common dir rather than the working tree: it must
# survive the session that wrote it (so orphaned workspaces are recoverable) while
# never appearing in `git status` alongside the .beans claims it tracks.

set -euo pipefail

SkillDir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RepoRoot="$(git -C "$SkillDir" rev-parse --show-toplevel)"
GitCommonDir="$(git -C "$RepoRoot" rev-parse --git-common-dir)"
# rev-parse reports this relative to the repo root, not to the caller's cwd.
[[ "$GitCommonDir" = /* ]] || GitCommonDir="$RepoRoot/$GitCommonDir"
StateDir="$GitCommonDir/task-orchestrator"

Ledger="$StateDir/ledger.json"
# Children signal completion by dropping a file here. Paseo workspaces are linked
# worktrees of this repo, so every child resolves the same git common dir and sees
# the same directory — which is why the bus lives beside the ledger rather than in
# a daemon service. (`paseo chat`, the original bus, was removed in paseo 0.4.0.)
DoneDir="$StateDir/done"
SilentCount="$StateDir/silent-waits"

die() { echo "error: $*" >&2; exit 1; }
note() { echo "$*" >&2; }

init_state() {
  mkdir -p "$StateDir" "$DoneDir"
  [[ -f "$Ledger" ]] || echo '[]' > "$Ledger"
  [[ -f "$SilentCount" ]] || echo 0 > "$SilentCount"
}

# ledger_get <bean-id> — the entry, or empty if absent.
ledger_get() { jq -c --arg b "$1" '.[] | select(.bean == $b)' "$Ledger"; }

ledger_put() {
  local tmp="$Ledger.tmp"
  jq --argjson e "$1" '. + [$e]' "$Ledger" > "$tmp" && mv "$tmp" "$Ledger"
}

# ledger_set <bean-id> <jq-assignment>
ledger_set() {
  local tmp="$Ledger.tmp"
  jq --arg b "$1" "map(if .bean == \$b then $2 else . end)" "$Ledger" > "$tmp" && mv "$tmp" "$Ledger"
}

# Claim ids held by entries still in flight — what reap rebuilds when they conflict with the refreshed main.
inflight_claims() { jq -r '.[] | select(.status == "in-flight") | .claims[]' "$Ledger"; }

# Restore a bean's file from HEAD, index included: a conflicted claims reapply in reap
# leaves claims staged. Beans are <id>--<slug>.md, so a bare <id>.md pathspec
# silently matches nothing.
release_claim() {
  local id="$1" f
  for f in "$RepoRoot"/.beans/"$id"--*.md; do
    [[ -e "$f" ]] && git -C "$RepoRoot" restore --staged --worktree --source=HEAD -- "$f"
  done
}
