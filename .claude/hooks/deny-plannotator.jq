def without_heredoc_bodies:
  gsub("<<-?[ \\t]*['\"]?(?<tag>\\w+)['\"]?(?<rest>[^\\n]*)\\n(?:.|\\n)*?\\n[ \\t]*\\k<tag>(?=\\n|$)"; "\(.rest)");

def without_quoted_strings:
  gsub("\"(?:[^\"\\\\]|\\\\.)*\""; "") | gsub("'[^']*'"; "");

def runs_plannotator:
  test("(?:^|[\\n;&|({`]|\\$\\()\\s*(?:(?:then|do|else|if|while|until|exec|command|env|time|!)\\s+)*(?:[A-Za-z_]\\w*=\\S*\\s+)*(?:[^\\s;&|()`]*/)?plannotator(?=[\\s;&|)`]|$)");

def redirect_reason:
  "plannotator is not used in the obelus repo: every user review here goes through the requesting-user-review skill. Map the call: `plannotator annotate [flags] <file>` → file <file> as a document; `plannotator review` → file a code review. requesting-user-review handles `changes_requested` (plannotator's `annotated`) itself until the decision is `approved` or `dismissed`; route only that final decision the calling skill's way. See \"User reviews go through obelus\" in CLAUDE.md.";

if .tool_input.command // "" | without_heredoc_bodies | without_quoted_strings | runs_plannotator
then
  {
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: "deny",
      permissionDecisionReason: redirect_reason
    }
  }
else
  empty
end
