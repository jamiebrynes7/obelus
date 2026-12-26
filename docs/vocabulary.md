# Vocabulary

The domain words of obelus, one meaning each. Code, UI copy, CLI output, the wire protocol,
agent skills and docs all use them. When a concept is added or renamed, this file changes in
the same commit.

Specs in `docs/specs/` record a decision at the time it was made, so they keep the words of
their day. When a spec and this file disagree, this file is current.

Several words below were settled before the code caught up. The "Today" column gives the name
the code still uses, until the rename lands; epic obelus-04d3 tracks each one.

## The docket

| Word | Meaning | Today |
|---|---|---|
| **docket** | Every case the store holds, pending and decided, as the reviewer works through them. The main window shows the docket. | `Queue` (obelusd), `SessionQueue`, `QueueWindow`, "review queue" in copy |
| **pending** | A case with no ruling yet. | |
| **decided** | A case with a ruling. The sidebar section is **Decided**. | sidebar header "Done" |
| **read / unread** | Whether the reviewer has looked at a pending case. A case is marked read after `READ_AFTER` while the window has focus, or by hand. Read state means nothing once the case is decided, so obelus-app's `ReadState::of` gives none for a decided case. It is not "reviewed". | `read_at` |
| **group** | The key the docket groups cases by: the filing agent's main checkout. A key, not where the snapshot came from. | |

## Cases

| Word | Meaning | Today |
|---|---|---|
| **case** | One request for review that an agent files on the docket. It never changes, except for its read state and its one ruling. Ids look like `ob-k3f9q2`; its URL is `obelus://case/<id>`. | "session": `SessionId`, `obelus://session/<id>`, store directories, CLI JSON |
| **file**, **filing** | An agent *files* a case. The *filing* is what the agent supplies: title, group and subject. | `Filing`, `NewSession` |
| **subject** | What kind of case it is: a **code review** of a patch, or a **document**, a markdown file the reviewer annotates. The CLI verbs are `obelus review` and `obelus annotate`. | `Subject::Annotate`, "annotate session" |
| **snapshot** | The content under review, captured at filing: a unified patch, or a copy of the document. Never updated; a newer version is a new case. | |
| **description** | Optional markdown that guides the reviewer of a code review. | |
| **attachment** | A file filed with a document, as it was at filing. Today these are the local images it references. | |

## Ruling

| Word | Meaning | Today |
|---|---|---|
| **decide** | What the reviewer does to a pending case. It sends a ruling and makes the case decided. | |
| **verdict** | The outcome: *approved*, *changes requested* or *dismissed*. Its field on the wire is `verdict`. | wire field `decision` |
| **ruling** | Verdict + optional overall **comment** + annotations, both as sent and as stored. The case records when it was decided in `decided_at` beside its ruling. There is no separate "decision" noun. | `Decision` (a ruling plus `decided_at`) |
| **ruling draft** | The reviewer's ruling for one case before it is sent. | `DecisionDraft` |
| **annotation** | A remark anchored to part of the snapshot: its **comment** (the text) plus a verbatim **quote** of what it anchors. The UI says annotation too, e.g. the **Annotations** column. | "comment" in UI copy, `CommentsColumn` |
| **anchor** | Where an annotation points: a **diff range** (`old`/`new` line ranges) in a code review, or a **block** (file and lines, optionally narrowed to a table cell's **columns** or an image **region**) in a document. | |
| **line selection** | The diff lines the reviewer has selected to annotate. | |
| **reviewed** | Only the per-file tickbox in a code review, which collapses a file the reviewer has finished. Part of the ruling draft; it is not sent. | `ReviewedFiles` |

## Failures

| Word | Meaning | Today |
|---|---|---|
| **local error** | A CLI failure on the caller's side: bad arguments, an unreadable or blank file, `git` failing, nothing to review, an oversized request or unusable content, no obelus home. The agent fixes its call. Exit `1`. | |
| **daemon error** | A CLI failure on obelusd's side: not running or unreachable, an unknown case, a protocol error. Exit `2`. | |

## Words not to use

- **queue**: say docket. macOS's "main dispatch queue" is unrelated.
- **session**: say case.
- **decision** as a noun: say ruling, or verdict for the outcome alone. "Decide" and "decided"
  stay.
- **done**: say decided.
- **usage error** for exit `1`: say local error.
- **comment** for an anchored remark: say annotation. Comment is its text, or the ruling's
  overall comment.
- **reviewed** for a case: say read.
- **annotate session**: say document.
