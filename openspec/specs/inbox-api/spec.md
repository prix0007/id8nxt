# inbox-api Specification

## Purpose

Provides read-only HTTP interfaces so operations staff and downstream clients can inspect inbox triage results, service health, and aggregate analytics.

## Requirements

### Requirement: Provide REST views of the run
The system SHALL expose health, complete run, message list, and analytics summary through read-only HTTP GET routes.

#### Scenario: Read the complete run
- **WHEN** a client requests `GET /v1/run`
- **THEN** the response contains the complete triage output

#### Scenario: Read messages and analytics
- **WHEN** a client requests `GET /v1/messages` or `GET /v1/analytics/summary`
- **THEN** the response contains the message rows or aggregate counts and estimated cost

### Requirement: Provide JSON-RPC methods
The system SHALL expose `health`, `inbox.getRun`, `inbox.listMessages`, and `inbox.getAnalyticsSummary` as parameterless JSON-RPC 2.0 methods at `POST /rpc`.

#### Scenario: Successful JSON-RPC request
- **WHEN** a client sends a valid JSON-RPC 2.0 request for a supported method
- **THEN** the response returns the corresponding result with the request identifier

#### Scenario: Unknown method
- **WHEN** a client requests a method that is not supported
- **THEN** the response contains JSON-RPC error code `-32601`

#### Scenario: Notification
- **WHEN** a client sends a valid request without an identifier
- **THEN** the method executes without a JSON-RPC response body

### Requirement: Publish OpenRPC discovery
The system SHALL expose an OpenRPC document at `GET /openrpc.json` that describes the supported JSON-RPC methods and their result schemas.

#### Scenario: Discover RPC methods
- **WHEN** a client requests `GET /openrpc.json`
- **THEN** the response identifies the OpenRPC version and lists the supported JSON-RPC methods

### Requirement: Keep API operations read-only
The system SHALL NOT mutate tickets, inbox messages, or triage results through its HTTP interfaces.

#### Scenario: Read API request
- **WHEN** a client invokes any exposed HTTP method
- **THEN** it receives data without changing the underlying run or sending a customer email
