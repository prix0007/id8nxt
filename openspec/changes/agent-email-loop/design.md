# Design

## Context

See [proposal.md](proposal.md) and the [readiness plan](../../../docs/agent-loop-readiness.md). The current app is a single Rust process that computes a deterministic run from local JSON files and exposes read-only routes. The target workload averages 45 messages per hour across an eight-hour, five-day week; peak volume and response-time goals are not yet known.

## Goals / Non-Goals

**Goals:** Add a resilient, measurable path from incoming message to grounded draft, human decision, or narrowly policy-authorized reply. Preserve the deterministic processor as a fallback and collect usage and review evidence.

**Non-Goals:** Choose the client's providers or retention policy without their input; automate sensitive categories; fine-tune a model on customer or reviewer data; replace the human escalation function.

## Decisions

- **Queue work asynchronously.** Use a durable queue and idempotent worker state so bursts and provider retries do not lose messages or duplicate sends. A synchronous request path would couple mailbox responsiveness to model and ticket-service latency.
- **Keep reasoning separate from permission.** The model returns a structured intent, cited facts, uncertainty, and draft. Deterministic application policy decides whether the result needs review or is eligible for sending. The model receives only approved read tools and cannot invoke the sender directly.
- **Use a staged workflow.** Start with offline replay, then shadow mode, then fully reviewed drafts. Enable narrow auto-send only after client-approved quality gates are met; provide a global pause and retain a review path.
- **Preserve evidence and decisions.** Store message identity, source references, model and tool usage, policy result, reviewer edits, and delivery outcome with retention governed by client policy. This makes corrections actionable and gives the team a way to audit trust.
- **Measure before selecting cost targets.** Capture actual token usage per agent run and use a dated rate card. The readiness document provides a budget range, not a vendor quote or an observed bill.
- **Keep integrations behind adapters.** Confirm mailbox, ticketing, and model providers during discovery, then isolate their credentials and APIs behind provider-specific adapters. This avoids hard-coding a guess about the client's existing systems.

## Risks / Trade-offs

- **Untrusted email may contain prompt injection** → treat message content as data, constrain tools, validate structured output, and never let model output grant permissions.
- **A low confidence score can still be wrong** → use evidence checks and category policies; do not use model confidence alone as a send gate.
- **Audit records increase sensitive-data retention** → minimize stored content, apply access controls, and set deletion periods with the client before a pilot.
- **Model or provider outages can delay replies** → retain the message in the queue, retry with bounded backoff, and expose deterministic/manual fallback.
- **Average weekly volume hides peaks** → size and tune concurrency from observed arrival patterns, queue age, and latency during shadow mode.

## Migration Plan

Deploy behind disabled-by-default agent and automatic-send flags. First run offline evaluation, then shadow mode against live mail, then show drafts for human approval. Roll back by disabling the agent or send flags and route new messages through the existing deterministic/manual path. Do not delete queued items or audit records during rollback; apply the agreed retention policy separately.

## Implementation Prerequisites

Before connecting a real mailbox or sending any email, confirm the client's mailbox and ticket providers, API permissions, model/provider and data residency, data retention, peak-hour load, response-time target, escalation ownership, approved auto-send categories, and numeric launch gates. Track these as discovery tasks before integration tasks.
