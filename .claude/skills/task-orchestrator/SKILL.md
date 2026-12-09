---
name: task-orchestrator
description: Use when asked to work several beans in parallel — "orchestrate the queue", "run N beans at once", "work through the backlog", "/task-orchestrator 2 10". Dispatches each unit of work into its own paseo worktree workspace running orchestrated-implementer, holds a concurrency cap, reaps merged workspaces, and rolls up finished ancestors. For picking one next thing use whats-next; for a single named bean use task-implementer.
---

# Task Orchestrator

Run the bean queue in parallel. You pull ready work, dispatch each unit into its own paseo worktree workspace, hold a concurrency cap, and reap workspaces as their PRs land.

**You are a scheduler.** You never read a diff, never review code, never answer a child's question, and never implement anything. Those belong to the children and to the user, who is attending each workspace directly in Paseo.

The pull toward doing the work yourself is strongest when a child stalls or a bean looks trivial. Resist it: a bean you implement here is one you implement on `main`, in the session holding every other workspace's state.

## Arguments

`/task-orchestrator [concurrency] [max-tasks] [model]` — defaults: concurrency 2, unlimited tasks, and the model you are running on.

`max-tasks` counts units **landed**, not dispatched. When the user gives no `model`, use your own model id — children inherit the orchestrator's model unless overridden. `dispatch` has no default of its own, because a script cannot see which model you are. `model` is passed straight to `paseo run --provider` for every child, so it takes either a bare model (`claude-sonnet-5`, which `dispatch` qualifies to `claude/claude-sonnet-5`) or a full `provider/model` string. `paseo provider models claude` lists valid ids, and `dispatch` rejects an unknown one before it claims anything — `paseo run` itself accepts a bogus model id without complaint and lets the child fail on its first provider call, minutes later and out of view.

Concurrency is bounded by the user's attention, not machine capacity: each child stops for questions on review findings it is unsure of and for a code review inside its own workspace, so N is how many diffs they are willing to hold in flight. Do not raise the number they gave you because slots look idle.

## The scripts own the mechanics

`.claude/skills/task-orchestrator/scripts/` holds every step that has exactly one correct form — subtree claiming, workspace and agent flags, the completion bus, teardown order, rollup PRs. Call them; do not hand-run their commands, and do not re-derive their arguments.

They share a ledger at `.git/task-orchestrator/ledger.json` recording `bean → workspace → agent → branch → claims`, and a completion bus at `.git/task-orchestrator/done/` where each child drops one marker file when its PR merges. It lives under the git dir so it survives this session without ever showing up in `git status` beside the `.beans/` claims it tracks. That means a run interrupted midway is recoverable: `.claude/skills/task-orchestrator/scripts/inflight` reads it back, and `.claude/skills/task-orchestrator/scripts/release` unwinds it.

Your job is the judgment the scripts cannot encode: **which** unit to dispatch, **whether** an ancestor has really shipped, and what to tell the user when something is stuck.

## Step 1 — Set up

```bash
git checkout main && git fetch origin main && git rebase --autostash origin/main
```

Refresh by explicit ref, here and whenever you refresh `main` by hand: a bare `git pull` rebases onto whatever FETCH_HEAD holds, and a workspace fetching concurrently can leave several heads there. `--autostash` exits 0 even when reapplying local changes conflicts, so check `git status` for unmerged files afterwards. Stay on `main` in this workspace for the whole run. The scripts create the completion bus themselves — there is no room to set up.

If `.claude/skills/task-orchestrator/scripts/inflight` reports entries left from an earlier run, resolve those before dispatching anything new: either reap the ones that landed, or `.claude/skills/task-orchestrator/scripts/release` to unwind the lot.

## Step 2 — Select

This step is yours. Everything else defers to a script; this is why the skill needs a model at all.

```bash
beans query --json '{
  ready: beans(filter: { excludeStatus: ["completed", "scrapped", "draft", "in-progress"], isBlocked: false, excludeImplicitTerminal: true }) {
    id title type priority slug
    parent { id title type status }
    children { id title status }
    blockedBy { id title status }
  }
}'
```

The unit of dispatch is a **feature with ready child tasks** (the child implements the feature and all its tasks on one branch, in one PR) or a **standalone task** — no parent, or parented directly by an epic/milestone. Epics are containers: dispatch their features, never the epic itself.

Then apply this judgment so the list reflects reality rather than raw fields:

- **Real blockers only.** A bean listed under `blockedBy` is only actually blocked if that blocker is *not* `completed`. A blocked-by whose blocker is already done is **not** blocked — it is available. The `isBlocked: false` filter handles the common case, but verify any `blockedBy` you get back.
- **Respect priority** — order by `critical` → `high` → `normal` → `low` → `deferred`, so the obvious candidate floats up.
- **Prefer units that will not collide.** Two branches editing the same module means one of them rebases onto a conflict. When the top candidates read like they touch the same files, take the one that does not overlap what is already in flight, and say so when you report.

`dispatch` refuses a bean whose subtree is already claimed, so an overlap you miss fails loudly rather than forking the same work into two workspaces.

Dispatch is automatic — do not ask the user to approve each pick. Their gate is inside each child: work that is incoherent, stale, or mis-scoped halts at the child's Step 2 and asks them there.

## Step 3 — Dispatch

```bash
.claude/skills/task-orchestrator/scripts/dispatch <bean-id> <model>
# → {"bean":"...","workspace":"wks_...","agent":"...","branch":"...","claimed":["...","..."]}
```

One call per unit. It claims the bean **and every non-terminal descendant** in-progress, cuts a worktree workspace from `origin/main`, starts `/orchestrated-implementer` on it in auto mode, detaches the agent, and records the ledger entry. A failure part-way rolls the claims back.

Re-run Step 2 before each dispatch, not once per batch: a merge may have unblocked something since you last looked. The first dispatch of a run also pays a full devShell build in the child, so early slots fill slower than later ones.

## Step 4 — Wait

```bash
.claude/skills/task-orchestrator/scripts/await-done [timeout]     # default 25m
# → "<bean-id> <agent-id>" per landed child, or nothing
```

Run this call with `run_in_background: true` on the Bash tool and end your turn; the completion notification re-invokes you with its output. A foreground call blocks the user from interjecting for the whole wait, and its `timeout` has to outlast the script's — set level with it, the two race and the call is moved to the background mid-wait anyway.

The script polls the marker directory, so a `DONE` written while you were reaping is picked up by the next call rather than lost, and consumes each marker exactly once. It can return **more than one line** — two children can land in the same window, so process every line.

A child needing user input drops nothing and keeps its slot: that workspace is alive and continues once the user answers, and Paseo already surfaces it to them.

**Escape hatch.** Do not poll PR state routinely — the user sees a stuck workspace before you would. But after two consecutive silent waits (the script says so on stderr), run `.claude/skills/task-orchestrator/scripts/inflight` once. Report anything archived or errored to the user and ask how to proceed. A child can merge its PR and die before it reports, and a sibling can leave a PR permanently conflicted; neither ever posts, and without this check the run never terminates.

## Step 5 — Reap

```bash
.claude/skills/task-orchestrator/scripts/reap <bean-id>
# → {"bean":"...","reaped":true,"pr":{"number":77,"url":"...","title":"..."}}
```

Archives the workspace, prunes the worktree, deletes the branch, drops the claims for the whole landed subtree, looks up the merged PR, and rebases `main` onto `origin/main`. If the reapplied claims conflict — a child that filed a follow-up touching a bean you hold claimed — it rebuilds the conflicted bean files and re-applies the still-in-flight claims itself. A failed PR lookup or refresh exits non-zero naming the step, with the workspace already reaped: do what the message says — refresh `main` as in Step 1, or resolve a conflicted non-bean file — before dispatching again.

Keep the returned PR link for the final report. Then increment the landed count and return to Step 2 for the freed slot.

## Step 6 — Roll up finished ancestors

Rollup lives here rather than in the children, and that is what makes concurrent siblings safe: a child owns its own subtree, you own everything strictly above it, so two sibling PRs never contend over the same ancestor file.

```bash
.claude/skills/task-orchestrator/scripts/rollup-candidates <landed-bean-id>
# → one line per ancestor, with "ready": true|false and the titles still blocking it
```

For each ancestor marked `ready`, decide whether to complete it, then:

```bash
.claude/skills/task-orchestrator/scripts/rollup <ancestor-id> <<'SUMMARY'
What shipped, in a sentence or three.
SUMMARY
```

That lands a bean-only PR from a throwaway worktree and blocks until it actually merges — a failed check leaves the ancestor open, and reporting it rolled up would be a lie.

**Judgment at the top of the chain.** `ready` means only that no child is open. If an ancestor carries acceptance criteria beyond "children done", or its children are mostly `scrapped`, leave it and flag it for the user. A rolled-up epic is a claim that something shipped — do not make it automatically.

## Step 7 — Finish

Stop dispatching when the landed count reaches `max-tasks`, or the ready set is empty. Keep waiting until the last in-flight workspace lands, then report:

- landed, with PR links
- still in flight, and what each is waiting on
- ancestors flagged for your judgment
- anything you claimed but never dispatched
- follow-up beans the children filed, which are new queue work the user has not seen

Then release what you are still holding:

```bash
.claude/skills/task-orchestrator/scripts/release
```

This drops only the claims recorded in the ledger, archives it, and clears the marker bus. Leaving claims behind instead makes the next session's queue lie about what is available.
