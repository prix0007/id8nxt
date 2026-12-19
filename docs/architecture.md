# System architecture

```mermaid
flowchart LR
    inbox[Sample inbox JSON] --> loader[Dataset loader]
    tickets[Service ticket export] --> loader
    loader --> triage[Deterministic triage engine]
    loader --> agent[Optional agent-assisted draft mode]
    agent --> model[OpenAI Responses API]
    agent --> ticketlookup[Exact-match read-only ticket tool]
    triage --> output[Run output in memory]
    agent --> output
    triage --> file[output.json]
    output --> rest[Axum REST routes]
    output --> rpc[JSON-RPC 2.0 endpoint]
    spec[OpenRPC 1.2.6 document] --> rpcclient[JSON-RPC clients]
    rpc --> rpcclient
    rest --> dashboard[Dashboard or API client]
    output -->|REST results| rest
    output -->|JSON-RPC results| rpc
```

The process loads the inbox and ticket export once. Deterministic processing is the default; setting `AGENT_MODE=1` opts into model-assisted drafts with a bounded ticket lookup loop and usage accounting. Every agent draft requires human review. It writes the run to `output.json`; when `SERVE=1`, the same run is served through read-only REST and JSON-RPC interfaces. `/openrpc.json` describes the JSON-RPC methods for client generation and discovery. There is no mailbox ingestion, durable queue, review-decision store, or email sender yet.
