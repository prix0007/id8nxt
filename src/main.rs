use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use kelvin_inbox::{ResultRow, RunOutput, load_dataset, process, process_with_progress};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{env, sync::Arc};
mod agent;

#[derive(Clone)]
struct AppState {
    output: Arc<RunOutput>,
}
#[derive(Serialize)]
struct CategoryCount {
    category: String,
    count: usize,
}
#[derive(Serialize)]
struct Analytics {
    message_count: usize,
    review_count: usize,
    review_rate: f64,
    estimated_cost_usd: Option<f64>,
    categories: Vec<CategoryCount>,
}
#[derive(Deserialize)]
struct RpcRequest {
    jsonrpc: String,
    method: String,
    #[serde(default)]
    params: Option<Value>,
    #[serde(default)]
    id: Option<Value>,
}
#[derive(Serialize)]
struct RpcError {
    code: i32,
    message: &'static str,
}
#[derive(Serialize)]
struct RpcResponse {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RpcError>,
    id: Value,
}

fn openrpc_document() -> Value {
    json!({
        "openrpc": "1.2.6",
        "info": {
            "title": "Kelvin Inbox API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Read-only JSON-RPC API for reviewed inbox triage drafts."
        },
        "servers": [{ "name": "local", "url": "/rpc" }],
        "methods": [
            {
                "name": "health",
                "summary": "Check whether the service is healthy.",
                "params": [],
                "result": { "name": "status", "schema": { "type": "string", "enum": ["ok"] } }
            },
            {
                "name": "inbox.getRun",
                "summary": "Get the complete triage run.",
                "params": [],
                "result": { "name": "run", "schema": { "$ref": "#/components/schemas/RunOutput" } }
            },
            {
                "name": "inbox.listMessages",
                "summary": "List triage results for all inbox messages.",
                "params": [],
                "result": { "name": "messages", "schema": { "type": "array", "items": { "$ref": "#/components/schemas/ResultRow" } } }
            },
            {
                "name": "inbox.getAnalyticsSummary",
                "summary": "Get aggregate counts and estimated API cost.",
                "params": [],
                "result": { "name": "summary", "schema": { "$ref": "#/components/schemas/Analytics" } }
            }
        ],
        "components": { "schemas": {
            "RunOutput": {
                "type": "object",
                "properties": {
                    "generated_at": { "type": "string", "format": "date-time" },
                    "mode": { "type": "string" },
                    "message_count": { "type": "integer" },
                    "review_count": { "type": "integer" },
                    "total_estimated_cost_usd": { "type": ["number", "null"] },
                    "results": { "type": "array", "items": { "$ref": "#/components/schemas/ResultRow" } }
                },
                "required": ["generated_at", "mode", "message_count", "review_count", "total_estimated_cost_usd", "results"]
            },
            "ResultRow": {
                "type": "object",
                "properties": {
                    "message_id": { "type": "string" }, "received": { "type": "string" },
                    "subject": { "type": "string" }, "category": { "type": "string" },
                    "confidence": { "type": "number" }, "human_review": { "type": "boolean" },
                    "review_reasons": { "type": "array", "items": { "type": "string" } },
                    "ticket_id": { "type": ["string", "null"] }, "ticket_status": { "type": ["string", "null"] },
                    "reply_draft": { "type": ["string", "null"] }, "duplicate_group": { "type": ["string", "null"] },
                    "evidence": { "type": "array", "items": { "type": "string" } },
                    "usage": { "type": "object", "additionalProperties": true }
                },
                "required": ["message_id", "received", "subject", "category", "confidence", "human_review", "review_reasons", "ticket_id", "ticket_status", "reply_draft", "duplicate_group", "evidence", "usage"]
            },
            "Analytics": {
                "type": "object",
                "properties": {
                    "message_count": { "type": "integer" }, "review_count": { "type": "integer" },
                    "review_rate": { "type": "number" }, "estimated_cost_usd": { "type": ["number", "null"] },
                    "categories": { "type": "array", "items": { "type": "object", "properties": {
                        "category": { "type": "string" }, "count": { "type": "integer" }
                    }, "required": ["category", "count"] } }
                },
                "required": ["message_count", "review_count", "review_rate", "estimated_cost_usd", "categories"]
            }
        } }
    })
}

fn rpc_error(id: Value, code: i32, message: &'static str) -> RpcResponse {
    RpcResponse {
        jsonrpc: "2.0",
        result: None,
        error: Some(RpcError { code, message }),
        id,
    }
}

async fn rpc(
    State(s): State<AppState>,
    payload: Result<Json<Value>, JsonRejection>,
) -> impl IntoResponse {
    let Json(value) = match payload {
        Ok(value) => value,
        Err(_) => {
            return (
                StatusCode::OK,
                Json(rpc_error(Value::Null, -32700, "Parse error")),
            )
                .into_response();
        }
    };
    let request: RpcRequest = match serde_json::from_value(value) {
        Ok(request) => request,
        Err(_) => {
            return (
                StatusCode::OK,
                Json(rpc_error(Value::Null, -32600, "Invalid Request")),
            )
                .into_response();
        }
    };
    let id = request.id.clone();
    let valid_id = id
        .as_ref()
        .is_none_or(|v| v.is_null() || v.is_string() || v.is_number());
    if request.jsonrpc != "2.0"
        || !valid_id
        || request.params.as_ref().is_some_and(|p| {
            !p.is_null()
                && !(p.as_array().is_some_and(Vec::is_empty)
                    || p.as_object().is_some_and(|o| o.is_empty()))
        })
    {
        let response = rpc_error(id.unwrap_or(Value::Null), -32600, "Invalid Request");
        return (StatusCode::OK, Json(response)).into_response();
    }
    let result = match request.method.as_str() {
        "health" => Some(json!("ok")),
        "inbox.getRun" => Some(json!(*s.output)),
        "inbox.listMessages" => Some(json!(s.output.results)),
        "inbox.getAnalyticsSummary" => {
            let mut counts = std::collections::BTreeMap::<String, usize>::new();
            for row in &s.output.results {
                *counts.entry(row.category.clone()).or_default() += 1;
            }
            let categories: Vec<CategoryCount> = counts
                .into_iter()
                .map(|(category, count)| CategoryCount { category, count })
                .collect();
            Some(json!(Analytics {
                message_count: s.output.message_count,
                review_count: s.output.review_count,
                review_rate: if s.output.message_count == 0 {
                    0.0
                } else {
                    s.output.review_count as f64 / s.output.message_count as f64
                },
                estimated_cost_usd: s.output.total_estimated_cost_usd,
                categories,
            }))
        }
        _ => None,
    };
    // Notifications execute without a response, as required by JSON-RPC 2.0.
    if id.is_none() {
        return StatusCode::NO_CONTENT.into_response();
    }
    let response = match result {
        Some(result) => RpcResponse {
            jsonrpc: "2.0",
            result: Some(result),
            error: None,
            id: id.unwrap(),
        },
        None => rpc_error(id.unwrap(), -32601, "Method not found"),
    };
    (StatusCode::OK, Json(response)).into_response()
}
async fn health() -> &'static str {
    "ok"
}
async fn run(State(s): State<AppState>) -> Json<RunOutput> {
    Json((*s.output).clone())
}
async fn message_list(State(s): State<AppState>) -> Json<Vec<ResultRow>> {
    Json(s.output.results.clone())
}
async fn analytics(State(s): State<AppState>) -> Json<Analytics> {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for row in &s.output.results {
        *counts.entry(row.category.clone()).or_default() += 1;
    }
    let categories = counts
        .into_iter()
        .map(|(category, count)| CategoryCount { category, count })
        .collect();
    Json(Analytics {
        message_count: s.output.message_count,
        review_count: s.output.review_count,
        review_rate: if s.output.message_count == 0 {
            0.0
        } else {
            s.output.review_count as f64 / s.output.message_count as f64
        },
        estimated_cost_usd: s.output.total_estimated_cost_usd,
        categories,
    })
}
fn app(output: RunOutput) -> Router {
    let state = AppState {
        output: Arc::new(output),
    };
    Router::new()
        .route("/health", get(health))
        .route("/v1/run", get(run))
        .route("/v1/messages", get(message_list))
        .route("/v1/analytics/summary", get(analytics))
        .route("/openrpc.json", get(|| async { Json(openrpc_document()) }))
        .route("/rpc", post(rpc))
        .with_state(state)
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let input = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("data/client-inbox.json");
    let output_path = args.get(2).map(String::as_str).unwrap_or("output.json");
    let dataset = load_dataset(input)?;
    let output = if env::var("AGENT_MODE").as_deref() == Ok("1") {
        agent::process_with_agent(&dataset).await?
    } else if env::var("SHOW_PROGRESS").as_deref() == Ok("1") {
        println!("PROCESSING MESSAGE RESULTS");
        let delay_ms = env::var("DEMO_STEP_DELAY_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0);
        process_with_progress(&dataset, |row| {
            println!(
                "{} | {:<22} | {}{}",
                row.message_id,
                row.category,
                if row.human_review { "REVIEW" } else { "CLEAR" },
                row.ticket_id
                    .as_deref()
                    .map(|id| format!(" | {id}"))
                    .unwrap_or_default()
            );
            if delay_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
        })
    } else {
        process(&dataset)
    };
    std::fs::write(output_path, serde_json::to_vec_pretty(&output)?)?;
    if env::var("SHOW_PROGRESS").as_deref() == Ok("1") {
        println!(
            "Processed {} messages ({} flagged for human review) -> temporary demo output",
            output.message_count, output.review_count
        );
    } else {
        println!(
            "Processed {} messages ({} flagged for human review) -> {}",
            output.message_count, output.review_count, output_path
        );
    }
    let fallback_count = output
        .results
        .iter()
        .filter(|row| row.usage.source == "deterministic_fallback")
        .count();
    if fallback_count > 0 {
        println!(
            "Agent fallback used for {fallback_count} messages; all fallback results require human review."
        );
    }
    if env::var("SERVE").unwrap_or_default() == "1" {
        let app = app(output);
        let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
        println!("Analytics API listening on http://0.0.0.0:8080");
        axum::serve(listener, app).await?;
    }
    Ok(())
}

#[cfg(test)]
mod e2e_tests {
    use super::*;
    use axum::{body::to_bytes, http::Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn sample_inbox_flows_through_all_http_endpoints() {
        let dataset = load_dataset("data/client-inbox.json").unwrap();
        let router = app(process(&dataset));

        let health_response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health_response.status(), 200);
        assert_eq!(
            to_bytes(health_response.into_body(), usize::MAX)
                .await
                .unwrap(),
            "ok"
        );

        let messages_response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/messages")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(messages_response.status(), 200);
        let messages: Vec<serde_json::Value> = serde_json::from_slice(
            &to_bytes(messages_response.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(messages.len(), 24);
        assert!(
            messages
                .iter()
                .any(|m| m["message_id"] == "m11" && m["human_review"] == true)
        );

        let run_response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/run")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(run_response.status(), 200);
        let run: serde_json::Value = serde_json::from_slice(
            &to_bytes(run_response.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(run["message_count"], 24);
        assert_eq!(run["results"].as_array().unwrap().len(), 24);

        let analytics_response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/analytics/summary")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(analytics_response.status(), 200);
        let summary: serde_json::Value = serde_json::from_slice(
            &to_bytes(analytics_response.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(summary["message_count"], 24);
        assert_eq!(summary["review_count"], 18);
        assert!(
            summary["categories"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["category"] == "service_status")
        );
        assert!(summary["estimated_cost_usd"].is_null());

        let openrpc_response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/openrpc.json")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(openrpc_response.status(), 200);
        let openrpc: serde_json::Value = serde_json::from_slice(
            &to_bytes(openrpc_response.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(openrpc["openrpc"], "1.2.6");
        assert!(
            openrpc["methods"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["name"] == "inbox.getAnalyticsSummary")
        );

        let rpc_response = router
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/rpc")
                    .header("content-type", "application/json")
                    .body(axum::body::Body::from(
                        r#"{"jsonrpc":"2.0","method":"inbox.listMessages","id":1}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(rpc_response.status(), 200);
        let rpc: serde_json::Value = serde_json::from_slice(
            &to_bytes(rpc_response.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(rpc["jsonrpc"], "2.0");
        assert_eq!(rpc["id"], 1);
        assert_eq!(rpc["result"].as_array().unwrap().len(), 24);
    }
}
