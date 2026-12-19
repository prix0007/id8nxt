# Tasks

## 1. Discovery and quality baseline

- [ ] 1.1 Confirm mailbox, ticketing, and model providers; verify the agreed API permissions and data-residency requirements are documented before credentials are created.
- [ ] 1.2 Agree on retention periods, escalation owners, peak-hour volume, service hours, and response-time targets; verify client sign-off is recorded before live integration.
- [ ] 1.3 Build a privacy-approved labeled evaluation set beyond the 24-message sample; verify two support reviewers adjudicate intent, ticket evidence, safe reply, and escalation labels.
- [ ] 1.4 Define numeric quality gates and auto-send categories with the client; verify critical safety/privacy miss criteria and a named policy owner are recorded before any auto-send flag is enabled.

## 2. Agent processing and safeguards

- [ ] 2.1 Add durable queued processing with stable message IDs, bounded concurrency, and idempotency; verify retry and duplicate-delivery tests prove an email is never sent twice.
- [x] 2.2 Add structured Responses API output and the exact-match read-only ticket lookup tool; verify the local mock-server test exercises a tool round-trip, exact matching, token accounting, and PII redaction without calling a live model.
- [ ] 2.3 Build the offline evaluation suite for grounding, missing/conflicting evidence, malformed output, and prompt-injection text; verify reviewed labels cover the client-approved evaluation set.
- [ ] 2.4 Add a deterministic policy gate separate from the model, default all responses to review, and implement a global pause switch; verify tests prove model output cannot send mail directly and the disabled default sends nothing.
- [ ] 2.5 Add bounded retries, timeout/fallback behavior, and per-attempt token/tool usage records; verify simulated provider failures preserve the message for human handling and expose measured cost.
- [x] 2.6 Update the container builder to a Rust version compatible with the new dependency set; verify `docker build -t kelvin-inbox:local .`, Docker `cargo test`, and health/analytics smoke requests succeed.

## 3. Human review and rollout

- [ ] 3.1 Build a review queue with original message, draft, ticket evidence, confidence, and reasons; verify reviewers can approve, edit, reject, and escalate.
- [ ] 3.2 Persist reviewer decisions and corrections under the agreed retention policy; verify audit records retain original and final text, decision, reviewer, time, and reason without using corrections for training absent approval.
- [ ] 3.3 Run shadow mode against live traffic and report accuracy, critical misses, material edits, escalations, latency, and cost; verify weekly results meet client-approved gates before moving to reviewed drafts.
- [ ] 3.4 Pilot reviewed drafts, then enable one low-risk category only after explicit approval; verify auto-send precision, duplicate-send protection, rollback, and pause behavior before expanding categories.

## 4. Capacity, cost, and demo artifacts

- [x] 4.1 Document the 1,800-email/week capacity, reviewer-hour scenarios, model-cost assumptions, and phased trust process; verify the assumptions and dated rate source are in `docs/agent-loop-readiness.md`.
- [x] 4.2 Record the current local prototype without exposing message bodies; verify `scripts/demo.sh` prints aggregate counts and OpenRPC methods and `docs/media/triage-demo.mp4` is linked from the README.
- [ ] 4.3 Load-test using observed peak-hour volume and the agreed response-time target; verify queue age, throughput, retries, and p95 latency meet the signed target.
- [ ] 4.4 Replace the planning estimate with pilot usage; verify the weekly report reconciles recorded input/output tokens and provider rates to actual API spend.
