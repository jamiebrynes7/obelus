---
# obelus-j8qj
title: Archive completed beans on a schedule in CI
status: completed
type: task
created_at: 2026-12-13T16:38:50Z
updated_at: 2026-12-13T16:38:50Z
---

Add a weekly GitHub Actions workflow that runs jamiebrynes7/beans-archive-action, mirroring nimbus.

## Summary of Changes

Added .github/workflows/archive-beans.yml: weekly (Mon 05:00 UTC) plus manual dispatch; loads the poppet-bot GitHub App credentials from 1Password, mints an app token, and runs beans-archive-action pinned to the same commit as nimbus.
