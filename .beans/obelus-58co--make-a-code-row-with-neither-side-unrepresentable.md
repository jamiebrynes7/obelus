---
# obelus-58co
title: Make a code row with neither side unrepresentable in obelus-diff
status: todo
type: task
created_at: 2026-12-26T18:06:28Z
updated_at: 2026-12-26T18:06:28Z
parent: obelus-04d3
---

Found by the code review of obelus-rvec. True on main before that change.

`DisplayRow::Code { original: Option<usize>, modified: Option<usize>, .. }` can hold `(None, None)`. `render_code_row` guards against it at runtime with `LineId::representing(..).expect("a code row shows at least one side")` (it was an `unreachable!` before). An enum of the sides a row shows (both, original only, modified only) would remove that state.

## Todo

- [ ] Replace the two `Option` fields with a type that always holds at least one side
- [ ] Drop the `expect` in `render_code_row`
