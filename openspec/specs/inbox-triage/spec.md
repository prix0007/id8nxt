# inbox-triage Specification

## Purpose

Processes a supplied support inbox into deterministic triage results that help an operations team review messages and prepare safe draft responses.

## Requirements

### Requirement: Process the complete inbox
The system SHALL produce one triage result for every message in the supplied inbox and report the total message count.

#### Scenario: Sample inbox is processed
- **WHEN** the application processes the supplied 24-message inbox
- **THEN** the output contains 24 results and reports a message count of 24

### Requirement: Match service tickets exactly
The system SHALL match a detected ticket identifier only to an identical ticket identifier in the supplied ticket export.

#### Scenario: Ticket identifier matches an exported ticket
- **WHEN** a message contains an identifier that exactly matches an exported ticket
- **THEN** the result includes that ticket's status and may use its exported schedule in a draft

#### Scenario: Ticket identifier is absent from export
- **WHEN** a message contains a ticket identifier with no exact export match
- **THEN** the result does not infer a ticket status and flags the result for human review

### Requirement: Escalate sensitive and uncertain cases
The system SHALL flag messages that are sensitive, policy-sensitive, or below the configured confidence threshold for human review.

#### Scenario: Safety concern
- **WHEN** a message describes a potential product safety concern
- **THEN** the result is marked for human review

#### Scenario: Sensitive identity data
- **WHEN** a message contains sensitive identity information
- **THEN** the result is marked for human review and does not expose the identity number in debug output

#### Scenario: Low confidence classification
- **WHEN** a result has confidence below the configured review threshold
- **THEN** the result is marked for human review and includes a review reason

### Requirement: Do not send automated replies
The system SHALL treat generated replies as drafts and SHALL NOT send email or call an AI model while processing the inbox.

#### Scenario: Draft generation
- **WHEN** the system generates a reply for a message
- **THEN** it returns the text as a draft without sending it to the customer

#### Scenario: Deterministic usage record
- **WHEN** a run is produced by the deterministic processor
- **THEN** its usage record identifies the deterministic source and has null model token and cost fields
