---
name: orchestrated-implementer
description: Use when dispatched by task-orchestrator into a paseo worktree workspace to implement one unit of work (e.g. "/orchestrated-implementer obelus-abcd"). The worktree variant of task-implementer — bootstraps the workspace, implements on the branch already checked out, and signals the orchestrator's completion bus on merge. For a bean in your own session, use task-implementer instead.
---

# Orchestrated Implementer

Implement a unit of work end-to-end inside a paseo worktree workspace the orchestrator created for you: read it, confirm it is actually ready, build it, get it reviewed, and land it. The discipline that matters most here is **not skipping validation** — implementing a half-specified or blocked bean wastes work and produces the wrong thing. Surface problems to the user before writing code, not after.

**Your unit of work is a subtree.** You were dispatched on either a standalone task or a **feature with child tasks** — in the latter case you implement the feature *and* every one of its child tasks, in order, on this one branch, in this one PR. A feature here is not a container to be skipped; it is the job.

You are one of several workspaces running concurrently. Two rules follow from that and are easy to forget because they are invisible from inside:

- **Touch only your own subtree in `.beans/`** — your dispatched bean, its child tasks, and any follow-ups you file. Ancestors above your dispatched bean belong to the orchestrator; completing one here collides with a sibling workspace doing the same to the same file.
- **The user is watching Paseo, not this transcript.** When you stop for input, stop and wait. Do not guess to keep momentum because nobody appears to be listening.

Keep every bean in your subtree current as you go (`- [ ]` → `- [x]`).

## Step 0 — Bootstrap the workspace

A fresh worktree has no `.direnv/` (gitignored), so nothing came across with the branch. If the repo has an `.envrc`, allow it so the devShell loads:

```bash
[ ! -f .envrc ] || direnv allow .
```

The first bootstrap of a run may take minutes while the devShell builds. When it exists, every later `cargo` command needs a `direnv exec .` prefix (see the root `CLAUDE.md`). `target/` starts empty too, so expect the first build to be a full one.

## Step 1 — Read the unit of work

```bash
beans show --json <id>
beans query --json '{ bean(id: "<id>") { title body status type priority parent { id title body status } children { id title body status } blockedBy: blockedBy { id title status } } }'
```

Read the parent for intent and acceptance criteria. **Read every child's body too** — if there are children, they are your work, not context. Plan the order they land in before writing anything.

## Step 2 — Validate, and stop if anything is off

Check the whole subtree against this list before touching code:

- **Scope is clear** — you can state what "done" looks like and what files/areas it touches, for the dispatched bean and each child.
- **Not blocked** — every `blockedBy` bean is `completed`, and no ancestor is blocked. The CLI's own `ready`/`next` logic respects this; an unfinished blocker means stop.
- **Status fits** — `todo` or `in-progress`, not `draft` (needs refinement), `completed`, or `scrapped`.
- **Internally consistent** — todo items, descriptions, and parent intent do not contradict each other.
- **No stale assumptions** — references to code, files, or APIs still match reality. Verify the ones the work depends on. Your branch was cut from `origin/main` at dispatch time, so a bean written before a sibling landed may describe code that has since moved.

The orchestrator already set your subtree in-progress before dispatching you; you do not need to set it again.

**If anything is ambiguous, contradictory, blocked, or out of date — STOP.** Present the specific discrepancies to the user as a short list and ask how to resolve them. Do not guess and proceed, and do not silently "fix" a bean's intent. Resolving a discrepancy may mean editing the bean body, splitting it, or unblocking a dependency — let the user decide.

Post nothing to the orchestrator's room when you halt. A stopped workspace surfaces to the user in Paseo on its own, and telling the orchestrator would only make it free a slot whose work is still live. Resume once the work is coherent and unblocked.

## Step 3 — You are already on the branch

The orchestrator cut this workspace from `origin/main` onto a branch named for this unit of work. Use it. Do not create a branch, switch branches, or check whether you are on the right one.

## Step 4 — Implement

**Load the `coding-effectively` skill before writing any code** — invoke it via the Skill tool, do not merely recall it. This holds even when a bean spells out the code to write: a well-specified bean reads like transcription, which is precisely when the standards get skipped, and the judgment calls it does not cover (a missing bound, a test that cannot fail, a name that fights the surrounding code) are the ones that reach review.

**If your subtree will change what obelus-app renders** — layout, styling, content, or a new or changed state — capture the `before` evidence now, before changing any code: pick or write the UI scenarios that show the change and render them into `target/ui-evidence/<dispatched-bean-id>/before/`, as the **producing-ui-evidence** skill describes. Once code has changed there is no clean base left to render from.

Then follow each bean's plan and the repo's conventions (see the root and nearest `CLAUDE.md`). Work the child tasks in order, checking off todo items as you complete them:

```bash
beans update <id> --body-replace-old "- [ ] <item>" --body-replace-new "- [x] <item>"
```

**Write no comments.** This repo bans them in every file (see the root `CLAUDE.md`, "No comments"), and the `ast-grep` flake check fails on any. Put the reasoning in names, types, tests and the commit message; when code seems to need a comment, rename or extract until it does not.

Validate the way the repo expects: run the local validation command from the root `CLAUDE.md` ("Commands"), which mirrors what CI's `nix flake check` runs.

Do not move on with failing checks.

## Step 5 — User acceptance (when rendering changes)

Run this step only when the change alters what obelus-app renders: layout, styling, content, or new or changed states. Otherwise skip it, and record the skip and its reason in the PR body's `Acceptance:` line (e.g. `skipped (no rendering change)`).

The user accepts the rendered change before anyone reviews the code. Follow the **producing-ui-evidence** skill's "Before/after evidence and the acceptance pass" section, keyed by the dispatched bean id:

1. Render the scenarios captured in Step 4, plus any written for new screens, into `after/`. If the rendering change was not foreseen and nothing was captured, pick the scenarios now and follow the skill's rule for a missing `before/`.
2. Write the acceptance page from the UI-relevant acceptance criteria of every bean in your subtree.
3. Run the acceptance loop and route on its decision:
   - **approved** — handle any annotations as the skill describes, then continue to Step 6; the PR body records `Acceptance: approved`.
   - **changes_requested** — address every annotation and the overall comment, re-render `after/` if code changed, and file the page again, as the skill describes. Repeat until approved or dismissed.
   - **dismissed**, or an obelus failure the skill stops on — continue to Step 6; the PR body records `Acceptance: declined`, with obelus's message after a failure.

## Step 6 — Subagent review

Hand the change to fresh subagents rather than reviewing your own work — a second context catches what the implementing one rationalizes away. Two read-only passes, dispatched **in this order**:

1. **`ontological-reviewer`** (`subagent_type: ontological-reviewer`) — wraps the **ontological-review** skill in change mode as a read-only reviewer, so a finding stays the author's decision. Give it the diff scope for this branch. You are the worst-placed reader for this pass: you just invented these concepts, so you are the least likely to notice that the system already had a word for one of them.
2. **`code-reviewer`** (`subagent_type: code-reviewer`) — wraps the critical-code-reviewer discipline. Scope it to the same diff and give it the acceptance criteria of every bean in your subtree so it checks intent, not just style.

Ontology first: its findings tend to produce renames and reuse of existing concepts, which the code review should see.

**Default to fixing on this branch.** A finding this branch caused, exposed or deepened is fixed here before landing, whatever tier or severity it carries — Suggestions included, and wherever the fix lands, even in a file the branch never opened. The code is open and the context is loaded, so the fix is cheap now; a follow-up bean makes a later session re-learn all of it, and the follow-ups that get filed are mostly gaps the filing change itself made. A finding leaves the branch for one of two reasons only: it would be just as true on `main` without this branch, or it needs a user decision (a spec change, a new wire code, a fix that reworks code this branch did not cause to be wrong). "Minor", "a hardening gap", "an edge case" and "the hazard shows up in another module" are not reasons. Ask the user about a decision-needing finding rather than filing it silently; the answer is often "do it here".

Triage the ontological findings by the tier the skill assigns them: fix **Introduced** and **Entrenched** items, asking about any whose fix reworks code this branch did not cause to be wrong. **Pre-existing** items are just as true on `main`: file them as follow-up beans and never block on them. An empty result is a normal outcome: most changes introduce no new concepts.

Triage the reviewer's findings by the same rule. A finding you judge wrong is asked about too, with your reason, so the user rather than you decides it does not apply.

Re-run validation after any fixes from either pass.

**Settle every finding before the user code review.** Each finding leaves this step fixed on this branch, filed as a follow-up, or answered by the user. When you are sure, decide it yourself. When you are not — it needs a user decision, or you judge it wrong — ask with `AskUserQuestion` once both passes are triaged (up to four questions per call), with the option you would choose first and marked recommended. Act on the answers and re-run validation; as with a Step 2 halt, post nothing to the orchestrator's room while you wait for them. Never leave a question for the code review.

## Step 7 — Mark the subtree done and commit

Commit **before** the user code review, not after. A structured history is far easier to review than one undifferentiated blob, and the user's annotations then land as amendments to the commit that introduced the code rather than as a trailing "address review" commit.

Only when every todo item across your subtree is checked and every subagent finding is fixed, filed, or answered by the user at Step 6:

1. Complete **each child task**, then the dispatched bean itself, each with its own `## Summary of Changes`:

   ```bash
   beans update <id> -s completed --body-append "## Summary of Changes

   <what changed and why>"
   ```

2. **Stop at your dispatched bean. Do not walk up the parent chain.** The orchestrator completes finished ancestors on fresh `main` after your PR lands, in a PR of its own. This is what lets sibling workspaces run concurrently — if you edit an ancestor's bean file, you race whichever sibling lands next.

3. **File follow-up beans now, before committing.** Only what Step 6 lets leave the branch gets a bean here: findings just as true on `main`, and findings the user sent to a follow-up at Step 6. If the user code review (Step 8) sends something to a follow-up, file it then and amend its bean into the commit that spawned it. Filing before the commit means the bean file lands in *this* PR alongside the change that spawned it. A follow-up filed after the PR merges strands a bean edit that then has to reach `main` on its own (which branch protection blocks) and divorces the follow-up from the context that motivated it. Reference the spawning bean id in the new bean's body; the PR's `Follow-ups:` line supplies the reverse link.

4. Commit, following the repo's convention (see the root `CLAUDE.md`): `<area>: <imperative summary>` with a `Bean: <id>` trailer in the body.

   **Use as many commits as make the change legible** — typically one per child task, so each lands with its own beans and its own tests. Do not split a commit so finely that it fails CI on its own; each should build and test green in isolation.

   Every bean file you touched rides with the code it describes — a child task's bean in the commit implementing it, follow-ups in the commit that spawned them. Bean state and code must never drift apart.

## Step 8 — User code review

Now request a review from the user — the subagent checks the code, but only the user can confirm it matches what they actually wanted. File the branch as a code review with the **requesting-user-review** skill (`--base origin/main`, since the work is already committed), titled `<dispatched-bean-id>: <bean title>`, and address each annotation as it describes. The review shows one flattened diff, so list the commits in the description, each with its subject and the files it touches, so an annotation can be traced to the commit to amend. The description also reports what you asked at Step 6 and what the user decided, and asks nothing.

**Amend fixes into the commit that introduced the code**, and restructure the commits if the review shows the split was wrong. Do not stack an "address review feedback" commit on top: the PR rebase-merges, so that history is what lands on `main`. Re-run validation after any changes.

Treat this as a gate: do not open a PR until the user approves. If the user dismisses the review, stop and ask them how to proceed.

## Step 9 — Open a PR and land it

Being dispatched is the request to land this work; the user acceptance in Step 5 and the user code review in Step 8 are the human gates, so you do not need to ask again before opening the PR.

1. Push and open a PR back into `main`. Write a real title and body rather than relying on `--fill`:

   ```bash
   git push -u origin <branch>
   gh pr create --base main --title "<area>: <summary>" --body "$(cat <<'PRBODY'
   <what changed and why>

   Completes: <dispatched bean id, plus every child task id>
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

3. Wait for the merge, then confirm it:

   ```bash
   gh pr checks --watch        # blocks until CI resolves; non-zero exit means a check FAILED
   gh pr view --json state,mergedAt --jq '{state, mergedAt}'
   ```

   A non-zero exit from `--watch` is not a reason to abort — it means a check failed. Identify the failure and return to **Step 4** to fix it; if the fix is non-trivial, run the review loop (Steps 5, 6 and 8, Step 5 only if the fix changes rendering) again before pushing. Prefer amending the existing commit(s) over stacking "fix CI" commits — the rebase merge replays every commit onto `main`, so keep the history clean (amending a pushed commit needs `git push --force-with-lease`). Then let auto-merge retry. If `--watch` succeeds but `state` is still `OPEN`, wait and re-check until `mergedAt` is set. Never force the merge past a red check.

   **A sibling workspace may land first and leave your PR conflicted.** Rebase onto the new `origin/main`, re-run validation, and force-with-lease. If the conflict is substantive rather than mechanical, stop and show the user — do not resolve someone else's design decision to keep the loop moving.

4. **Do not clean up.** No `git checkout main`, no `git pull`, no `git branch -D` — this workspace *is* the branch, and checking out `main` here would leave the orchestrator's reap operating on a workspace that moved underneath it. Stop once `mergedAt` is set.

If a follow-up only becomes apparent after landing, file it then and link it in a PR comment.

## Step 10 — Signal the orchestrator

Only after `mergedAt` is confirmed set. This frees your concurrency slot and triggers the orchestrator to archive this workspace, so it must mean *merged*, not "finished working":

```bash
Bus="$(git rev-parse --git-common-dir)/task-orchestrator/done"
echo "$PASEO_AGENT_ID" > "$Bus/.<dispatched-bean-id>" && mv "$Bus/.<dispatched-bean-id>" "$Bus/<dispatched-bean-id>"
```

Your workspace is a linked worktree, so `--git-common-dir` resolves to the orchestrator's own `.git` and that directory is the shared bus. Write-then-rename because the orchestrator polls: a bare `>` can be read back half-written.

The dispatched bean id is the filename — the orchestrator holds the bean → workspace mapping from when it dispatched you, and there is no `PASEO_WORKSPACE_ID` in your environment to report. `PASEO_AGENT_ID` is exported, and putting it in the file lets the orchestrator confirm the marker came from the workspace it is about to archive.

Drop nothing else in that directory — it is a completion bus, not a status feed, and every file wakes the orchestrator.
