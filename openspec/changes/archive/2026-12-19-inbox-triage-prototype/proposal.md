# Proposal

## Why

The team needs a useful, reviewable first step for the supplied inbox before considering automated replies. The prototype processes the sample data end to end, keeps sensitive or uncertain cases with a human, and exposes results for review.

## What Changes

- Classify all supplied messages deterministically and join exact ticket identifiers against the supplied export.
- Produce evidence-based draft replies and escalate sensitive, uncertain, and policy-sensitive cases for human review.
- Persist the complete run output and expose read-only REST and JSON-RPC interfaces with an OpenRPC description.
- Add a Docker workflow, client note, and architecture diagram.

## Capabilities

### New Capabilities
- `inbox-triage`: Deterministic message classification, ticket matching, review escalation, and draft generation.
- `inbox-api`: Read-only REST and JSON-RPC access to triage results and analytics, with OpenRPC discovery.

### Modified Capabilities

## Impact

The Rust application and its sample output are affected. New HTTP routes expose the existing run without mutations. No external service, model, or email provider is called.
