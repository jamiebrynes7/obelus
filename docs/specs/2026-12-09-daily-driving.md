# Daily-driving obelus on defiant

Date: 2026-12-09
Supersedes: docs/specs/2026-11-28-obelus.md §Packaging and dotfiles integration (the bullets
"dotfiles adds obelus as a flake input …" and "plannotator remains installed …");
docs/specs/2026-11-30-ui-evidence.md §The user acceptance step (the plannotator loop)

## Purpose

Start using obelus every day on one Mac (defiant) so real use produces feedback, without
switching every machine and every skill at once. obelus is installed on defiant next to
plannotator, and
only the obelus repo's own workflows move to it. Everything else keeps using plannotator until
obelus has earned the switch.

### Success criteria

- On defiant, `obelus` is on `PATH`, Obelus.app is installed, and `obelusd` runs as a
  LaunchAgent. plannotator is still installed and still works.
- In the obelus repo, the user code review, and the UI acceptance pass of `task-implementer`,
  `orchestrated-implementer` and `producing-ui-evidence`, go through obelus. None of those
  skills calls `plannotator` any more.
- In the obelus repo, the global skills that run plannotator (`brainstorming`, `writing-plans`,
  `plannotator:user-code-review`) file their reviews through obelus too, and a `plannotator`
  call from any agent is refused with a pointer to obelus.
- No other machine changes, and the global skills behave as before outside the obelus repo.

### Out of scope

- Any change to dotfiles. obelus reaches dotfiles, behind an option, when the global skills
  switch.
- Changing the global skills themselves to use obelus, and an option that chooses between the
  two tools (a `dotfiles.ai.reviewTool`-style either/or). Both wait for daily-driving feedback;
  until then the obelus repo redirects them (below).
- Turning plannotator off, on defiant or anywhere.
- Any change to obelus itself (CLI, daemon, app).

## Architecture

Two repositories change, in this order:

1. **sys-defiant** takes `obelus` as a flake input and enables its home-manager module.
2. **obelus** gains a project skill that files work for user review through obelus. The
   three project skills that called plannotator use it, and the repo redirects the global
   skills' plannotator calls to it.

Step 2 lands only once step 1 is live on defiant: before that, the obelus repo's skills would
call a CLI that is not installed.

dotfiles is left alone on purpose. Wiring obelus into the machine flake needs no new option,
no platform assertion (defiant is an `aarch64-darwin` machine, the only system obelus builds
for) and no change to the lock every other machine shares.

## Components

### sys-defiant

- A flake input `obelus` = `github:jamiebrynes7/obelus` (public), without
  `inputs.nixpkgs.follows`: obelus pins its own nixpkgs, Rust toolchain and crane, and following
  another nixpkgs would trade its tested build for one nobody has tried. Its version moves when
  sys-defiant's own lock is bumped.
- One entry in the `modules` passed to `dotfiles.lib.mkDarwin` adds
  `obelus.homeModules.default` to the user's home-manager imports
  (`home-manager.users.<user>.imports`), so dotfiles' `mkDarwin` needs no new parameter.
- `home.nix` sets `programs.obelus.enable = true`. The upstream module owns everything it
  installs (CLI, app, LaunchAgent, log directory). The `programs.plannotator` settings stay.

### obelus: the `requesting-user-review` project skill

A new skill in `.claude/skills/` that owns filing work for user review and handling the
decision. The skills that need a user review name it rather than carrying the commands
themselves.

**Filing.**
- A code change: `obelus review --title <text> [--base <ref>] [--description-file <file>]`.
  The title names the change (the bean id and its title for an implementer). A description is
  written when the reviewer needs context the diff cannot give, such as the user's held
  findings from the subagent review.
- A document: `obelus annotate --title <text> <file.md>`.
- Either prints `{"id": "…"}`. The skill then runs `obelus wait <id>` as a background command
  with no `--timeout` and acts when it exits. Re-running `wait` is always safe, so a `wait`
  that exits `2` after the daemon restarted is re-run once before it counts as a failure.

**Decisions** (the obelus decision JSON: `decision`, optional `comment`, `annotations`):
- **`changes_requested`**: triage each annotation. Open the code or text it anchors to (its
  `quote` locates it if lines moved; an image annotation names the image and a pixel region to
  read), and give a verdict (Confirmed / Partly / Not a bug / Intended) with evidence. For each
  confirmed one, make the change; for the rest, say why not. The overall `comment` is handled
  the same way. Then file a new session (a session is a snapshot, so a re-review is a new
  session) and wait again. This carries over the triage prompt dotfiles gives plannotator's
  denied reviews, which obelus does not inject.
- **`approved`**: handle any annotations and comment the same way (approve-with-nits), then
  carry on as approved without filing again.
- **`dismissed`**: the caller decides what it means. The skill reports it and returns.

**Failure.** If `obelus` exits `1` (usage: empty diff, missing file, oversize content) the
agent fixes the call or tells the user. If it exits `2` with "cannot connect to obelusd" and a
sandbox hint, it re-runs with permission to reach the socket. If obelusd is not running, or
`wait` still fails after its re-run, it stops and tells the user. It never falls back to
plannotator.

### obelus: the callers

- **`task-implementer`** and **`orchestrated-implementer`**, user code review step: use
  `requesting-user-review` for a code review instead of `plannotator-user-code-review`. Findings
  from the subagent review are fixed, filed as follow-ups, or asked of the user before the
  review is filed; the review's description reports what was asked and decided, and asks
  nothing. The acceptance step's
  "plannotator loop" becomes "the acceptance loop", with routing unchanged in substance:
  approved continues, `changes_requested` (was `annotated`) re-renders and re-files, `dismissed`
  (or any failure to get a decision) records `Acceptance: declined`.
- **`producing-ui-evidence`**: the acceptance page is filed with `requesting-user-review` as a
  document, titled `Acceptance: <bean-id>`. Notes on screenshots come back as obelus image
  annotations (docs/specs/2026-12-05-image-region-comments.md). The description and the
  section heading stop naming plannotator.

### obelus: redirecting the global skills

The global skills live in dotfiles and cannot be edited here, so the repo redirects them in two
layers:

- **Rule.** The project `CLAUDE.md` says that in this repo every user review goes through
  `requesting-user-review`, whatever a skill says, and maps plannotator's calls and decisions:
  `plannotator annotate [--gate --json] <file>` → filing that file as a document;
  `plannotator review` → filing a code review. `requesting-user-review` owns acting on the
  decision: it handles `changes_requested` (plannotator's `annotated`) itself, re-filing until
  the decision is `approved` or `dismissed`, and the calling skill routes only that final
  decision its own way.
- **Guard.** A checked-in `.claude/settings.json` adds a `PreToolUse` hook on `Bash` that
  denies any command invoking `plannotator`, with a reason that names
  `requesting-user-review` and the decision mapping. A skill that slips past the rule is
  stopped before plannotator opens, and the agent re-routes in the same turn. It is the
  repo's first project settings file; it holds this hook only.

## Data flow

Agent → `obelus review|annotate` (snapshot taken by the CLI) → `obelusd` stores the session and
notifies → the user decides in Obelus.app → the background `obelus wait` exits with the
decision JSON → the skill routes on `decision` as above.

## Error handling

| Failure | Behaviour |
|---|---|
| obelusd not running, or unreachable after a re-run | The skill stops and tells the user; nothing is filed or the decision is not collected. |
| Socket denied by a sandbox | Re-run with permission to reach the socket. |
| `wait` exits `2` mid-wait (daemon restart past the grace) | Re-run `wait` once; the decision lives in the store. |
| Empty diff at the code review | Nothing to review; the skill says so and the caller carries on. |
| An agent runs `plannotator` in the obelus repo | The hook denies it and the agent re-files through `requesting-user-review`. |
| No notification on defiant (obelus-57l3) | Sessions still appear in the app's queue. Checked on the first real session; does not block. |

## Testing seams

- defiant: `darwin-rebuild build` evaluates and builds the configuration; after the switch, `obelus --version` runs, the LaunchAgent is loaded, and a filed
  session shows in Obelus.app. `plannotator` still runs.
- obelus, the guard: piping a `PreToolUse` payload for a `plannotator annotate` command into the
  hook prints a deny, and one for an unrelated command (`cargo test`) is allowed.
- obelus: the skills are prose, so the test is the first bean worked end to end with them
  (a code review and, for a rendering change, an acceptance pass) through obelus. The
  repo's `ast-grep` and validation runs are unaffected.
