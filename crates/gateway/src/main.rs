use axum::{
    extract::State,
    http::{HeaderMap, Method, Request, StatusCode},
    middleware::{from_fn_with_state, Next},
    routing::{get, post},
    Json, Router,
};
use omnitoken_core::{
    optimize_text, optimize_text_or_fallback, reproducible_benchmark, Policy,
};
use reqwest::Client;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::sync::Mutex;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    services::ServeDir,
};

#[derive(Clone)]
struct AppState {
    db: Arc<Mutex<Connection>>,
    http: Client,
    api_key: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OptimizeRequest {
    text: String,
    #[serde(default)]
    policy: Policy,
}

#[derive(Debug, Deserialize)]
struct BenchmarkRequest {
    name: String,
    original: String,
    optimized: String,
}

#[derive(Debug, Serialize)]
struct Health {
    status: &'static str,
    version: &'static str,
}

#[derive(Debug, Deserialize, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(default)]
    stream: bool,
    #[serde(flatten)]
    extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct ChatMessage {
    role: String,
    content: serde_json::Value,
}

fn build_http_client() -> Client {
    let timeout_secs = std::env::var("OMNITOKEN_REQUEST_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|&secs| secs > 0)
        .unwrap_or(60);
    Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .expect("build HTTP client")
}

fn open_db(path: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA busy_timeout = 5000;
         CREATE TABLE IF NOT EXISTS usage (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            provider TEXT NOT NULL,
            model TEXT NOT NULL,
            estimated_input_tokens INTEGER NOT NULL,
            estimated_output_tokens INTEGER NOT NULL,
            actual_input_tokens INTEGER,
            actual_output_tokens INTEGER,
            actual_reasoning_tokens INTEGER,
            actual_cached_tokens INTEGER,
            cost_usd REAL,
            created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
        );
        CREATE INDEX IF NOT EXISTS idx_usage_provider ON usage(provider);
        CREATE INDEX IF NOT EXISTS idx_usage_created_at ON usage(created_at);",
    )?;
    Ok(conn)
}

type ApiError = (StatusCode, Json<serde_json::Value>);

fn api_error(status: StatusCode, message: impl Into<String>) -> ApiError {
    (status, Json(serde_json::json!({ "error": message.into() })))
}

fn require_non_empty_env(name: &str) -> Result<String, ApiError> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| api_error(StatusCode::SERVICE_UNAVAILABLE, format!("{name} is not configured")))
}

fn upstream_base_url(env_var: &str, default: &str) -> String {
    std::env::var(env_var)
        .ok()
        .map(|value| value.trim().trim_end_matches('/').to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn build_response(
    status: StatusCode,
    content_type: &str,
    body: axum::body::Body,
    no_cache: bool,
) -> Result<axum::response::Response, ApiError> {
    let mut builder = axum::response::Response::builder().status(status);
    if let Ok(value) = axum::http::HeaderValue::from_str(content_type) {
        builder = builder.header("content-type", value);
    } else {
        builder = builder.header("content-type", "application/json");
    }
    if no_cache {
        builder = builder.header("cache-control", "no-cache");
    }
    builder
        .body(body)
        .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn require_api_key(
    State(state): State<AppState>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Result<axum::response::Response, ApiError> {
    let Some(expected) = state
        .api_key
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    else {
        return Err(api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "OMNITOKEN_API_KEY is not configured",
        ));
    };
    let presented = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    match presented {
        Some(token) if constant_time_eq(token.as_bytes(), expected.as_bytes()) => {
            Ok(next.run(request).await)
        }
        _ => Err(api_error(StatusCode::UNAUTHORIZED, "invalid API key")),
    }
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn optimize(
    State(state): State<AppState>,
    Json(req): Json<OptimizeRequest>,
) -> Result<Json<omnitoken_core::OptimizeResult>, ApiError> {
    let result =
        optimize_text(&req.text, &req.policy).map_err(|error| api_error(StatusCode::BAD_REQUEST, error.to_string()))?;
    state
        .db
        .lock()
        .await
        .execute(
            "INSERT INTO usage(provider, model, estimated_input_tokens, estimated_output_tokens)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                "core",
                "none",
                result.estimated_original_tokens,
                result.estimated_optimized_tokens
            ],
        )
        .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    Ok(Json(result))
}

async fn chat_completions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut req): Json<ChatRequest>,
) -> Result<axum::response::Response, ApiError> {
    if req.messages.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "messages must not be empty",
        ));
    }
    let policy = Policy::default();
    let mut estimated_input_tokens: u64 = 0;
    for message in &mut req.messages {
        if let Some(text) = message.content.as_str() {
            let result = optimize_text_or_fallback(text, &policy);
            estimated_input_tokens =
                estimated_input_tokens.saturating_add(result.estimated_optimized_tokens);
            message.content = serde_json::Value::String(result.optimized);
        } else if let Some(parts) = message.content.as_array_mut() {
            for part in parts {
                if part.get("type").and_then(|v| v.as_str()) == Some("text") {
                    if let Some(text) = part.get("text").and_then(|v| v.as_str()) {
                        let result = optimize_text_or_fallback(text, &policy);
                        estimated_input_tokens = estimated_input_tokens
                            .saturating_add(result.estimated_optimized_tokens);
                        if let Some(obj) = part.as_object_mut() {
                            obj.insert(
                                "text".to_string(),
                                serde_json::Value::String(result.optimized),
                            );
                        }
                    }
                }
            }
        }
    }

    let key = require_non_empty_env("OPENAI_API_KEY")?;
    let base = upstream_base_url("OMNITOKEN_OPENAI_BASE_URL", "https://api.openai.com");
    let mut upstream = state
        .http
        .post(format!("{base}/v1/chat/completions"))
        .json(&req)
        .bearer_auth(key);
    if let Some(org) = headers
        .get("openai-organization")
        .and_then(|value| value.to_str().ok())
    {
        upstream = upstream.header("OpenAI-Organization", org);
    }
    let response = upstream
        .send()
        .await
        .map_err(|error| api_error(StatusCode::BAD_GATEWAY, error.to_string()))?;
    let status =
        StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/json")
        .to_string();

    if req.stream {
        return build_response(
            status,
            &content_type,
            axum::body::Body::from_stream(response.bytes_stream()),
            true,
        );
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| api_error(StatusCode::BAD_GATEWAY, error.to_string()))?;
    if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) {
        if let Some(usage) = json.get("usage") {
            let cached_tokens = usage
                .get("prompt_tokens_details")
                .and_then(|d| d.get("cached_tokens"))
                .and_then(|v| v.as_u64());
            let reasoning_tokens = usage
                .get("completion_tokens_details")
                .and_then(|d| d.get("reasoning_tokens"))
                .and_then(|v| v.as_u64());
            state
                .db
                .lock()
                .await
                .execute(
                    "INSERT INTO usage(provider, model, estimated_input_tokens, estimated_output_tokens, actual_input_tokens, actual_output_tokens, actual_reasoning_tokens, actual_cached_tokens)
                     VALUES (?1, ?2, ?3, 0, ?4, ?5, ?6, ?7)",
                    params![
                        "openai",
                        req.model,
                        estimated_input_tokens,
                        usage.get("prompt_tokens").and_then(|value| value.as_u64()).unwrap_or(0),
                        usage.get("completion_tokens").and_then(|value| value.as_u64()).unwrap_or(0),
                        reasoning_tokens,
                        cached_tokens
                    ],
                )
                .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
        }
    }
    build_response(status, &content_type, bytes.into(), false)
}

async fn anthropic_messages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut req): Json<serde_json::Value>,
) -> Result<axum::response::Response, ApiError> {
    let key = require_non_empty_env("ANTHROPIC_API_KEY")?;
    let base = upstream_base_url("OMNITOKEN_ANTHROPIC_BASE_URL", "https://api.anthropic.com");
    let policy = Policy::default();
    let mut estimated_input_tokens: u64 = 0;
    if let Some(messages) = req
        .get_mut("messages")
        .and_then(|value| value.as_array_mut())
    {
        for message in messages {
            if let Some(content) = message.get_mut("content") {
                if let Some(text) = content.as_str() {
                    let result = optimize_text_or_fallback(text, &policy);
                    estimated_input_tokens =
                        estimated_input_tokens.saturating_add(result.estimated_optimized_tokens);
                    *content = serde_json::Value::String(result.optimized);
                } else if let Some(blocks) = content.as_array_mut() {
                    for block in blocks {
                        if block.get("type").and_then(|v| v.as_str()) == Some("text") {
                            if let Some(text) = block.get("text").and_then(|v| v.as_str()) {
                                let result = optimize_text_or_fallback(text, &policy);
                                estimated_input_tokens = estimated_input_tokens
                                    .saturating_add(result.estimated_optimized_tokens);
                                if let Some(obj) = block.as_object_mut() {
                                    obj.insert(
                                        "text".to_string(),
                                        serde_json::Value::String(result.optimized),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let version = headers
        .get("anthropic-version")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("2023-06-01");
    let stream = req
        .get("stream")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let response = state
        .http
        .post(format!("{base}/v1/messages"))
        .header("x-api-key", key)
        .header("anthropic-version", version)
        .json(&req)
        .send()
        .await
        .map_err(|error| api_error(StatusCode::BAD_GATEWAY, error.to_string()))?;
    let status =
        StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/json")
        .to_string();
    if stream {
        return build_response(
            status,
            &content_type,
            axum::body::Body::from_stream(response.bytes_stream()),
            true,
        );
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| api_error(StatusCode::BAD_GATEWAY, error.to_string()))?;
    if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) {
        if let Some(usage) = json.get("usage") {
            let model = req
                .get("model")
                .and_then(|value| value.as_str())
                .unwrap_or("unknown")
                .to_string();
            let cached_tokens = usage
                .get("cache_read_input_tokens")
                .and_then(|value| value.as_u64());
            state
                .db
                .lock()
                .await
                .execute(
                    "INSERT INTO usage(provider, model, estimated_input_tokens, estimated_output_tokens, actual_input_tokens, actual_output_tokens, actual_cached_tokens)
                     VALUES (?1, ?2, ?3, 0, ?4, ?5, ?6)",
                    params![
                        "anthropic",
                        model,
                        estimated_input_tokens,
                        usage.get("input_tokens").and_then(|value| value.as_u64()).unwrap_or(0),
                        usage.get("output_tokens").and_then(|value| value.as_u64()).unwrap_or(0),
                        cached_tokens
                    ],
                )
                .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
        }
    }
    build_response(status, &content_type, bytes.into(), false)
}

fn is_valid_model_id(model: &str) -> bool {
    !model.is_empty()
        && model.len() <= 128
        && !model.contains("..")
        && model
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

async fn gemini_generate(
    State(state): State<AppState>,
    Json(mut req): Json<serde_json::Value>,
) -> Result<axum::response::Response, ApiError> {
    let model = req
        .get("model")
        .and_then(|value| value.as_str())
        .unwrap_or("gemini-2.0-flash")
        .to_string();
    if !is_valid_model_id(&model) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid Gemini model identifier",
        ));
    }
    let key = require_non_empty_env("GOOGLE_API_KEY")?;
    let base = upstream_base_url(
        "OMNITOKEN_GOOGLE_BASE_URL",
        "https://generativelanguage.googleapis.com",
    );
    let policy = Policy::default();
    let mut estimated_input_tokens: u64 = 0;
    if let Some(contents) = req
        .get_mut("contents")
        .and_then(|value| value.as_array_mut())
    {
        for content in contents {
            if let Some(parts) = content
                .get_mut("parts")
                .and_then(|value| value.as_array_mut())
            {
                for part in parts {
                    if let Some(text) = part.get("text").and_then(|value| value.as_str()) {
                        let result = optimize_text_or_fallback(text, &policy);
                        estimated_input_tokens =
                            estimated_input_tokens.saturating_add(result.estimated_optimized_tokens);
                        if let Some(obj) = part.as_object_mut() {
                            obj.insert(
                                "text".to_string(),
                                serde_json::Value::String(result.optimized),
                            );
                        }
                    }
                }
            }
        }
    }
    if let Some(object) = req.as_object_mut() {
        object.remove("model");
    }
    let response = state
        .http
        .post(format!("{base}/v1beta/models/{model}:generateContent"))
        .header("x-goog-api-key", key)
        .json(&req)
        .send()
        .await
        .map_err(|error| api_error(StatusCode::BAD_GATEWAY, error.to_string()))?;
    let status =
        StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/json")
        .to_string();
    let bytes = response
        .bytes()
        .await
        .map_err(|error| api_error(StatusCode::BAD_GATEWAY, error.to_string()))?;
    if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) {
        if let Some(usage) = json.get("usageMetadata") {
            state
                .db
                .lock()
                .await
                .execute(
                    "INSERT INTO usage(provider, model, estimated_input_tokens, estimated_output_tokens, actual_input_tokens, actual_output_tokens, actual_reasoning_tokens, actual_cached_tokens)
                     VALUES (?1, ?2, ?3, 0, ?4, ?5, ?6, ?7)",
                    params![
                        "google",
                        model,
                        estimated_input_tokens,
                        usage.get("promptTokenCount").and_then(|value| value.as_u64()).unwrap_or(0),
                        usage.get("candidatesTokenCount").and_then(|value| value.as_u64()).unwrap_or(0),
                        usage.get("thoughtsTokenCount").and_then(|value| value.as_u64()).unwrap_or(0),
                        usage.get("cachedContentTokenCount").and_then(|value| value.as_u64()).unwrap_or(0)
                    ],
                )
                .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
        }
    }
    build_response(status, &content_type, bytes.into(), false)
}

async fn stats(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let db = state.db.lock().await;
    let mut statement = db
        .prepare(
            "SELECT provider, COUNT(*),
             COALESCE(SUM(actual_input_tokens),0),
             COALESCE(SUM(actual_output_tokens),0),
             COALESCE(SUM(estimated_input_tokens),0),
             COALESCE(SUM(estimated_output_tokens),0)
             FROM usage GROUP BY provider",
        )
        .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    let rows = statement
        .query_map([], |row| {
            Ok(serde_json::json!({
                "provider": row.get::<_, String>(0)?,
                "requests": row.get::<_, i64>(1)?,
                "actual_input_tokens": row.get::<_, i64>(2)?,
                "actual_output_tokens": row.get::<_, i64>(3)?,
                "estimated_input_tokens": row.get::<_, i64>(4)?,
                "estimated_output_tokens": row.get::<_, i64>(5)?
            }))
        })
        .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    let mut providers = Vec::new();
    for row in rows {
        providers.push(row.map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?);
    }
    Ok(Json(serde_json::json!({"providers": providers})))
}

async fn pricing() -> Json<serde_json::Value> {
    if let Ok(raw) = std::env::var("OMNITOKEN_PRICING_JSON") {
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw) {
            return Json(serde_json::json!({"status": "configured", "pricing": parsed}));
        }
    }
    Json(serde_json::json!({
        "status": "not_configured",
        "message": "No provider pricing is hardcoded.",
        "pricing": []
    }))
}

async fn benchmark(Json(req): Json<BenchmarkRequest>) -> Json<omnitoken_core::BenchmarkResult> {
    Json(reproducible_benchmark(
        &req.name,
        &req.original,
        &req.optimized,
    ))
}

async fn purge_usage(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let deleted = state
        .db
        .lock()
        .await
        .execute(
            "DELETE FROM usage WHERE created_at < strftime('%Y-%m-%dT%H:%M:%fZ','now','-30 days')",
            [],
        )
        .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    Ok(Json(serde_json::json!({
        "deleted_rows": deleted,
        "retention_days": 30
    })))
}

fn build_cors_layer() -> CorsLayer {
    let dashboard_port = std::env::var("OMNITOKEN_DASHBOARD_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);
    let mut origins: Vec<axum::http::HeaderValue> = vec![
        format!("http://127.0.0.1:{dashboard_port}")
            .parse()
            .expect("valid loopback origin"),
        format!("http://localhost:{dashboard_port}")
            .parse()
            .expect("valid localhost origin"),
    ];
    if let Ok(extra) = std::env::var("OMNITOKEN_CORS_ORIGINS") {
        for raw in extra.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if let Ok(header) = raw.parse::<axum::http::HeaderValue>() {
                if !origins.contains(&header) {
                    origins.push(header);
                }
            }
        }
    }
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
        ])
        .allow_methods([Method::GET, Method::POST])
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = tokio::signal::ctrl_c().await {
            tracing::warn!("failed to install Ctrl+C handler: {err}");
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(err) => {
                tracing::warn!("failed to install SIGTERM handler: {err}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Shutdown signal received, draining connections");
}

fn build_router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/v1/optimize", post(optimize))
        .route("/v1/chat/completions", post(chat_completions))
        .route("/v1/messages", post(anthropic_messages))
        .route("/v1beta/generate", post(gemini_generate))
        .route("/api/stats", get(stats))
        .route("/api/pricing", get(pricing))
        .route("/api/benchmark", post(benchmark))
        .route("/api/usage/purge", post(purge_usage))
        .layer(from_fn_with_state(state.clone(), require_api_key));
    Router::new()
        .route("/health", get(health))
        .merge(protected)
        .fallback_service(ServeDir::new("dashboard"))
        .with_state(state)
        .layer(build_cors_layer())
}

#[tokio::main]
async fn main() {
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("omnitoken_gateway=info"));
    tracing_subscriber::fmt().with_env_filter(env_filter).init();
    let db_path = std::env::var("OMNITOKEN_DB_PATH")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "omnitoken.db".to_string());
    let state = AppState {
        db: Arc::new(Mutex::new(open_db(&db_path).expect("open SQLite database"))),
        http: build_http_client(),
        api_key: std::env::var("OMNITOKEN_API_KEY")
            .ok()
            .filter(|value| !value.trim().is_empty()),
    };
    let app = build_router(state);
    let port = std::env::var("OMNITOKEN_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    tracing::info!("OmniToken listening on http://{}", address);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind port");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("serve");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn test_app(api_key: Option<&str>) -> Router {
        let state = AppState {
            db: Arc::new(Mutex::new(open_db(":memory:").expect("open in-memory db"))),
            http: build_http_client(),
            api_key: api_key.map(str::to_string),
        };
        build_router(state)
    }

    async fn response_json(response: axum::response::Response) -> serde_json::Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn health_is_public_and_returns_ok() {
        let app = test_app(None);
        let response = app
            .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn protected_route_rejects_missing_empty_and_wrong_api_keys() {
        let unconfigured = test_app(Some("   "));
        let res = unconfigured
            .oneshot(
                Request::builder()
                    .uri("/api/stats")
                    .header("authorization", "Bearer    ")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = response_json(res).await;
        assert!(body["error"].as_str().unwrap().contains("not configured"));

        let app = test_app(Some("super-secret-key"));
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/stats")
                    .header("authorization", "Bearer wrong-key")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        let body = response_json(res).await;
        assert_eq!(body["error"], "invalid API key");
    }

    #[tokio::test]
    async fn optimize_records_usage_and_exposes_stats_benchmark_pricing_purge() {
        let app = test_app(Some("test-key"));
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1/optimize")
                    .header("authorization", "Bearer test-key")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"text":"Hello world. Hello world.","policy":{"max_reduction_percent":60}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = response_json(res).await;
        assert_eq!(body["optimized"], "Hello world.");

        let stats_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/stats")
                    .header("authorization", "Bearer test-key")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(stats_res.status(), StatusCode::OK);
        let stats_body = response_json(stats_res).await;
        assert_eq!(stats_body["providers"][0]["provider"], "core");
        assert_eq!(stats_body["providers"][0]["requests"], 1);

        let bench_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/benchmark")
                    .header("authorization", "Bearer test-key")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"name":"sample","original":"Hello. Hello.","optimized":"Hello."}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bench_res.status(), StatusCode::OK);
        let bench_body = response_json(bench_res).await;
        assert_eq!(bench_body["quality_status"], "NOT JUDGED");

        let pricing_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/pricing")
                    .header("authorization", "Bearer test-key")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(pricing_res.status(), StatusCode::OK);

        let purge_res = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/usage/purge")
                    .header("authorization", "Bearer test-key")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(purge_res.status(), StatusCode::OK);
        let purge_body = response_json(purge_res).await;
        assert_eq!(purge_body["retention_days"], 30);
    }

    #[tokio::test]
    async fn validates_openai_empty_messages_and_gemini_model_id() {
        let app = test_app(Some("test-key"));
        let empty_chat = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1/chat/completions")
                    .header("authorization", "Bearer test-key")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"model":"gpt-4o-mini","messages":[]}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(empty_chat.status(), StatusCode::BAD_REQUEST);

        let bad_gemini = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1beta/generate")
                    .header("authorization", "Bearer test-key")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"model":"../../evil?key=x","contents":[]}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_gemini.status(), StatusCode::BAD_REQUEST);
        let body = response_json(bad_gemini).await;
        assert!(body["error"].as_str().unwrap().contains("invalid Gemini model"));
    }

    #[test]
    fn constant_time_eq_and_model_validator_work_correctly() {
        assert!(constant_time_eq(b"secret", b"secret"));
        assert!(!constant_time_eq(b"secret", b"secreT"));
        assert!(!constant_time_eq(b"secret", b"short"));

        assert!(is_valid_model_id("gemini-2.0-flash"));
        assert!(is_valid_model_id("gemini-2.5-pro_exp.1"));
        assert!(!is_valid_model_id(""));
        assert!(!is_valid_model_id("../etc/passwd"));
        assert!(!is_valid_model_id("gemini/evil"));
    }
}
