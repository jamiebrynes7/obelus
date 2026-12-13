# Image region comments

Date: 2026-12-05
Supersedes: docs/specs/2026-11-28-obelus.md §Out of scope for v1 ("Rendering images referenced
from annotated markdown"), §Store (session directory layout), §Protocol (requests table)

Bean: obelus-mf3m

## Goal

A reviewer reading a filed markdown doc sees the doc's local images, opens one in a lightbox, marks
a rectangular region and comments on it. The agent gets each region comment back as an
annotation: the doc's file and the image block's lines, the image reference, and the region in
the image's own pixels. This is the image counterpart of a line-range comment, and it lets the UI
acceptance pass (docs/specs/2026-11-30-ui-evidence.md) file through obelus instead of plannotator
later.

## Scope

- In: images referenced from an annotate session's markdown.
- Out: a standalone image subject (`obelus annotate shot.png`), images in a review's
  description, SVG, remote images, point (non-rectangle) regions, and carrying regions across
  re-filed sessions.

## Decisions

### What gets captured

An **image reference** is the destination of a markdown image, inline (`![alt](src)`) or
reference-style (`![alt][label]` with a definition), exactly as written in the doc. HTML `<img>`
tags are not image references.

- A destination with a URL scheme (`http:`, `https:`, `data:`, `file:` and so on) or starting
  with `//` (protocol-relative) is **remote**: it is not captured, and the app renders it as its
  alt text, as today.
- Any other destination is **local**: an absolute path, or a path relative to the doc's
  directory, percent-decoded. As in a URL, a query (`?…`) or fragment (`#…`) is not part of the
  path, so `a.png?raw=true` reads `a.png`; a file whose name holds `?` or `#` is written
  `%3F`/`%23`. The image is still named by its reference as written. Every local reference must
  name a readable PNG, JPEG, GIF or WebP file. Otherwise `obelus annotate` refuses to file: it
  exits `1` and lists every bad reference with its reason (empty image path, missing, unreadable,
  unsupported format, too large). An SVG is an unsupported format.
- A reference that appears more than once is captured once.

### Attachments

The session carries image bytes as **attachments**. This is deliberately generic, so another kind
of attached content can be added later.

- An attachment has a `name` (for an image, the reference as written in the doc) and a `kind`.
  `kind` is a closed enum with the single value `image`. Adding a kind bumps the protocol version,
  like every other wire enum.
- The `name` is the one identifier everywhere: in `create`, `attach`, `attachment`, the store
  manifest and an annotation's `image` field.
- Different spellings of one file (`a.png`, `./a.png`, `a.png?raw=true`) are separate
  attachments with the same bytes, and a region comment on one is not shown on the others.
- obelusd reads each image attachment's format and pixel dimensions from its header with the
  **`imagesize`** crate (a new dependency). It refuses an attachment that is not PNG, JPEG, GIF
  or WebP, or whose width or height is 0: an attached image always has area, so no consumer
  re-checks it. The CLI uses the same crate to refuse a bad reference before filing.
- There is no total size cap per session. Each `attach` is one request line, so it sits under
  the existing 16 MiB `MAX_REQUEST_BYTES`: about 12 MiB of image once base64-encoded. The CLI
  checks this before sending and reports an oversized image as a bad reference.

### Filing: create, attach, commit

`create` gains an optional `attachments` list of `{name, kind}`.

- **No attachments:** `create` publishes the session at once, exactly as today. Reviews never
  carry attachments; obelusd answers a review `create` that declares any with
  `malformed_request`.
- **With attachments:** `create` returns the id of a **staged** session. On the same connection
  the CLI sends `attach {id, name, data}` (base64 bytes) for each declared attachment, then
  `commit {id}`. `commit` refuses with `malformed_request` unless every declared attachment has
  been attached. On success it publishes the session: it appears in `list` and `subscribe`'s
  reply, and subscribers get a `created` event. A staged session is in none of them.
- A staged session belongs to the connection that created it. `attach` and `commit` from any
  other connection, or for an unknown or already committed id, are `unknown_session`. Attaching
  an undeclared name or a name twice is `malformed_request`. Attaching bytes that are not a
  usable instance of the declared kind is `unusable_content`, a code added in protocol version 5
  so that the CLI can tell the user's unusable content (exit `1`) from its own bad request
  (exit `2`).
- **A staged session dies with its connection.** When the connection closes before `commit`,
  obelusd discards it. There is no resume: the agent files again.
- In the store, a staged session is a staging entry in `sessions/` that `store/staging.rs`
  already defines. `commit` renames it to `sessions/<id>/`, and the startup sweep of stray
  staging entries discards one a crash left behind. A committed session is therefore always
  complete on disk.

### Store

Added to the session directory, leaving `session.json` and its format unchanged:

```
<root>/sessions/<id>/attachments.json      # manifest: name → {kind, file, width, height}
<root>/sessions/<id>/attachments/<n>       # bytes, named by index
```

An image's `width` and `height` are at least 1, in the manifest and on the wire alike. The rule
arrived after format version 1 and protocol version 5 without bumping either: a manifest holding
a 0 dimension is unreadable, and its session is logged and skipped like any other unreadable
manifest. Only a zero-area image filed before the rule can produce one, which is rare enough not
to warrant a format migration.

A session directory without `attachments.json` (every session filed before this) loads with no
attachments. A session whose manifest cannot be parsed, or names a file that is missing, is
logged and skipped at startup, like a session missing its snapshot: an annotation could be
anchored to an attachment that isn't there.

### Protocol

Version 3 → 4. New requests and fields:

| Request      | Purpose                                                                                   |
|--------------|-------------------------------------------------------------------------------------------|
| `create`     | Gains `attachments: [{name, kind}]`. With any, the session is staged rather than published. |
| `attach`     | `{id, name, data}`: add one declared attachment's bytes (base64) to a staged session.     |
| `commit`     | `{id}`: publish a staged session once all its declared attachments are attached.          |
| `attachment` | `{id, name}`: one attachment of a published session, answered `{kind, data}`.             |

- `get`'s session lists its attachments as `[{name, kind, width, height}]` with no bytes. The app
  fetches each image with `attachment`. An unknown name is `malformed_request`.
- No new error codes.

### Anchor

A region annotation extends the annotate file anchor, the way `columns` narrows `lines`:

```json
{
  "file": "/repo/doc.md",
  "lines": [12, 12],
  "image": "shots/queue.png",
  "region": [40, 120, 300, 80],
  "quote": "![queue](shots/queue.png)",
  "comment": "this row's spacing is off"
}
```

- `file` and `lines` are the doc and the line range of the block holding the image, as for a block
  comment. `image` is the attachment name. `region` is `[x, y, width, height]` in the image's own
  pixels, with the origin at the top left, whatever size it was drawn at.
- `quote` is the image's markdown source, verbatim.
- `region` and `image` come together or not at all, need `file` and `lines`, and cannot be
  combined with `columns`. Width and height are at least 1.
- `decide` refuses with `malformed_request` an image anchor on a review, one whose `image` is not
  one of the session's attachments, or one whose region extends past the image's dimensions.
  This extends the existing `Anchor::fit` check against the session's subject.
- A comment on the whole image is still a block comment on the image's block (no `image` or
  `region`).

### App: inline images

- A local image renders inline where the doc places it, keeping its aspect ratio, at width
  `min(container width, pixel width ÷ display scale factor)`. A 2x screenshot shows at its true
  UI size. The container is the content column, or the table cell for an image in a table, so an
  image never widens a table. Images are never enlarged.
- A remote image renders as its alt text, as today.
- While its bytes load, the image holds a placeholder of its final size: `get` gives the
  dimensions, so layout does not jump. If `attachment` fails or the bytes do not decode, the
  placeholder shows the alt text and the error. The doc stays readable and commentable.
- The image's regions in the current draft (pending) or recorded decision (decided) are drawn
  as outlines on it.
- Clicking the image opens the lightbox. The image's block keeps its block marker for
  whole-image comments.

### App: lightbox

- Opens over the content pane with the image fitted to it. A top bar holds three tools: **zoom**,
  **pan** and **region**. Region is selected when it opens. Esc or clicking outside the image
  closes it. Left and Right step to the previous and next image in document order (block order,
  then position within the block, table cells included), skipping any that cannot open (not yet
  loaded, or with no size) and stopping at the first and last; while a region comment is focused they move its caret instead.
- **Pending session:** dragging with the region tool draws a rectangle. Releasing opens a comment
  box beside it, and saving adds an annotation to the decision draft. The lightbox outlines every
  region on the image, and clicking one edits its comment. A saved region comment also appears as
  an annotation card in the doc margin beside the image's block, like any doc annotation, and
  editing or deleting it there is reflected in the lightbox.
- **Decided session:** read-only. Only zoom and pan are offered. Recorded regions are outlined,
  and hovering one shows its comment.
- Regions are clamped to the image's bounds while drawing, so the app never builds an anchor that
  `decide` refuses.

## Architecture and data flow

```
obelus annotate doc.md
  parse markdown → local image references → read + check each (imagesize) → refuse on any bad
  create {…, attachments}            → staged id
  attach {id, name, data} × n
  commit {id}                        → session published, `created` event
                                        (one connection; dropped before commit ⇒ discarded)

app opens session
  get {id}                           → snapshot + attachments [{name, kind, width, height}]
  attachment {id, name} × n          → bytes, decoded and drawn inline
  lightbox region + comment          → draft annotation {file, lines, image, region, quote, comment}
  decide {id, ruling}                → obelusd checks the anchor fits subject + attachments

obelus wait / decision               → annotations, image ones included, unchanged in shape otherwise
```

- **obelus-protocol:** `AttachmentKind`, attachment declarations and metadata, the
  `attach`/`commit`/`attachment` messages, the image-region anchor with its validation, and
  version 4.
- **obelus (CLI):** finding image references with the workspace's `markdown` crate (the parser
  the app uses, so both agree on what is an image and on its destination), resolving and
  checking them, and the create/attach/commit sequence.
- **obelusd:** staged sessions held per connection, attachment validation, the manifest and files
  in the store, the `attachment` reply, and checking image anchors on `decide`.
- **obelus-app:** inline image blocks, the lightbox, region drafts and their cards, and outlines
  in the decided view.

## Error handling

| Failure                                             | Outcome                                                         |
|-----------------------------------------------------|-----------------------------------------------------------------|
| Local reference missing / unreadable / not a supported format / too large | CLI exits `1` listing every bad reference; nothing is filed. |
| CLI dies or connection drops before `commit`        | Staged session discarded; nothing is visible.                   |
| obelusd dies with a staged session                  | Startup sweep discards the staging entry.                       |
| `attach` bytes are not a usable instance of the declared kind | `unusable_content`; the CLI reports it and exits `1`. |
| `commit` with attachments missing                   | `malformed_request`.                                            |
| Stored manifest unreadable or file missing at startup | Session logged and skipped, never deleted.                    |
| `attachment` fetch fails or the image does not decode in the app | Placeholder with alt text and error; rest of doc usable. |
| Region anchor outside the image, or on an unknown image | `decide` answers `malformed_request`.                       |

## Testing seams

- **obelus-protocol unit tests:** the wire shape of the new requests, attachments and the region
  anchor, with round trips and rejected shapes (as `decision.rs` and `messages.rs` test them
  today).
- **obelusd integration tests** over the socket: create → attach → commit publishes. A dropped
  connection discards. Another connection cannot attach or commit. Commit with attachments missing
  is refused. Mismatched bytes are refused. A stray staged entry is swept at startup. `attachment`
  returns the bytes. `decide` checks image anchors.
- **CLI snapshot tests** against temp dirs: relative, absolute, percent-encoded and repeated
  references. Remote references are skipped. Missing and unsupported files refuse.
- **App view-model unit tests:** region drag → clamped pixel region → annotation, and inline width
  across scale factors and containers.
- **UI scenarios** (`producing-ui-evidence`): a doc with an inline image, an image in a table cell,
  the lightbox with a region drawn, and a decided session's outlined regions.
