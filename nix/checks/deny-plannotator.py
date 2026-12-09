import json
import os
import subprocess
import sys

DENIED = [
    "plannotator annotate --gate --json docs/specs/x.md",
    "plannotator review",
    "plannotator",
    "cd x && plannotator review",
    "cd x; plannotator review",
    "echo a | /nix/store/abc/bin/plannotator annotate f",
    "x=$(plannotator review)",
    "x=`plannotator review`",
    "(plannotator)",
    "{ plannotator review; }",
    "if true; then plannotator review; fi",
    "FOO=1 plannotator review",
    "env plannotator review",
    'echo "it\'s" && plannotator review',
    "cat <<EOF\nbody\nEOF\nplannotator review",
    "cat <<EOF | plannotator annotate -\nbody\nEOF",
]

ALLOWED = [
    "cargo test --workspace",
    "rg plannotator .claude",
    "ls plannotator/",
    "cat plannotator.md",
    'git commit -m "redirect plannotator calls"',
    'git commit -m "x (plannotator review) y"',
    "git commit -m 'a; plannotator review'",
    'grep -n "approved\\|plannotator annotate" f',
    'echo "see `plannotator review`"',
    "git commit -F - <<'EOF'\nplannotator annotate is redirected\nEOF",
    "cat > doc.md <<EOF\n  plannotator review\nEOF",
    'git commit -m "$(cat <<\'EOF\'\nplannotator review\nEOF\n)"',
]


def hook_command(settings_path):
    with open(settings_path) as settings:
        [entry] = json.load(settings)["hooks"]["PreToolUse"]
    assert entry["matcher"] == "Bash", f"hook matches {entry['matcher']!r}, not Bash"
    [hook] = entry["hooks"]
    return hook["command"]


def decision(command, project_dir, shell_command):
    payload = json.dumps({"tool_name": "Bash", "tool_input": {"command": command}})
    result = subprocess.run(
        ["sh", "-c", shell_command],
        input=payload,
        capture_output=True,
        text=True,
        env={**os.environ, "CLAUDE_PROJECT_DIR": project_dir},
    )
    if result.returncode != 0:
        sys.exit(f"hook failed on {command!r} (exit {result.returncode}): {result.stderr}")
    if not result.stdout.strip():
        return "allow"
    output = json.loads(result.stdout)["hookSpecificOutput"]
    assert output["hookEventName"] == "PreToolUse"
    assert "requesting-user-review" in output["permissionDecisionReason"]
    return output["permissionDecision"]


def main(project_dir):
    shell_command = hook_command(os.path.join(project_dir, ".claude", "settings.json"))
    failures = [
        f"{expected}: {command!r} was {actual}"
        for expected, commands in (("deny", DENIED), ("allow", ALLOWED))
        for command in commands
        if (actual := decision(command, project_dir, shell_command)) != expected
    ]
    if failures:
        sys.exit("\n".join(failures))


main(sys.argv[1])
