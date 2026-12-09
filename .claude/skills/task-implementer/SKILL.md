---
name: task-implementer
description: Use when asked to implement a bean, work on a bean, or pick up a task by its bean id (e.g. "implement obelus-abcd", "work on this bean"). Drives the full loop — read, validate, branch, implement, user acceptance of UI changes, subagent review, user code review, then land via a PR with auto-merge.
---

# Task Implementer

Implement a bean end-to-end: read it, confirm it is actually ready, build it, get it reviewed, and land it. The discipline that matters most here is **not skipping validation** — implementing a half-specified or blocked bean wastes work and produces the wrong thing. Surface problems to the user before writing code, not after.

Track progress through the steps below by keeping the bean's own todo items current as you go (`- [ ]` → `- [x]`).

## Step 1 — Read the bean

```bash
beans show --json <id>
```

Also pull the surrounding context, because a task rarely makes sense alone:

```bash
beans query --json '{ bean(id: "<id>") { title body status type priority parent { id title body status } children { id title status } blockedBy: blockedBy { id title status } } }'
```

Read the parent for intent and acceptance criteria, and note any children — a bean with children is usually a container and should not be implemented directly.

## Step 2 — Validate, and stop if anything is off

Check the bean against this list before touching code:

- **Scope is clear** — you can state what "done" looks like and what files/areas it touches.
- **Not blocked** — every `blockedBy` bean is `completed`, and no ancestor is blocked. The CLI's own `ready`/`next` logic respects this; an unfinished blocker means stop.
- **Status fits** — it is `todo` or `in-progress`, not `draft` (needs refinement), `completed`, or `scrapped`.
- **Internally consistent** — todo items, description, and parent intent do not contradict each other.
- **No stale assumptions** — references to code, files, or APIs in the bean still match reality. Verify the ones the work depends on.

If everything checks out, set the bean in-progress (`beans update <id> -s in-progress`) and continue.

**If anything is ambiguous, contradictory, blocked, or out of date — STOP.** Present the specific discrepancies to the user as a short list and ask how to resolve them. Do not guess and proceed, and do not silently "fix" the bean's intent. Resolving a discrepancy may mean editing the bean body, splitting it, or unblocking a dependency — let the user decide. Resume implementation only once the bean is coherent and unblocked.

## Step 3 — Branch

Implement on a dedicated branch, never directly on `main`. The branch tracks a **unit of work**, which is not always one bean:

- A standalone task, or an epic/feature you are landing as a single piece, gets its own branch named `<type>/<slug>` (e.g. `task/daemon-socket`) — use the bean's `slug` field from `beans show`.
- When the bean is one of several sibling tasks under a parent feature/epic meant to ship together, share the parent's branch rather than cutting a per-task branch — name it `<parent-type>/<parent-slug>` from the parent bean's fields. If that branch already exists, check it out and build on it; otherwise create it.

```bash
git checkout -b <type>/<slug>   # or `git checkout <existing-branch>` to join shared work
```

If you are already on the right non-`main` branch for this unit of work, stay on it.

## Step 4 — Implement

**Load the `coding-effectively` skill before writing any code** — invoke it via the Skill tool, do not merely recall it. This holds even when the bean spells out the code to write: a well-specified bean reads like transcription, which is precisely when the standards get skipped, and the judgment calls it does not cover (a missing bound, a test that cannot fail, a name that fights the surrounding code) are the ones that reach review.

**If the bean will change what obelus-app renders** — layout, styling, content, or a new or changed state — capture the `before` evidence now, before changing any code: pick or write the UI scenarios that show the change and render them into `target/ui-evidence/<bean-id>/before/`, as the **producing-ui-evidence** skill describes. Once code has changed there is no clean base left to render from.

Then follow the bean's plan and the repo's conventions (see the root and nearest `CLAUDE.md`). Check off each todo item on the bean as you complete it, so the bean reflects real progress:

```bash
beans update <id> --body-replace-old "- [ ] <item>" --body-replace-new "- [x] <item>"
```

**Write no comments.** This repo bans them in every file (see the root `CLAUDE.md`, "No comments"), and the `ast-grep` flake check fails on any. Put the reasoning in names, types, tests and the commit message; when code seems to need a comment, rename or extract until it does not.

Validate the way the repo expects: run the local validation command from the root `CLAUDE.md` ("Commands"), which mirrors what CI's `nix flake check` runs.

Do not move on with failing checks.

## Step 5 — User acceptance (when rendering changes)

Run this step only when the change alters what obelus-app renders: layout, styling, content, or new or changed states. Otherwise skip it, and record the skip and its reason in the PR body's `Acceptance:` line (e.g. `skipped (no rendering change)`).

The user accepts the rendered change before anyone reviews the code. Follow the **producing-ui-evidence** skill's "Before/after evidence and the acceptance pass" section, keyed by the bean id:

1. Render the scenarios captured in Step 4, plus any written for new screens, into `after/`. If the rendering change was not foreseen and nothing was captured, pick the scenarios now and follow the skill's rule for a missing `before/`.
2. Write the acceptance page from the bean's UI-relevant acceptance criteria.
3. Run the acceptance loop and route on its decision:
   - **approved** — handle any annotations as the skill describes, then continue to Step 6; the PR body records `Acceptance: approved`.
   - **changes_requested** — address every annotation and the overall comment, re-render `after/` if code changed, and file the page again, as the skill describes. Repeat until approved or dismissed.
   - **dismissed**, or an obelus failure the skill stops on — continue to Step 6; the PR body records `Acceptance: declined`, with obelus's message after a failure.

## Step 6 — Subagent review

Hand the change to fresh subagents rather than reviewing your own work — a second context catches what the implementing one rationalizes away. Two read-only passes, dispatched **in this order**:

1. **`ontological-reviewer`** (`subagent_type: ontological-reviewer`) — wraps the **ontological-review** skill in change mode as a read-only reviewer, so a finding stays the author's decision. Give it the diff scope for this bean. You are the worst-placed reader for this pass: you just invented these concepts, so you are the least likely to notice that the system already had a word for one of them.
2. **`code-reviewer`** (`subagent_type: code-reviewer`) — wraps the critical-code-reviewer discipline. Scope it to the diff for this bean and give it the bean's acceptance criteria so it checks intent, not just style.

Ontology first: its findings tend to produce renames and reuse of existing concepts, which the code review should see.

**Default to fixing on this branch.** A finding this branch caused, exposed or deepened is fixed here before landing, whatever tier or severity it carries — Suggestions included, and wherever the fix lands, even in a file the branch never opened. The code is open and the context is loaded, so the fix is cheap now; a follow-up bean makes a later session re-learn all of it, and the follow-ups that get filed are mostly gaps the filing change itself made. A finding leaves the branch for one of two reasons only: it would be just as true on `main` without this branch, or it needs a user decision (a spec change, a new wire code, a fix that reworks code this branch did not cause to be wrong). "Minor", "a hardening gap", "an edge case" and "the hazard shows up in another module" are not reasons. Ask the user about a decision-needing finding rather than filing it silently; the answer is often "do it here".

Triage the ontological findings by the tier the skill assigns them: fix **Introduced** and **Entrenched** items, asking about any whose fix reworks code this branch did not cause to be wrong. **Pre-existing** items are just as true on `main`: file them as follow-up beans and never block on them. An empty result is a normal outcome: most changes introduce no new concepts.

Triage the reviewer's findings by the same rule. A finding you judge wrong is asked about too, with your reason, so the user rather than you decides it does not apply.

Re-run the repo's validation after any fixes from either pass.

**Settle every finding before the user code review.** Each finding leaves this step fixed on this branch, filed as a follow-up, or answered by the user. When you are sure, decide it yourself. When you are not — it needs a user decision, or you judge it wrong — ask with `AskUserQuestion` once both passes are triaged (up to four questions per call), with the option you would choose first and marked recommended. Act on the answers and re-run validation. Never leave a question for the code review.

## Step 7 — User code review

Before committing, request a review from the user — the subagent checks the code, but only the user can confirm it matches what they actually wanted. File the uncommitted change as a code review with the **requesting-user-review** skill (no `--base`: earlier sibling tasks on a shared branch were already reviewed), titled `<bean-id>: <bean title>`, and address each annotation as it describes. The description reports what you asked at Step 6 and what the user decided, and asks nothing. Re-run the repo's validation after any changes.

Treat this as a gate: do not commit until the user approves. If the user dismisses the review, stop and ask them how to proceed.

## Step 8 — Mark done, roll up finished ancestors, and commit

Only when every todo item on the bean is checked and both reviews are resolved:

1. Add a `## Summary of Changes` section describing what was done, and set the bean completed:

   ```bash
   beans update <id> -s completed --body-append "## Summary of Changes

   <what changed and why>"
   ```

2. **Roll up finished ancestors.** A feature/epic is a container whose job is done once its children are, so finishing this bean may finish its parent. Walk up the parent chain: whenever every child of an ancestor is now terminal (`completed`/`scrapped`), complete that ancestor too — with its own one-line `## Summary of Changes` — and keep going up until you hit an ancestor that still has unfinished children, then stop. Doing this now lands the parent's status change **in this PR**; deferring it strands a bean edit that then has to reach `main` on its own (which branch protection blocks).

   ```bash
   beans query --json '{ bean(id: "<parent-id>") { children { status } } }'   # all terminal?
   beans update <parent-id> -s completed --body-append "## Summary of Changes

   <one line: every child landed; what the feature/epic delivered>"
   ```

   Judgment at the top of the chain: if an ancestor (usually an epic) carries acceptance criteria beyond "children done", or its children mostly `scrapped`, leave it and flag it for the user rather than auto-completing.

3. **File follow-up beans now, before committing.** Only what Step 6 lets leave the branch gets a bean here: findings just as true on `main`, findings the user sent to a follow-up at Step 6, and anything the user code review (Step 7) sent to one. Filing before the commit means the bean file lands in *this* PR alongside the change that spawned it. A follow-up filed after the PR merges strands a bean edit that then has to reach `main` on its own (which branch protection blocks) and divorces the follow-up from the context that motivated it. Reference the spawning bean id in the new bean's body; the PR's `Follow-ups:` line (Step 9) supplies the reverse link.

4. Commit **the code changes plus every bean file you touched — this bean, any rolled-up ancestors, and any follow-up beans filed above — together** in one commit on the branch. Bean state and the code it describes must never drift apart, and the follow-ups a change spawns belong in that change's PR. Follow the repo's commit convention (see the root `CLAUDE.md`): `<area>: <imperative summary>` with a `Bean: <id>` trailer in the body.

## Step 9 — Open a PR and land it

Invoking this skill on a bean is the request to land it; the user acceptance in Step 5 and the user code review in Step 7 are the human gates, so you do not need to ask again before opening the PR.

1. Push the branch and open a PR back into `main`. Write a real title and body rather than relying on `--fill`:

   ```bash
   git push -u origin <branch>
   gh pr create --base main --title "<area>: <summary>" --body "$(cat <<'PRBODY'
   <what changed and why>

   Completes: <this bean id, plus any ancestors rolled up in Step 8>
   Follow-ups: <ids of every follow-up bean filed, or "none">
   Acceptance: <approved | declined [(<reason>)] | skipped (<reason>)>
   PRBODY
   )"
   ```

2. Enable auto-merge (rebase) with branch cleanup, so the PR rebases onto `main` once required checks pass rather than holding open:

   ```bash
   gh pr merge --auto --rebase --delete-branch
   ```

   If this errors because the required checks aren't registered yet, wait a few seconds and retry — auto-merge only sticks once GitHub has queued the checks.

3. Wait for the merge to actually happen, then confirm it:

   ```bash
   gh pr checks --watch        # blocks until CI resolves; non-zero exit means a check FAILED
   gh pr view --json state,mergedAt --jq '{state, mergedAt}'
   ```

   A non-zero exit from `--watch` is not a reason to abort — it means a check failed. Identify the failure and return to **Step 4 (Implement)** to fix it; if the fix is non-trivial, run the review loop (Steps 5–7, Step 5 only if the fix changes rendering) again before pushing. Prefer amending the existing commit(s) for a CI fix over stacking new "fix CI" commits — the rebase merge replays every commit onto `main`, so keep the history clean (amending a pushed commit needs `git push --force-with-lease`). Then let auto-merge retry. If `--watch` succeeds but `state` is still `OPEN` (auto-merge can lag the checks), wait and re-check until `mergedAt` is set. Never force the merge past a red check.

4. Once merged, return to `main` and sync. `--delete-branch` already removed the remote branch; delete the local one too. A rebase-merged branch is replayed with new commit SHAs, so git's safe `-d` would refuse it as "not merged" — use `-D`:

   ```bash
   git checkout main && git pull --rebase
   git branch -D <branch>
   ```

The `Follow-ups:` line lists the follow-up beans you filed in Step 8 — filed *before* the commit so their files ride in this PR, keeping a change and the follow-ups it spawns as one logical group. If a follow-up only becomes apparent after landing, file it then and link it in a PR comment.
