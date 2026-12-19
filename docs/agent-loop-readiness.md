# Agent loop readiness plan

This is a planning estimate for moving from the deterministic sample prototype to an agent-assisted support workflow. The app now has an opt-in OpenAI Responses API draft loop for the local sample data; the linked screen recording shows the deterministic baseline because no API key is configured in this workspace. Real mailbox/ticket integrations, durable queueing, reviewer-decision storage, and email sending remain future work.

## Target flow

```mermaid
flowchart LR
    mail[Inbound mailbox] --> queue[Durable queue]
    queue --> worker[Bounded agent worker]
    worker --> model[Language model]
    worker --> ticket[Read-only ticket lookup]
    worker --> policy[Deterministic policy gate]
    policy -->|Review required| review[Human review queue]
    policy -->|Allowlisted and enabled| sender[Email sender]
    policy -->|Default| review
    review --> audit[Decision and correction audit]
    sender --> audit
    audit --> metrics[Quality, workload, cost metrics]
```

The model interprets and drafts; application code owns permission checks and delivery. The model must not send mail directly. Every result keeps the source message, ticket evidence, model usage, policy decision, reviewer changes, and final delivery outcome linked by a stable message ID.

## Weekly capacity

At 1,800 emails per week, a five-day schedule averages 360 emails per day. Over an eight-hour day, that is about 45 emails per hour. A queue and adjustable worker pool can absorb bursts and provider delays; actual peak-hour volume and the response-time target are still needed before setting worker counts or an SLA.

Reviewer load depends on both review rate and time per item:

| Portion needing review | Items/week | At 30 seconds each | At 1 minute each |
| --- | ---: | ---: | ---: |
| 100% during assisted rollout | 1,800 | 15 hours | 30 hours |
| 30% after a measured low-risk allowlist | 540 | 4.5 hours | 9 hours |
| 20% after a measured low-risk allowlist | 360 | 3 hours | 6 hours |

These are workload scenarios, not promised automation rates. Start with all drafts reviewed, measure actual time and corrections, and only then decide whether a category is safe to remove from mandatory review.

## Rough model API cost

The following uses OpenAI Standard API token rates checked on December 19, 2026 as a reference, not a selected model commitment. GPT-6.1 Terra is listed at $1 per million input tokens and $5 per million output tokens; GPT-6 Luna is $0.10 input and $0.50 output. The pricing page also notes that model/tool-specific calls can add charges. See [OpenAI API pricing](https://developers.openai.com/api/docs/pricing).

Assumptions below count all model turns in the agent loop per email, including repeated prompt context, ticket context, and the final draft. They are intentionally estimates until a representative pilot records token usage:

| Scenario | Input tokens/email | Output tokens/email | Weekly tokens at 1,800 emails | GPT-6.1 Terra | GPT-6 Luna |
| --- | ---: | ---: | --- | ---: | ---: |
| Lean loop | 4,000 | 800 | 7.2M input, 1.44M output | about $14/week, $62/month | about $1.44/week, $6/month |
| Multi-step / long-context | 10,000 | 2,000 | 18M input, 3.6M output | about $36/week, $156/month | about $3.60/week, $16/month |

Monthly figures use 4.33 weeks. These figures exclude email and ticketing licenses, hosting, observability, human review, and retries or tools beyond the token assumptions. A low-cost model is only a viable option if it meets the quality gates; do not pick on token price alone. The current deterministic implementation makes no model calls and incurs no model API charges.

## Review and trust process

1. **Offline evaluation:** replay the supplied 24 messages plus a representative historical sample. Support staff label intent, correct ticket facts, safe response, and whether a case must escalate. Have a second reviewer adjudicate disagreements and keep the resulting set as a regression benchmark.
2. **Shadow mode:** process live emails without showing drafts to customers. Compare agent results with normal team handling; record exact-ticket accuracy, unsupported claims, missed escalation, edits, latency, and cost.
3. **Reviewed drafts:** show the email, draft, cited ticket facts, confidence, escalation reasons, and model/tool trace. Let staff approve, edit, reject, or escalate. Preserve both original and corrected text, reviewer and timestamp, and correction reason.
4. **Narrow automatic replies:** only after the team accepts measured quality gates, enable one low-risk category at a time. Keep safety issues, complaints, personal data, refunds, cancellations, ambiguous tickets, and low-confidence items in human review. Require a global pause switch, duplicate-send prevention, and audit trail.
5. **Weekly calibration:** review samples of approved and auto-sent replies, look at customer reopens/complaints, false escalations, edits, and response time. Tighten or pause categories when quality drops. Corrections are operational records; do not use them for model training without client approval.

Suggested trust measures are grounded-answer accuracy, critical escalation misses, material edit rate, reject/escalate rate, customer reopen rate, automatic-send precision, processing latency, and actual cost per email. The client and team should set numeric launch thresholds after shadow-mode results rather than treating an untested threshold as a guarantee.

## Decisions needed before integration

- Which mailbox and ticketing platforms are authoritative, and what read/send permissions can the client grant?
- Which model/provider and data-retention or regional-processing requirements apply?
- What are peak-hour volume, response-time target, support hours, and escalation owner?
- Which low-risk category may eventually auto-send, and who owns the policy and pause switch?
- How long should messages, drafts, corrections, and audit records be retained?
