#!/usr/bin/env bash
set -euo pipefail

readonly label="sh.jb7.obelus.notifications-smoke"
readonly lsregister="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
readonly startup_patience_seconds=30
readonly prompt_patience_seconds=600
readonly click_patience_seconds=600

click=false
case "${1:-}" in
  "") ;;
  --click) click=true ;;
  *)
    echo "usage: $0 [--click]" >&2
    exit 2
    ;;
esac

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
work="$(mktemp -d /tmp/obelus-smoke.XXXXXX)"
domain="gui/$(id -u)"
home="$work/home"
log="$work/obelusd.log"
app=""

launchd_obelus_home="$(launchctl getenv OBELUS_HOME || true)"

restore_launchd_obelus_home() {
  $click || return 0
  if [[ -n "$launchd_obelus_home" ]]; then
    launchctl setenv OBELUS_HOME "$launchd_obelus_home"
  else
    launchctl unsetenv OBELUS_HOME
  fi
}

clean_up() {
  launchctl bootout "$domain/$label" 2>/dev/null || true
  restore_launchd_obelus_home
  [[ -z "$app" ]] || "$lsregister" -u "$app" || true
}
trap clean_up EXIT

fail() {
  echo "FAIL: $1" >&2
  echo "obelusd log ($log):" >&2
  cat "$log" >&2 2>/dev/null || true
  exit 1
}

logged() {
  grep -qE "$1" "$log" 2>/dev/null
}

last_exit_code() {
  local job
  job="$(launchctl print "$domain/$label" 2>/dev/null)" || return 0
  grep -qx $'\tstate = not running' <<<"$job" || return 1
  sed -n $'s/^\tlast exit code = //p' <<<"$job"
}

wait_for() {
  local what="$1" patience="$2"
  shift 2
  local deadline=$((SECONDS + patience))
  local exit_code
  until "$@"; do
    ! exit_code="$(last_exit_code)" || fail "obelusd exited (last exit code: ${exit_code:-unknown})"
    ((SECONDS < deadline)) || fail "timed out after ${patience}s waiting for $what"
    sleep 1
  done
}

package="$(nix build "$repo#default" --no-link --print-out-paths)"
app="$package/Applications/Obelus.app"
"$lsregister" -f "$app"

cat >"$work/agent.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>$label</string>
  <key>ProgramArguments</key><array><string>$app/Contents/MacOS/obelusd</string></array>
  <key>RunAtLoad</key><true/>
  <key>EnvironmentVariables</key>
  <dict>
    <key>OBELUS_HOME</key><string>$home</string>
    <key>OBELUS_LOG</key><string>info</string>
  </dict>
  <key>StandardOutPath</key><string>$log</string>
  <key>StandardErrorPath</key><string>$log</string>
</dict>
</plist>
PLIST

launchctl bootout "$domain/$label" 2>/dev/null || true
launchctl bootstrap "$domain" "$work/agent.plist"
wait_for "obelusd to listen" "$startup_patience_seconds" logged "listening"

printf '# Notification smoke\n\nFiled by %s.\n' "$0" >"$work/smoke.md"
filed="$(OBELUS_HOME="$home" "$package/bin/obelus" annotate --title "obelus notification smoke" "$work/smoke.md")"
session="$(sed -n 's/.*"id":"\([^"]*\)".*/\1/p' <<<"$filed")"
[[ -n "$session" ]] || fail "could not read a session id from: $filed"

echo "filed $session; allow the notification prompt if macOS shows one"
settled() {
  logged "(posted|failed to post) a notification session=$session "
}
wait_for "obelusd to post or fail to post for $session" "$prompt_patience_seconds" settled
logged "posted a notification session=$session authorization=authorized" ||
  fail "obelusd did not post for $session with notifications authorized"

echo "PASS: obelusd posted the notification for $session with notifications authorized"

$click || exit 0
launchctl setenv OBELUS_HOME "$home"
echo "click the notification for $session; Obelus should open on that session"
wait_for "obelusd to open the url for $session" "$click_patience_seconds" \
  logged "opened a session url session=$session url=obelus://session/$session"
echo "PASS: obelusd opened obelus://session/$session; check Obelus shows that session, then press return"
read -r
