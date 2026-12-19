# Tasks

## 1. Deterministic inbox triage

- [x] 1.1 Process all 24 sample messages and write complete results to `output.json`; verify the output reports 24 messages and contains 24 result rows.
- [x] 1.2 Match ticket IDs exactly and escalate safety, sensitive-data, and uncertain cases; verify with the Rust unit tests for exact matching and escalation.
- [x] 1.3 Generate drafts without model calls or email delivery; verify output usage records identify deterministic processing and leave model and cost fields null.

## 2. Read-only service API

- [x] 2.1 Expose health, run, message, and analytics REST routes; verify the in-process HTTP smoke test exercises each route.
- [x] 2.2 Add parameterless JSON-RPC methods and the OpenRPC description; verify the in-process smoke test checks `/rpc`, `/openrpc.json`, and all 24 listed messages.
- [x] 2.3 Run the full suite in the Rust Docker image; verify `docker run --rm -v "$PWD:/app" -w /app rust:1.85-bookworm cargo test` passes.

## 3. Delivery documentation

- [x] 3.1 Write the client note with delivered scope, next steps, and pushback on Monday auto-send; verify it is present in `CLIENT_NOTE.md` and under one page.
- [x] 3.2 Document runtime/API usage and the system architecture; verify `README.md` links to the Mermaid diagram in `docs/architecture.md`.
