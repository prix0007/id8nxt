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

The analytics endpoints are read-only JSON interfaces intended for later ingestion by a dashboard or analytics pipeline.

JSON-RPC calls use the standard JSON-RPC 2.0 request and response envelope. All methods take no parameters. For example:

```sh
curl -s http://localhost:8080/rpc \
  -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","method":"inbox.getAnalyticsSummary","id":1}'
```

See [docs/architecture.md](docs/architecture.md) for the system diagram.

## Demo and agent-loop planning

- [Watch the local sample run](docs/media/triage-demo.mp4) (8 seconds). This records the current deterministic prototype; it does not show the planned AI agent loop.
- [Agent-loop readiness plan](docs/agent-loop-readiness.md) covers 1,800-email weekly capacity, approximate API costs, human review, and rollout gates.
- Run `scripts/demo.sh` to reproduce the local demonstration. It starts the sample API and prints aggregate results and OpenRPC methods without showing message contents.

## Development tracking

This project uses [OpenSpec](https://openspec.dev/) to track changes against the inbox-triage and inbox-api specifications. Start planned work with `npx -y @fission-ai/openspec@latest new change <name>`, check progress with `npx -y @fission-ai/openspec@latest status --all`, and validate artifacts with `npx -y @fission-ai/openspec@latest validate --all`. Archive a completed change to update the maintained specifications. The OpenSpec configuration and current capability specs are in `openspec/`.

## Verification and smoke test

Run the full test suite with `cargo test --offline`. It includes checks for exact ticket matching, escalation of safety and sensitive-data cases, and an end-to-end in-process HTTP smoke test. The HTTP smoke test loads the sample file, runs triage, then exercises `/health`, `/v1/messages`, `/v1/run`, and `/v1/analytics/summary` through the same Axum router used by the server. It verifies that all 24 messages reach the API and that analytics reports review counts and categories.

The in-process smoke test does not open a TCP port or build/run a container. Use the Docker commands above in an environment with a working Docker daemon for a container-level check.
