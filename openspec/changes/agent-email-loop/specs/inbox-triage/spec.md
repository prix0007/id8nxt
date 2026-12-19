# Spec Delta

## MODIFIED Requirements

### Requirement: Do not send automated replies
The system SHALL keep replies as drafts by default. The system MAY call an AI model to understand messages and prepare drafts. The system SHALL send automatically only when an operator enables an explicit policy for an eligible category and the message passes configured safety, confidence, and evidence gates.

#### Scenario: Draft generation
- **WHEN** the system generates a reply and no automatic-send policy is configured
- **THEN** it returns the text as a draft without sending it to the customer

#### Scenario: Eligible message under an enabled policy
- **WHEN** a message passes the enabled category policy and every configured send gate
- **THEN** the system may send the approved response and records model usage and the policy decision

#### Scenario: Safety and sensitive-data escalation
- **WHEN** processing identifies a safety concern, sensitive identity information, or unsupported low-confidence answer
- **THEN** the system flags the message for human review and does not automatically send a reply

#### Scenario: Deterministic usage record
- **WHEN** a run is produced by the deterministic processor
- **THEN** its usage record identifies the deterministic source and has null model token and cost fields
