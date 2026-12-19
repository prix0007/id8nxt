# System architecture

```mermaid
flowchart LR
    inbox[Sample inbox JSON] --> loader[Dataset loader]
    tickets[Service ticket export] --> loader
    loader --> triage[Deterministic triage engine]
    triage --> output[Run output in memory]
    triage --> file[output.json]
    output --> rest[Axum REST routes]
    output --> rpc[JSON-RPC 2.0 endpoint]
    spec[OpenRPC 1.2.6 document] --> rpcclient[JSON-RPC clients]
    rpc --> rpcclient
    rest --> dashboard[Dashboard or API client]
    spec --> rpcclient
    rest -. GET /health, /v1/run, /v1/messages, /v1/analytics/summary .-> output
    rpc -. health, inbox.getRun, inbox.listMessages, inbox.getAnalyticsSummary .-> output
```

The process loads the inbox and ticket export once, then creates deterministic triage results. It writes the run to `output.json`; when `SERVE=1`, the same run is served through read-only REST and JSON-RPC interfaces. `/openrpc.json` describes the JSON-RPC methods for client generation and discovery. No request mutates tickets, sends email, or changes the computed run.
