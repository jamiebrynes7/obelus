# Code style

How Rust in this repo is organized and written. Tools check what they can. The rest is here,
and code review holds new code to it. The words to use for domain concepts are in
[vocabulary.md](vocabulary.md).

## What the tools enforce

| Rule | Tool | Says |
|---|---|---|
| `no-comments-*` | ast-grep | No comments in `.rs`, `.nix`, `.yml`. Reasoning goes in names, types, tests and the commit message. |
| `no-reexport` | ast-grep | No `pub use` / `pub(crate) use`. Use an item at the path of the module that defines it. |
| `underscore-name-one-word` | ast-grep | An `_`-prefixed binding, parameter or field is one word: `_guard`, not `_ignored_once_the_app_has_quit`. |
| `no-sibling-test-module` | ast-grep | No `mod foo_tests;`. Tests live in the module they test. |
| `no-gpui-kit-diff`, `no-refresh-while-drawing`, `no-gpui-in-view-models` | ast-grep | See each rule's `note`. |
| `allow_attributes`, `allow_attributes_without_reason` | clippy | Suppress a lint with `#[expect(lint, reason = "...")]`, never `#[allow]`. |
| `self_named_module_files` | clippy | A module with children is `foo/mod.rs`, not `foo.rs` beside `foo/`. |

### The ratchet

Some ast-grep rules carry an `ignores:` list. That list holds the files that broke the rule when
the rule landed. It only shrinks:

- When you fix a listed file, delete its entry in the same change.
- Never add an entry. New code follows the rule.
- When a list is empty, delete the `ignores:` key.

## Types own their behaviour

- **Constructors live on the type.** Write `Ruling::approved()`, not a free `fn approval() -> Ruling`.
  Don't spell out a struct literal with `comment: None, annotations: Vec::new()` in fifteen places.
  Test-only constructors go in the crate's `test_support`.
- **Use `From` / `TryFrom` for plain conversions.** Keep `X::of(&y)` for derived views that compute
  something, like `PendingOrder::of(&docket)`.
- **A free function whose first argument is a type is usually a method on that type.** Examples:
  `verdict_label(verdict)` → `verdict.label()`, and `read_layer(path) -> SettingsLayer` →
  `SettingsLayer::read(path)`. Presentation mappings of a domain type, such as colours and labels,
  go in an extension trait in the UI crate, not on the domain type. obelus-diff is the exception:
  it is a gpui component, and its document types (`DiffSide`, `DiffFileStatus`) are the
  component's own presentation model, so their colours and labels are methods on them.
- **Use the type that exists.** Pass a `LineId`, not a `(file, side, ix)` triple. Don't pack fields
  into a bare `u64` and unpack them with free functions; give the key a type. Prefer an enum to a
  `bool` parameter or return value whose meaning needs explaining.
- **Inline one-call wrappers** that only rename or forward a call.
- **Keep an `impl` block next to its type**, in the same file and near the definition.

## Modules

- **Group by concept.** When a directory passes about a dozen sibling modules, or several files
  share a prefix (`file_tree_items`, `file_tree_source`), nest them (`file_tree/{items,source}.rs`).
- **No file for one item with one caller.** A 5-line module belongs with the code that uses it.
- **One name, one module.** Don't have `crate::content` and `crate::ui::content` side by side.
- **Tests.**
  - Unit tests go in the module's own `#[cfg(test)] mod tests`, inline or as `foo/tests.rs`.
  - Feature tests of a crate go under one tests module.
  - A crate's integration tests are one test binary, `tests/<name>/main.rs`, with a `support.rs`
    module for shared helpers. Don't copy a helper into each test file.
- **No god files.** When one type does several jobs, give each job its own module with its own
  `impl` block, and split its tests the same way.

## Visibility

- **No facades.** An item is reachable at the path of the module that defines it. Make that module
  `pub` if other crates use it, and `pub(crate)` if only this crate does.
- Inside a private module, write `pub(crate)` rather than bare `pub`, so the visibility says
  what is meant.
- **Fields are private, with methods**, unless the type is plain data. Code outside a type doesn't
  set its fields (`self.comments_column.hidden = false`).
- **Test-only items go in `test_support`**, behind the `test-support` feature. Don't add
  `#[cfg(test)] pub fn` to production types.

## Names do not stand in for comments

The no-comments rule is not met by moving the comment into a name. If a name needs a sentence,
change the type or the shape of the code instead.

- **Ignore a `Result` with `.ok();`**, not `let _undelivered_without_subscribers = tx.send(..)`.
  Where several sites do this, extract the operation (`fn announce(&self, event)`). Handle a
  failed `WeakEntity::update` the same way everywhere: `.ok()`.
- **Keep-alives.** Hold a view's subscriptions in one `_subscriptions: Vec<Subscription>` field,
  or `.detach()` them when they live as long as the app. Use one-word guards: `_guard`, `_context`.
- **No policy in attribute strings or aliases.** Write `#[must_use]` without a sentence, and don't
  write `type StagedByThisConnection = BTreeSet<SessionId>`. Return an enum, or make a newtype
  with methods.
- **Test names may be long.** Test helpers, constants and production identifiers may not.
- **Use the domain words** from [vocabulary.md](vocabulary.md).

## Domain logic and presentation

- **Domain logic doesn't depend on the UI framework.** `obelus-core` (being extracted from
  obelus-app) has no gpui dependency, and Cargo enforces that. Until then, `queue/` and `content/`
  are held to it by `no-gpui-in-view-models`.
- **Models don't take a view's context.** A domain type that needs `Context<QueueWindow>` or a
  `Window` is presentation code in the wrong place.
- **Widgets live in the UI.**
  - A draft's text is a `String` in the domain.
  - A UI-side struct owns the input entities and copies edits into the model on the input's
    change event.
  - The UI writes back to an editor only where the model changed the text itself, and only after
    checking that the text actually differs.
- **`render` doesn't change state.** Create, subscribe and relabel in the open, settle and observe
  paths.

## Errors

- **Error types are enums, not `String`.** Wrap a typed source with `#[from]`; don't flatten it with
  `.to_string()`.
- **Convert one error to another in one place.** For example, `StoreError` becomes a `Response`
  in one place, not at each call site.

## Tests

- **Write a shared helper once.** If a helper or fixture exists (`wait_until`, a `TestDaemon`
  method, a `test_support` constructor), use it; if two test files need the same helper, move it to
  support.
- **Test constants derive from production constants**, e.g. `RESTART_GRACE * 2`. A name like
  `LONGER_THAN_THE_RESTART_GRACE` silently becomes false when production changes.
- **Don't reimplement production logic in a test helper**: call the production code.
