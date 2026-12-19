# Proposal

## Why

At 1,800 support emails per week, the deterministic sample prototype needs a staged path toward useful agent-assisted replies without trading speed for unsafe or untrusted answers. The client also needs a believable operating-cost estimate, a team review process, and a clear demonstration before deciding whether to pilot automated sending.

## What Changes

- Add an agent loop that interprets messages, retrieves only approved ticket context, drafts a grounded response, and records evidence and usage.
- Keep human review and correction available; make send eligibility policy-controlled, disabled by default, and reversible with a kill switch.
- Define a phased rollout from offline replay to reviewed drafts, limited allowlisted sends, and measured expansion.
- Document capacity and API-cost assumptions for 1,800 emails per week, plus cost measurement needed for a reliable estimate.
- Record and link a short demonstration of the current sample application running, clearly distinguishing it from the not-yet-built agent loop.

## Capabilities

### New Capabilities
- `agent-email-processing`: Model-assisted understanding, approved context retrieval, draft generation, policy-gated delivery, and audit records.
- `human-review-loop`: Review, correction, override, and quality feedback used to build team trust and tune automation.

### Modified Capabilities
- `inbox-triage`: Replace the prototype's deterministic-only, never-send constraint with a model-assisted path while retaining deterministic fallback and default human review.

## Impact

The Rust processor and HTTP service would gain an asynchronous agent workflow, approved read-only ticket tools, outbound email integration, an audit trail, and operational controls. Email/ticket providers, model, retention policy, response-time target, and send-eligible categories must be selected before integration work begins. Documentation and the README will include the estimate, review process, and demo recording.
