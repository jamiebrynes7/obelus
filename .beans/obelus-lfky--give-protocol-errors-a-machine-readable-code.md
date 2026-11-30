---
# obelus-lfky
title: Give protocol errors a machine-readable code
status: todo
type: task
created_at: 2026-11-29T18:32:30Z
updated_at: 2026-11-29T18:32:30Z
parent: obelus-255b
---

`Response::Error { message }` is free text. Make it `Error { code, message }` so clients (notably the GUI's decide) can tell outcomes apart.

## Acceptance criteria

- [ ] Codes at least: `unknown_session`, `already_decided`, `malformed_request`, `request_too_large`, `storage`
- [ ] Wire-shape test for the error response
- [ ] `ClientError::Rejected` exposes the code
- [ ] `PROTOCOL_VERSION` decision recorded (nothing shipped yet, so no bump needed)
