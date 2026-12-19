# Kelvin inbox triage prototype

A Rust sample inbox processor with a review queue and read-only analytics API. The initial engine is deterministic: it does not call an AI model or send email.

## Run locally

```sh
cargo run -- data/client-inbox.json output.json
cargo test
```

The output JSON contains one result per input message. Every result includes category, confidence, human-review reasons, optional ticket status and draft, duplicate grouping, and a usage record. Deterministic processing reports `source: deterministic` and null token counts/cost; zero does not imply a zero-cost model call.

## Docker API

```sh
docker build -t kelvin-inbox .
docker run --rm -p 8080:8080 kelvin-inbox
```

- `GET /health`
- `GET /v1/run` — complete output
- `GET /v1/messages` — message result rows
- `GET /v1/analytics/summary` — counts by category, review rate, and estimated API cost
- `GET /openrpc.json` — OpenRPC 1.2.6 description for the JSON-RPC API
- `POST /rpc` — JSON-RPC 2.0 endpoint; methods: `health`, `inbox.getRun`, `inbox.listMessages`, and `inbox.getAnalyticsSummary`

## Optional agent-assisted drafts

The default remains deterministic processing. To opt into OpenAI Responses API drafts for the sample inbox, configure `OPENAI_API_KEY`, then run:

```sh
AGENT_MODE=1 cargo run -- data/client-inbox.json agent-output.json
```

`AGENT_MODEL` defaults to `gpt-6.1-terra`; `gpt-6-luna` is also supported. The agent can call one read-only exact ticket lookup tool scoped to ticket IDs found in the email, is limited to three model turns and two tool calls per email, redacts 12-digit identity numbers before sending content to the provider, and records returned token usage and estimated API cost when rates are known. Every agent-generated draft is marked for human review. This prototype has no mailbox connector or email-sending adapter, so it cannot ingest live mail or send replies. Agent mode sends the remaining sample email content to the configured model provider; use it only after the client's privacy and data-handling requirements are approved.

The analytics endpoints are read-only JSON interfaces intended for later ingestion by a dashboard or analytics pipeline.

JSON-RPC calls use the standard JSON-RPC 2.0 request and response envelope. All methods take no parameters. For example:

```sh
curl -s http://localhost:8080/rpc \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","method":"inbox.getAnalyticsSummary","id":1}'
```

See [docs/architecture.md](docs/architecture.md) for the system diagram.

## Demo and agent-loop planning

- [Watch the local sample run](docs/media/triage-demo.mp4) (about 16 seconds). It shows the app processing all 24 messages and printing category, review status, and matched ticket IDs; no message bodies are shown.
- [Agent-loop readiness plan](docs/agent-loop-readiness.md) covers 1,800-email weekly capacity, approximate API costs, human review, and rollout gates.
- Run `scripts/demo.sh` to reproduce the local demonstration. It starts the sample API, prints per-message results and aggregate analytics, and lists OpenRPC methods without showing message contents.

## Development tracking

This project uses [OpenSpec](https://openspec.dev/) to track changes against the inbox-triage and inbox-api specifications. Start planned work with `npx -y @fission-ai/openspec@latest new change <name>`, check progress with `npx -y @fission-ai/openspec@latest status --all`, and validate artifacts with `npx -y @fission-ai/openspec@latest validate --all`. Archive a completed change to update the maintained specifications. The OpenSpec configuration and current capability specs are in `openspec/`.

## Verification and smoke test

Run the full test suite with `cargo test --offline`. It includes checks for exact ticket matching, escalation of safety and sensitive-data cases, and an end-to-end in-process HTTP smoke test. The HTTP smoke test loads the sample file, runs triage, then exercises `/health`, `/v1/messages`, `/v1/run`, and `/v1/analytics/summary` through the same Axum router used by the server. It verifies that all 24 messages reach the API and that analytics reports review counts and categories.

The in-process smoke test does not open a TCP port or build/run a container. Use the Docker commands above in an environment with a working Docker daemon for a container-level check.
