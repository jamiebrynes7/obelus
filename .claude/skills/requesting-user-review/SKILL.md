---
name: requesting-user-review
description: Use whenever work in this repo needs the user's review — a code review of a change, or annotations on a document (a spec, a ticket breakdown, an acceptance page). Files it in the obelus queue, waits for the user's decision, and handles each annotation.
---

# Requesting User Review

The user reviews in Obelus.app. You file a session, wait for the decision in the background, then act on it. A session's content is snapshotted when you file it: to show the user a newer version, file a new session.

## File the session

**A code change:**

```bash
obelus review --title "<what is under review>" [--base origin/main] --description-file <file>
```

- The caller says which diff to file. Without `--base`, the diff is the working tree, untracked files included, against `HEAD`: the uncommitted change only. With `--base origin/main`, it is the working tree against the merge-base with `origin/main`: everything on the branch, committed or not.
- The title names the change so it stands apart in the queue: for a bean, `<bean-id>: <bean title>`.
- Write the description to `f=$(mktemp -d)/description.md`, outside the repo, and pass `--description-file "$f"` in the same shell command. Do not use `mktemp -t <prefix>`: the devShell's GNU `mktemp` rejects it and prints nothing, so the description lands in the repo as `.md` and is filed as part of the diff. The description is markdown the user reads above the diff: what changed and why, and where to start reading. Leave `--description-file` off only when the diff explains itself.
- The description describes; it does not ask. The user can annotate diff lines but not the description, and an approval does not wait on it, so settle any question with the user before filing.

**A document:**

```bash
obelus annotate --title "<what is under review>" <file.md>
```

Local images the document references (paths, not URLs) are filed with it, as they are at filing time.

Either command prints `{"id": "…"}` and exits once the session is stored. It does not wait.

## Wait for the decision

Run `obelus wait <id> --timeout 115m` as a **background** command with the shell tool's longest timeout (7200000 ms in Claude Code), and end your turn; you are notified when it exits. Do not poll it, and do not run it in the foreground: the user may take hours. If it exits `3` (it prints `"status": "pending"`), or the harness stopped it, the user has not decided yet: run the same `wait` again. The decision is stored, so nothing is lost by waiting again.

When it exits `0`, its output is the decision JSON:

```json
{
  "id": "ob-…",
  "decision": "approved" | "changes_requested" | "dismissed",
  "decided_at": "…",
  "comment": "optional overall comment",
  "annotations": [ … ]
}
```

Each annotation has a `comment` and a `quote` (the anchored text verbatim, which finds the spot if line numbers have moved since filing) and is anchored one of two ways:

- **A diff range:** `old`, `new` or both, each `{ "file", "lines": [first, last] }`, the lines on that side of the diff.
- **A document block:** `file` and `lines`, the source lines of the block. It may be narrowed:
  - by `columns: [first, last]` to a single table cell, or
  - by `image` (the image's path as the document wrote it, relative to the directory of `file`) and `region: [x, y, width, height]` in the image's own pixels to part of an image. To see what the annotation is about, crop a copy of the image to the region (`sips --cropOffset <y> <x> -c <height> <width>` on a copy in a temp directory) and read the crop. The file on disk may have changed since filing; the annotation is about the image as filed.

## Act on the decision

**`changes_requested`.** If it carries no annotations and no comment, there is nothing to act on: ask the user what they want changed instead of filing again. Otherwise triage every annotation, and the overall `comment` if there is one:

1. Open what it anchors to and triage it as **Confirmed**, **Partly**, **Not a bug** or **Intended**, with evidence (file:line and what the code or text actually does).
2. For each Confirmed or Partly item, make the change. For the rest, say why not.
3. Report the triage to the user, then file a **new** session for the revised work and wait again. Repeat until the decision is `approved` or `dismissed`.

**`approved`.** Handle any annotations and comment the same way (approve-with-nits), then carry on as approved. Do not file again.

**`dismissed`.** Report it and return. The skill that asked for the review decides what a dismissal means.

## When obelus fails

Filing (`review`, `annotate`):

| Exit | Meaning | What to do |
|---|---|---|
| `1` | Local, the failure is on the caller's side: an empty diff, a missing, unreadable or blank file, a bad local image reference, an empty title, content too large | Fix the call. An empty diff means nothing to review: say so and return. |
| `2`, "cannot connect to obelusd" with a sandbox hint | A sandbox denied the socket | Re-run the same command with permission to reach the socket. |
| `2`, anything else ("obelusd is not running", a protocol error) | The daemon is down or mismatched | Stop and tell the user, with obelus's message. |

Waiting (`wait`):

| Exit | Meaning | What to do |
|---|---|---|
| `3`, or stopped by the harness | Still pending | Run the same `wait` again. |
| `2`, "cannot connect to obelusd" with a sandbox hint | A sandbox denied the socket | Re-run with permission to reach the socket. |
| `2`, unknown session | The id is wrong | Check it against what filing printed, and wait on the right one. |
| `2`, anything else | The daemon restarted or did not reply | Re-run `wait` once. If it fails again, stop and tell the user, with obelus's message. |

Never fall back to plannotator.
