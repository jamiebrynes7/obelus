#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
base="${1:-main~40}"

direnv exec . cargo build --release --workspace --bins
bin="$PWD/target/release"

OBELUS_HOME="$(mktemp -d /tmp/obelus-rows.XXXXXX)"
export OBELUS_HOME

"$bin/obelusd" >"$OBELUS_HOME/obelusd.log" 2>&1 &
daemon=$!
trap 'kill "$daemon" 2>/dev/null || true; wait "$daemon" 2>/dev/null || true; rm -rf "$OBELUS_HOME"' EXIT

until [ -S "$OBELUS_HOME/obelusd.sock" ]; do
  kill -0 "$daemon"
  sleep 0.1
done

git diff "$base" HEAD -- crates | "$bin/obelus" review --title "Large review: $base to HEAD" --patch -

echo "Cmd+Shift+D switches between the old and new code rows. Quit the app to end the demo."
"$bin/obelus-app"
