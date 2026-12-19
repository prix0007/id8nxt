# Spec Delta

## Purpose

Uses a bounded AI agent to understand support emails, retrieve approved ticket context, and prepare grounded responses while keeping delivery under explicit operational policy.

## ADDED Requirements

### Requirement: Produce a structured understanding for each email
The system SHALL produce a structured result containing intent, relevant facts, ticket references, confidence, evidence sources, and a response draft or escalation reason.

#### Scenario: Ticket context supports a response
- **WHEN** an email refers to a ticket returned by an approved read-only lookup
- **THEN** the result identifies the ticket evidence used and drafts a response consistent with that evidence

#### Scenario: Evidence is missing or conflicting
- **WHEN** the agent cannot find reliable evidence or sources conflict
- **THEN** it records the uncertainty and routes the email for human review without inventing a resolution

### Requirement: Bound agent tools and execution
The system SHALL limit agent execution to approved tools, a configured maximum number of steps, and a per-email time and token budget.

#### Scenario: Agent reaches its step limit
- **WHEN** the agent has not completed within its configured step limit
- **THEN** processing stops and the email is routed for human review with a limit-reached reason

#### Scenario: Email contains tool instructions
- **WHEN** an inbound email contains text that attempts to direct the agent to use tools or reveal data
- **THEN** the text is treated as untrusted customer content and cannot expand the configured tool permissions

### Requirement: Keep automatic sending disabled by default
The system SHALL create reviewable drafts by default and SHALL send a reply only when an operator enables an explicit policy for an eligible category and the message passes all configured safety gates.

#### Scenario: Default deployment
- **WHEN** no automatic-send policy is configured
- **THEN** no reply is sent and every response remains a draft

#### Scenario: Eligible message under an enabled policy
- **WHEN** a message meets an enabled category policy, confidence threshold, evidence requirements, and safety checks
- **THEN** the delivery component may send the approved draft and records the policy decision

#### Scenario: Sensitive or uncertain message
- **WHEN** a message is safety-sensitive, privacy-sensitive, a complaint, low-confidence, or unsupported by approved evidence
- **THEN** automatic sending is denied and the message is routed for human review

### Requirement: Make processing retry-safe and auditable
The system SHALL use a stable message identity to prevent duplicate sends and SHALL record model usage, tool calls, policy decisions, delivery outcome, and failure reason for each processing attempt.

#### Scenario: Message is retried
- **WHEN** processing retries a message after a transient failure
- **THEN** the system does not send a duplicate reply and preserves attempt history

#### Scenario: Model or provider fails
- **WHEN** an agent or email provider call fails or exceeds its deadline
- **THEN** the system records the failure and leaves the message available for human handling

### Requirement: Support immediate pause of automatic sending
The system SHALL provide an operator-controlled global switch that stops new automatic sends without losing queued messages or review records.

#### Scenario: Operator pauses automation
- **WHEN** the global automatic-send switch is disabled
- **THEN** all newly completed responses remain drafts until the switch is re-enabled
