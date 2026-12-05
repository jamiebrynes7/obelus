---
# obelus-865m
title: Make the 'Decided $timestamp' label on done sessions read cleanly
status: completed
type: task
priority: normal
created_at: 2026-12-05T15:24:22Z
updated_at: 2026-12-05T16:37:29Z
parent: obelus-255b
---

From the e2e pass. The 'Decided <timestamp>' text on done sessions looks clunky. Give it a cleaner form, e.g. a relative or shorter date, and styling that fits the row.

## Summary of Changes

The label under the verdict in a done session's header drops the "Decided" prefix (per acceptance) and names the day relative to now in the local time zone: "Today at 14:32", "Yesterday at 23:59", "3 Dec at 09:05" within the year, "31 Dec 2025" for another year. The formatting is the pure `relative_day` in `session_labels.rs`, unit-tested across day, year and zone boundaries. The window's 60s re-render loop is renamed (`RELATIVE_LABEL_REFRESH`, `rerender_as_time_passes`) since it now also keeps this label current past midnight.
