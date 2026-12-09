---
# obelus-fww2
title: Daily-drive obelus on defiant
status: todo
type: epic
created_at: 2026-12-09T15:31:02Z
updated_at: 2026-12-09T15:31:02Z
---

**Goal:** Use obelus every day on defiant, with this repo's review workflows (and the global skills when they run here) going through obelus while everything else keeps plannotator.

**Spec:** docs/specs/2026-12-09-daily-driving.md

**Testing seam:** defiant's `darwin-rebuild build` and a manual check after the switch; for the skills, the first bean worked end to end through obelus; for the guard, piping `PreToolUse` payloads into the hook.
