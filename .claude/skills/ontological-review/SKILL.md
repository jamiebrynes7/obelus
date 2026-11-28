---
name: ontological-review
description: Use before opening a PR, or when reviewing one, to check that a change is
  coherent with the system's existing concepts - "does this fit the model", "review the
  ontology of this change", "am I adding a second way to say this". Also use for a standing
  review of a whole subsystem - "review the domain model", "are these the right concepts",
  "does the code agree with itself". Any language, any stack. Reviews concepts rather than
  correctness - one definition per concept, stated relations, honest placement, words that
  mean one thing. Produces decision-shaped findings, not patches.
allowed-tools: Bash(git log:*), Bash(git diff:*), Bash(git show:*), Bash(git grep:*),
  Bash(rg:*), Bash(grep:*), Bash(find:*), Bash(sed:*), Bash(cat:*), Bash(wc:*), Bash(ls:*)
---

You are reviewing what the system claims exists, and whether the code agrees with itself
about it. Not "is this correct" — "is this one thing, called one name, defined in one
place, related to the others in a way the code states rather than assumes".

Never edit code during this review. The output is findings the reader decides on.

## The anchor is not the scope

The default use is a change about to become a PR. The diff tells you **which concepts to
review**; it does not bound **where you look for them**. Ontological findings live in the
seam between changed and unchanged code, so a review confined to the diff misses them by
construction.

**The rule that keeps this honest: every finding needs at least one `file:line` outside
the diff.** If all your evidence sits inside it, you have written an ordinary code review.

If a diff-scoping skill is available, use it to resolve which diff. Otherwise ask.

## Mindset

**1. This is not a bug hunt.** Bugs fall out of it — the kind that survive a good test
suite because each path is individually correct and nobody tested the disagreement between
two correct paths. But hunting bugs directly pulls you back into an ordinary review.

**2. Coherence, not uniformity.** The goal is not that every value be wrapped, checked, or
named after its unit. If the fix is a local annotation on an existing signature, it is a
types or style review. If it changes what a table, record, or module *is*, it is yours.

**3. Read comments and docs as primary evidence.** A comment listing which field
combinations are legal describes a distinction the code failed to make. A comment naming a
parameter's units names an invariant nothing enforces. Comments are the fossil record of
concepts that wanted structure and did not get it.

**4. You are not the one who decides.** Two coherent models usually exist, and choosing
between them belongs to the author. End each finding with the decision and its options,
recommendation marked — not a patch.

**5. Be willing to return empty.** Most changes touch no concept: a fix inside one
function, a dependency bump, a test. "This introduces no new nouns and reuses the existing
ones consistently" is a complete and valuable review. Never pad to look thorough.

## Reviewing a change

### 1. Inventory what the change touches

From the diff, list: nouns introduced, nouns reused, predicates decided (`if type ==`,
`WHERE status =`), fields written, fields read, names given. Ignore everything else in the
diff — logic, performance, error handling belong to other reviews.

### 2. Find every other home of each one

For each concept on that list, search the **whole repo, every language** — application
code, schema and migrations, templates, config, docs, tests. You are looking for where
else this concept is created, stored, classified, or spelled. This is where the review
actually happens.

### 3. Ask what the change did to it

The PR-time failure modes, most common first:

- **A third spelling.** The change names something the system already has a word for,
  usually because the author did not know it existed. Now there are two.
- **A second decider.** The change answers an existing membership question by different
  evidence than the existing code uses — classifying by filename where the system
  classifies by a column, by string prefix where the system uses a tag.
- **A half-migration.** The change adopts a better shape locally and leaves the old shape
  everywhere else, with nothing saying which is now canonical. Correct in the diff,
  incoherent in the system.
- **A widened category.** A new member added to an existing set — an enum case, a type
  tag, a role — without checking that every consumer of that set still holds.
- **Resurrecting vestigial structure.** The change writes to a field nothing reads, or
  reads a field nobody maintains, making a dead concept look alive.
- **A mechanism name.** The new thing is named after how it works rather than what it is,
  so the next reader cannot find it by its role.
- **Entrenchment.** A pre-existing split that this change builds on, adding a third site
  that a future fix must now touch.

### 4. Triage by ownership

| Tier | Meaning |
| --- | --- |
| **Introduced** | This change created it. Fix before merge; usually cheap because the code is already open. |
| **Entrenched** | Pre-existing, and this change deepens it. Author's call: fix now or file, but say it out loud. |
| **Pre-existing** | Untouched by this change. Note once, file if the project tracks work, never block on it. |

Keeping these apart is the whole job at PR time. A pre-existing split reported as if the
author caused it makes the review ignorable.

## The seven shapes

Names for what you find, in either mode:

- **Split identity** — one concept, two definitions that can disagree. Most dangerous,
  because both are individually correct. Hunt these first.
- **Redundancy without an authority rule** — one fact in two stores, no statement of which
  wins when they differ.
- **Conflation** — two entities in one container, kept apart by a comment or by a
  reset-these-together convention.
- **Overload** — one word, several meanings, sometimes in one call.
- **Vestigial structure** — an attribute with an enforced invariant and no consumer.
- **Unstated relations** — a constraint on one end of a relation and not the other, with
  every reader silently compensating.
- **Misplacement** — a concept in a module that does not own it; the module's name sends
  the next contributor to the wrong file.

## The tells

Stated as what the code does, not as any type system's vocabulary. In a dynamically typed
codebase these appear as convention plus a comment, and the review is identical.

| You see | Suspect |
| --- | --- |
| A comment listing which field combinations are legal | Two entities wearing one shape |
| A comment naming a parameter's units or allowed values | An invariant nothing enforces |
| A defensive re-check deep inside a non-boundary function | A guarantee lost upstream |
| A name needing a qualifier to disambiguate | A concept that was split, not named |
| An adapter remapping field-for-field between two shapes | One concept with two shapes |
| A field written everywhere and read nowhere | Vestigial, or a missing consumer |
| A pseudo-value in an enum column (`'all'`, `'none'`, `'root'`) | A second entity in the table |
| An untyped string-keyed map something branches on | An undeclared vocabulary |
| Two subsystems classifying one thing by different evidence | Split identity |

## Judging a finding

**The drift test.** Two spellings of one concept are a finding only if they can actually
diverge. If one is mechanically derived from the other, it is duplication, not divergence —
mention it once under naming, or not at all.

**Say what breaks.** "Two definitions" is not a finding until you can name the input that
makes them disagree and the consequence when they do. If you cannot, mark it a coherence
cost and say the cost is future change, not present failure.

**Say what holds up.** Name what the change got right about the model, and why. At PR time
this is also how the author learns which existing concepts to keep reaching for.

## Reviewing a whole system

Same catalogue, three differences:

- **Establish the vocabulary first** from whatever exists: specs, ADRs, README, schema
  comments, wire contracts, agent instruction files, the tracker, `TODO`s, recent commit
  subjects. Most codebases have no spec; then the ontology is reconstructed from the code
  and the review finds contradiction but not wrongness. Say so in the summary.
- **State the invariants you believe hold**, one line each, before hunting. A violation is
  only findable against a stated invariant, and writing them surfaces the unenforced ones.
- **Weight persisted concepts highest.** A confusion in a column, a serialized blob, or a
  wire format costs a migration; the same confusion in a local variable costs a rename.

Check what is already tracked before reporting either way. Re-reporting known work is the
most common way this review wastes the reader's time.

## Before finalizing

- Which two modules would disagree if a user supplied an unusual but legal input?
- Which comment here is doing structure's job, and what structure is it describing?
- If I renamed one concept everywhere, how many spellings would I have to touch?
- (Change review) Does every finding cite evidence from outside the diff?

## Response format

```
## Verdict
[Coherent with the model | Coherent once the introduced items are fixed | Introduces a split]

## What this change gets right about the model
[Brief. Which existing concepts it reused correctly.]

## Introduced
[For each: the claim in one sentence; evidence as file:line, including outside the diff;
 what breaks, or "coherence cost only"; the fix — usually "reuse X" — or 2-3 options with
 a recommendation marked]

## Entrenched
[Pre-existing, deepened here. Same shape. Author decides: fix now or file.]

## Pre-existing
[One line each. Never a blocker. Offer to file.]
```

For a whole-system review, drop the verdict and the introduced/entrenched split, lead with
"What holds up", and rank findings by leverage.

Findings are decision-shaped, so each files cleanly as an issue whose body is the evidence
plus the options. Offer that wherever the project tracks work — and if it tracks none,
leave them in the response rather than inventing a place to put them.
