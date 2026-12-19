# Spec Delta

## Purpose

Gives support staff a clear way to review agent recommendations, correct drafts, capture decisions, and measure whether automation is earning trust.

## ADDED Requirements

### Requirement: Present reviewable evidence
The system SHALL show the original message, proposed intent and reply, ticket evidence used, confidence, escalation reasons, and model/tool usage to the reviewer.

#### Scenario: Review an agent draft
- **WHEN** a reviewer opens an item in the review queue
- **THEN** the evidence needed to verify the proposed answer is available alongside the draft

### Requirement: Record reviewer decisions
The system SHALL let a reviewer approve, edit, reject, or escalate a draft and SHALL preserve the original draft and resulting decision as an audit record.

#### Scenario: Reviewer edits a draft
- **WHEN** a reviewer changes the proposed response and approves it
- **THEN** the system records the original and final text, reviewer, timestamp, and decision

#### Scenario: Reviewer rejects a draft
- **WHEN** a reviewer rejects or escalates a draft
- **THEN** the system records the reason and does not send that draft

### Requirement: Measure quality and workload
The system SHALL report review volume, approval and edit rates, escalation reasons, unsupported-answer findings, delivery failures, and processing latency.

#### Scenario: Team evaluates a pilot
- **WHEN** an operator reviews pilot metrics for a selected period
- **THEN** the report provides counts and rates needed to compare agent output with team decisions

### Requirement: Use corrections as feedback only under data policy
The system SHALL NOT use reviewer corrections to train or improve a model unless the client has explicitly approved that use under the agreed data policy.

#### Scenario: No training consent
- **WHEN** reviewer corrections are collected without explicit model-improvement approval
- **THEN** the corrections remain operational records and are not sent for model training
