# Design

## Context

See [proposal.md](proposal.md) for the motivation and scope. The application is a single Rust process: it loads a JSON inbox and ticket export, computes one immutable run, writes the run to disk, and optionally serves it from Axum when `SERVE=1`.

## Goals / Non-Goals

**Goals:** Keep the existing deterministic processor as the single source of triage results and expose the same run through REST and JSON-RPC.

**Non-Goals:** Add live inbox or ticketing integrations, model calls, email sending, authentication, or persistent mutable state.

## Decisions

- Keep classification and ticket matching in the library processor. This avoids different output between file generation and API responses.
- Store the completed run in shared application state and compute analytics from it. This keeps all interfaces read-only and consistent for the lifetime of the process.
- Add JSON-RPC 2.0 at `/rpc` with parameterless methods mapped to existing result data. This offers a standard RPC interface without duplicating business logic.
- Serve an OpenRPC document at `/openrpc.json` so clients can discover methods and schemas. Keep the description alongside the API implementation to make route changes reviewable together.
- Continue using in-process router tests for endpoint behavior; they verify the same Axum router without requiring a listening TCP port.

## Risks / Trade-offs

- Deterministic keyword rules can miss nuances in customer messages → flag low-confidence and policy-sensitive cases for a human.
- The API has no authentication or tenant isolation → keep the prototype local or behind a trusted network boundary until deployment controls are designed.
- The OpenRPC result schemas can drift from serialized Rust types → cover the published document and representative RPC responses in the endpoint smoke test.

## Migration Plan

No data migration is required. Build and run the container as before; clients can continue using REST or adopt `/rpc` and `/openrpc.json`. Rollback by deploying the previous image, which removes the new routes without changing stored data.
