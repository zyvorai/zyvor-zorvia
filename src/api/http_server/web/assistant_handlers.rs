// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! In-console assistant endpoints (`/api/v1/assistant/*`), off unless `ZORVIA_ASSISTANT_ENABLED=1`
//! and a model provider is configured. The tool loop lives in `crate::mcp::assistant`; this file is the HTTP
//! edge: auth identity, replay router, the upstream model client, limits and error sanitising.
//! Tools run through the same in-process replay as MCP, with the caller's own credential.

use super::mcp_handlers::{caller_id, RouterDispatcher};
use super::*;
use crate::api::auth::AuthIdentity;
use crate::mcp::approval::{self, ReplayStore};
use crate::mcp::assistant::{self, AssistantConfig, ChatMessage, Upstream, UpstreamError};
use crate::mcp::{BoxFuture, McpConfig, McpContext};
use axum::body::Bytes;
use axum::extract::Json as AxumJson;
use axum::response::Response;
use axum::{Extension, Router};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::mcp_handlers::McpInner;

/// Largest request body for chat and approve.
const MAX_BODY_BYTES: usize = 256 * 1024;
/// Whole-request budget for one chat (several model round trips plus tool calls).
const CHAT_TIMEOUT: Duration = Duration::from_secs(110);
/// One model round trip.
const UPSTREAM_TIMEOUT: Duration = Duration::from_secs(60);
/// Chats per caller per window, on top of the API-wide rate limiter (each chat can cost several
/// model calls).
const CHATS_PER_WINDOW: usize = 12;
const CHAT_WINDOW: Duration = Duration::from_secs(60);

/// Sliding-window limiter keyed by caller.
#[derive(Default)]
struct ChatLimiter {
    hits: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl ChatLimiter {
    fn global() -> &'static ChatLimiter {
        static L: std::sync::OnceLock<ChatLimiter> = std::sync::OnceLock::new();
        L.get_or_init(ChatLimiter::default)
    }

    /// `None`: allowed. `Some(secs)`: retry after.
    fn check(&self, caller: &str, now: Instant) -> Option<u64> {
        let mut map = self.hits.lock().unwrap_or_else(|e| e.into_inner());
        if map.len() > 5_000 {
            map.retain(|_, q| {
                q.back()
                    .is_some_and(|t| now.duration_since(*t) < CHAT_WINDOW)
            });
        }
        let q = map.entry(caller.to_string()).or_default();
        while q
            .front()
            .is_some_and(|t| now.duration_since(*t) >= CHAT_WINDOW)
        {
            q.pop_front();
        }
        if q.len() >= CHATS_PER_WINDOW {
            let wait = CHAT_WINDOW.saturating_sub(now.duration_since(q[0]));
            return Some(wait.as_secs().max(1));
        }
        q.push_back(now);
        None
    }
}

/// The configured model provider. Failures are reduced to a status code, never the upstream body.
struct HttpUpstream(crate::ai::AiConfig);

impl HttpUpstream {
    fn new(cfg: &AssistantConfig) -> Option<Self> {
        cfg.provider().cloned().map(Self)
    }
}

impl Upstream for HttpUpstream {
    fn complete<'a>(&'a self, body: Value) -> BoxFuture<'a, Result<Value, UpstreamError>> {
        Box::pin(async move {
            crate::ai::chat(&self.0, body, UPSTREAM_TIMEOUT)
                .await
                .map_err(|e| UpstreamError(e.to_string()))
        })
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn not_enabled() -> Response {
    // Off by default: indistinguishable from a route that does not exist.
    err_json(
        404,
        "NOT_FOUND",
        "The assistant is not enabled on this server",
    )
    .into_response()
}

fn context<'a>(
    identity: Option<&AuthIdentity>,
    key: [u8; 32],
    replay: &'a ReplayStore,
) -> McpContext<'a> {
    McpContext {
        caller: identity.map(caller_id).unwrap_or_else(|| "unknown".into()),
        // No identity should be impossible behind the auth middleware; if it happens, offer nothing
        // that needs a permission.
        permissions: Some(identity.map(|i| i.permissions.clone()).unwrap_or_default()),
        client: "zorvia-assistant".into(),
        approval_key: key,
        replay,
        now: now_secs(),
    }
}

async fn approval_key(state: &SharedState) -> [u8; 32] {
    let secret = state.read().await.auth.jwt.secret().to_string();
    approval::derive_key(&secret)
}

pub async fn assistant_status() -> Response {
    handle_status(&AssistantConfig::from_env())
}

fn handle_status(cfg: &AssistantConfig) -> Response {
    if !cfg.is_active() {
        return not_enabled();
    }
    AxumJson(json!({ "enabled": true, "model": cfg.model })).into_response()
}

pub async fn assistant_chat(
    State(state): State<SharedState>,
    Extension(inner): Extension<McpInner>,
    identity: Option<Extension<AuthIdentity>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cfg = AssistantConfig::from_env();
    if !cfg.is_active() {
        return not_enabled();
    }
    let Some(upstream) = HttpUpstream::new(&cfg) else {
        return err_json(500, "ASSISTANT_ERROR", "The assistant could not start.").into_response();
    };
    let key = approval_key(&state).await;
    handle_chat(
        &cfg,
        &upstream,
        &McpConfig::from_env(),
        inner.0,
        &headers,
        &body,
        identity.as_ref().map(|e| &e.0),
        key,
        ReplayStore::global(),
        ChatLimiter::global(),
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn handle_chat(
    cfg: &AssistantConfig,
    upstream: &dyn Upstream,
    mcfg: &McpConfig,
    router: Router,
    headers: &HeaderMap,
    body: &[u8],
    identity: Option<&AuthIdentity>,
    key: [u8; 32],
    replay: &ReplayStore,
    limiter: &ChatLimiter,
) -> Response {
    if !cfg.is_active() {
        return not_enabled();
    }
    if body.len() > MAX_BODY_BYTES {
        return err_json(413, "PAYLOAD_TOO_LARGE", "The request is too large.").into_response();
    }
    #[derive(serde::Deserialize)]
    struct Req {
        messages: Vec<ChatMessage>,
    }
    let Ok(req) = serde_json::from_slice::<Req>(body) else {
        return err_json(
            400,
            "BAD_REQUEST",
            "Expected {\"messages\":[{\"role\",\"content\"}]}.",
        )
        .into_response();
    };
    if let Err(m) = assistant::validate_messages(&req.messages) {
        return err_json(400, "BAD_REQUEST", &m).into_response();
    }
    let ctx = context(identity, key, replay);
    if let Some(wait) = limiter.check(&ctx.caller, Instant::now()) {
        let mut resp = err_json(
            429,
            "RATE_LIMITED",
            "Too many assistant requests. Please wait a moment.",
        )
        .into_response();
        if let Ok(v) = wait.to_string().parse() {
            resp.headers_mut().insert(header::RETRY_AFTER, v);
        }
        return resp;
    }
    let dispatcher = RouterDispatcher::new(router, headers);
    let run = assistant::run_chat(&req.messages, cfg, upstream, mcfg, &dispatcher, &ctx);
    match tokio::time::timeout(CHAT_TIMEOUT, run).await {
        Ok(Ok(v)) => AxumJson(v).into_response(),
        Ok(Err(msg)) => err_json(502, "ASSISTANT_UPSTREAM", &msg).into_response(),
        Err(_) => err_json(
            504,
            "ASSISTANT_TIMEOUT",
            "The assistant took too long to answer.",
        )
        .into_response(),
    }
}

pub async fn assistant_approve(
    State(state): State<SharedState>,
    Extension(inner): Extension<McpInner>,
    identity: Option<Extension<AuthIdentity>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cfg = AssistantConfig::from_env();
    if !cfg.is_active() {
        return not_enabled();
    }
    let key = approval_key(&state).await;
    handle_approve(
        &cfg,
        &McpConfig::from_env(),
        inner.0,
        &headers,
        &body,
        identity.as_ref().map(|e| &e.0),
        key,
        ReplayStore::global(),
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn handle_approve(
    cfg: &AssistantConfig,
    mcfg: &McpConfig,
    router: Router,
    headers: &HeaderMap,
    body: &[u8],
    identity: Option<&AuthIdentity>,
    key: [u8; 32],
    replay: &ReplayStore,
) -> Response {
    if !cfg.is_active() {
        return not_enabled();
    }
    if body.len() > MAX_BODY_BYTES {
        return err_json(413, "PAYLOAD_TOO_LARGE", "The request is too large.").into_response();
    }
    #[derive(serde::Deserialize)]
    struct Req {
        tool: String,
        arguments: Value,
        approval_token: String,
    }
    let Ok(req) = serde_json::from_slice::<Req>(body) else {
        return err_json(
            400,
            "BAD_REQUEST",
            "Expected {\"tool\",\"arguments\",\"approval_token\"}.",
        )
        .into_response();
    };
    let ctx = context(identity, key, replay);
    let dispatcher = RouterDispatcher::new(router, headers);
    match assistant::approve(
        &req.tool,
        &req.arguments,
        &req.approval_token,
        mcfg,
        &dispatcher,
        &ctx,
    )
    .await
    {
        Ok(v) => AxumJson(v).into_response(),
        Err(e) => {
            let code = if e.status == 403 {
                "APPROVAL_REFUSED"
            } else {
                "BAD_REQUEST"
            };
            err_json(e.status, code, &e.message).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::{delete, get};
    use std::sync::{Arc, Mutex as StdMutex};

    const KEY: &str = "sk-ant-test-SECRET-0123456789";

    fn active() -> AssistantConfig {
        AssistantConfig::from_lookup(|k| match k {
            "ZORVIA_ASSISTANT_ENABLED" => Some("1".into()),
            "ZORVIA_ASSISTANT_API_KEY" => Some(KEY.into()),
            _ => None,
        })
    }

    /// Stands in for `/api/*`; records mutations.
    fn stub(log: Arc<StdMutex<Vec<String>>>) -> Router {
        let l1 = log.clone();
        Router::new()
            .route(
                "/api/vms/{name}",
                get(|| async { AxumJson(json!({ "name": "web-1", "state": "running" })) }).merge(
                    delete(move |axum::extract::Path(n): axum::extract::Path<String>| {
                        let l = l1.clone();
                        async move {
                            l.lock().unwrap().push(format!("DELETE {n}"));
                            StatusCode::NO_CONTENT
                        }
                    }),
                ),
            )
            .route(
                "/api/vms",
                get(|| async { AxumJson(json!([{ "name": "web-1" }])) }),
            )
    }

    struct Scripted(StdMutex<VecDeque<Value>>);
    impl Upstream for Scripted {
        fn complete<'a>(&'a self, _b: Value) -> BoxFuture<'a, Result<Value, UpstreamError>> {
            let r = self.0.lock().unwrap().pop_front();
            Box::pin(async move { r.ok_or(UpstreamError("exhausted".into())) })
        }
    }

    fn identity() -> AuthIdentity {
        let mut id = AuthIdentity::from_api_token(
            "t1".into(),
            "tester".into(),
            crate::api::auth::Role::Admin,
            &[],
        );
        id.permissions = vec![
            crate::api::auth::ApiPermission::VmRead,
            crate::api::auth::ApiPermission::VmDelete,
        ];
        id
    }

    async fn body_json(resp: Response) -> (StatusCode, Value) {
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    fn k() -> [u8; 32] {
        approval::derive_key("assistant-handler-test-secret-0123456789")
    }

    #[tokio::test]
    async fn everything_is_404_when_disabled_or_keyless() {
        let off = AssistantConfig::from_lookup(|_| None);
        let keyless =
            AssistantConfig::from_lookup(|k| (k == "ZORVIA_ASSISTANT_ENABLED").then(|| "1".into()));
        for cfg in [&off, &keyless] {
            let (s, v) = body_json(handle_status(cfg)).await;
            assert_eq!(s, StatusCode::NOT_FOUND);
            assert!(v.to_string().contains("NOT_FOUND"));
            let up = Scripted(StdMutex::new(VecDeque::new()));
            let log = Arc::new(StdMutex::new(vec![]));
            let r = handle_chat(
                cfg,
                &up,
                &McpConfig::default(),
                stub(log.clone()),
                &HeaderMap::new(),
                br#"{"messages":[{"role":"user","content":"hi"}]}"#,
                None,
                k(),
                &ReplayStore::new(),
                &ChatLimiter::default(),
            )
            .await;
            assert_eq!(r.status(), StatusCode::NOT_FOUND);
            let r = handle_approve(
                cfg,
                &McpConfig::default(),
                stub(log),
                &HeaderMap::new(),
                br#"{"tool":"delete_vm","arguments":{"name":"a"},"approval_token":"x"}"#,
                None,
                k(),
                &ReplayStore::new(),
            )
            .await;
            assert_eq!(r.status(), StatusCode::NOT_FOUND);
        }
    }

    #[tokio::test]
    async fn status_reports_model_and_never_the_key() {
        let (s, v) = body_json(handle_status(&active())).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v, json!({ "enabled": true, "model": "claude-sonnet-5-5" }));
        assert!(!v.to_string().contains(KEY));
    }

    #[tokio::test]
    async fn chat_to_approve_end_to_end_with_stubbed_model() {
        let log = Arc::new(StdMutex::new(vec![]));
        let up = Scripted(StdMutex::new(
            vec![json!({ "content": [{ "type": "tool_use", "id": "t1", "name": "delete_vm", "input": { "name": "web-1" } }] })].into(),
        ));
        let replay = ReplayStore::new();
        let id = identity();
        let resp = handle_chat(
            &active(),
            &up,
            &McpConfig::default(),
            stub(log.clone()),
            &HeaderMap::new(),
            br#"{"messages":[{"role":"user","content":"delete web-1"}]}"#,
            Some(&id),
            k(),
            &replay,
            &ChatLimiter::default(),
        )
        .await;
        let (s, v) = body_json(resp).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(v["status"], "needs_approval");
        assert!(
            log.lock().unwrap().is_empty(),
            "nothing was deleted by the loop"
        );
        assert!(!v.to_string().contains(KEY));

        let p = &v["pending"];
        // a different caller cannot use the token
        let mut other = identity();
        other.token_id = Some("t2".into());
        let req = json!({ "tool": p["tool"], "arguments": p["arguments"], "approval_token": p["approval_token"] }).to_string();
        let r = handle_approve(
            &active(),
            &McpConfig::default(),
            stub(log.clone()),
            &HeaderMap::new(),
            req.as_bytes(),
            Some(&other),
            k(),
            &replay,
        )
        .await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
        // a missing token is a bad request, a wrong one is refused
        let r = handle_approve(
            &active(),
            &McpConfig::default(),
            stub(log.clone()),
            &HeaderMap::new(),
            br#"{"tool":"delete_vm","arguments":{"name":"web-1"}}"#,
            Some(&id),
            k(),
            &replay,
        )
        .await;
        assert_eq!(r.status(), StatusCode::BAD_REQUEST);
        let r = handle_approve(
            &active(),
            &McpConfig::default(),
            stub(log.clone()),
            &HeaderMap::new(),
            br#"{"tool":"delete_vm","arguments":{"name":"web-1"},"approval_token":"x"}"#,
            Some(&id),
            k(),
            &replay,
        )
        .await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
        assert!(log.lock().unwrap().is_empty());
        // the real caller confirms
        let r = handle_approve(
            &active(),
            &McpConfig::default(),
            stub(log.clone()),
            &HeaderMap::new(),
            req.as_bytes(),
            Some(&id),
            k(),
            &replay,
        )
        .await;
        let (s, v) = body_json(r).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(v["ok"], true);
        assert_eq!(
            log.lock().unwrap().clone(),
            vec!["DELETE web-1".to_string()]
        );
        // and it cannot be replayed
        let r = handle_approve(
            &active(),
            &McpConfig::default(),
            stub(log.clone()),
            &HeaderMap::new(),
            req.as_bytes(),
            Some(&id),
            k(),
            &replay,
        )
        .await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN);
        assert_eq!(log.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn bad_requests_and_limits() {
        let log = Arc::new(StdMutex::new(vec![]));
        let up = Scripted(StdMutex::new(VecDeque::new()));
        async fn go(
            up: &Scripted,
            log: &Arc<StdMutex<Vec<String>>>,
            body: &[u8],
            lim: &ChatLimiter,
        ) -> Response {
            handle_chat(
                &active(),
                up,
                &McpConfig::default(),
                stub(log.clone()),
                &HeaderMap::new(),
                body,
                None,
                k(),
                &ReplayStore::new(),
                lim,
            )
            .await
        }
        let lim = ChatLimiter::default();
        assert_eq!(
            go(&up, &log, b"nope", &lim).await.status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            go(&up, &log, br#"{"messages":[]}"#, &lim).await.status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            go(
                &up,
                &log,
                br#"{"messages":[{"role":"system","content":"x"}]}"#,
                &lim
            )
            .await
            .status(),
            StatusCode::BAD_REQUEST
        );
        let big = vec![b' '; MAX_BODY_BYTES + 1];
        let r = handle_chat(
            &active(),
            &up,
            &McpConfig::default(),
            stub(log.clone()),
            &HeaderMap::new(),
            &big,
            None,
            k(),
            &ReplayStore::new(),
            &lim,
        )
        .await;
        assert_eq!(r.status(), StatusCode::PAYLOAD_TOO_LARGE);
        // upstream failure surfaces as 502 with a sanitised message
        let r = go(
            &up,
            &log,
            br#"{"messages":[{"role":"user","content":"hi"}]}"#,
            &lim,
        )
        .await;
        let (s, v) = body_json(r).await;
        assert_eq!(s, StatusCode::BAD_GATEWAY);
        assert!(!v.to_string().contains(KEY));
    }

    #[test]
    fn per_caller_limiter() {
        let l = ChatLimiter::default();
        let t0 = Instant::now();
        for _ in 0..CHATS_PER_WINDOW {
            assert!(l.check("a", t0).is_none());
        }
        assert!(l.check("a", t0).is_some());
        assert!(l.check("b", t0).is_none(), "other callers are unaffected");
        assert!(l.check("a", t0 + CHAT_WINDOW).is_none(), "window slides");
    }

    /// A real HTTP round trip against a local gateway: the key goes out as a header, and an
    /// upstream error body that echoes it never reaches the caller.
    #[tokio::test]
    async fn http_upstream_sends_key_in_header_and_hides_error_bodies() {
        use axum::http::HeaderMap as H;
        type Seen = Vec<(Option<String>, Option<String>, String)>;
        let seen: Arc<StdMutex<Seen>> = Arc::default();
        let s2 = seen.clone();
        let app = Router::new().route(
            "/v1/messages",
            axum::routing::post(move |h: H, body: Bytes| {
                let s = s2.clone();
                async move {
                    let g = |n: &str| h.get(n).and_then(|v| v.to_str().ok()).map(str::to_string);
                    let body = String::from_utf8_lossy(&body).to_string();
                    let fail = body.contains("FAIL");
                    s.lock()
                        .unwrap()
                        .push((g("x-api-key"), g("anthropic-version"), body));
                    if fail {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            format!("boom, your key {KEY} is bad"),
                        )
                            .into_response()
                    } else {
                        AxumJson(json!({ "content": [{ "type": "text", "text": "hello" }] }))
                            .into_response()
                    }
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.ok() });

        let url = format!("http://{addr}/");
        let cfg = AssistantConfig::from_lookup(move |k| match k {
            "ZORVIA_ASSISTANT_ENABLED" => Some("1".into()),
            "ZORVIA_ASSISTANT_API_KEY" => Some(KEY.into()),
            "ZORVIA_ASSISTANT_BASE_URL" => Some(url.clone()),
            _ => None,
        });
        let up = HttpUpstream::new(&cfg).unwrap();
        let log = Arc::new(StdMutex::new(vec![]));
        let go = |text: &str| {
            let body = json!({ "messages": [{ "role": "user", "content": text }] }).to_string();
            let (cfg, up, log) = (cfg.clone(), &up, log.clone());
            async move {
                handle_chat(
                    &cfg,
                    up,
                    &McpConfig::default(),
                    stub(log),
                    &HeaderMap::new(),
                    body.as_bytes(),
                    None,
                    k(),
                    &ReplayStore::new(),
                    &ChatLimiter::default(),
                )
                .await
            }
        };
        let (s, v) = body_json(go("hi").await).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(v["reply"], "hello");
        {
            let seen = seen.lock().unwrap();
            assert_eq!(seen[0].0.as_deref(), Some(KEY));
            assert_eq!(seen[0].1.as_deref(), Some("2023-06-01"));
            assert!(!seen[0].2.contains(KEY));
        }
        let (s, v) = body_json(go("FAIL").await).await;
        assert_eq!(s, StatusCode::BAD_GATEWAY);
        let text = v.to_string();
        assert!(!text.contains(KEY) && !text.contains("boom"), "{text}");
        assert!(text.contains("HTTP 500"));
        // nothing reachable at all
        let dead = AssistantConfig::from_lookup(|k| match k {
            "ZORVIA_ASSISTANT_ENABLED" => Some("1".into()),
            "ZORVIA_ASSISTANT_API_KEY" => Some(KEY.into()),
            "ZORVIA_ASSISTANT_BASE_URL" => Some("http://127.0.0.1:1".into()),
            _ => None,
        });
        let e = HttpUpstream::new(&dead)
            .unwrap()
            .complete(json!({}))
            .await
            .unwrap_err();
        assert!(!e.0.contains(KEY) && !e.0.contains("127.0.0.1"));
    }

    /// An OpenAI-compatible model server (Ollama's shape): it reads, then asks for a change.
    /// Nothing runs without approval, and no secret from a tool result or the chat reaches it.
    #[tokio::test]
    async fn openai_compatible_model_reads_then_proposes_and_sees_no_secrets() {
        let seen: Arc<StdMutex<Vec<String>>> = Arc::default();
        let s2 = seen.clone();
        let model = Router::new().route(
            "/v1/chat/completions",
            axum::routing::post(move |body: Bytes| {
                let s = s2.clone();
                async move {
                    let mut s = s.lock().unwrap();
                    s.push(String::from_utf8_lossy(&body).to_string());
                    let (name, args) = match s.len() {
                        1 => ("get_vm", r#"{"name":"web-1"}"#),
                        _ => ("delete_vm", r#"{"name":"web-1"}"#),
                    };
                    AxumJson(json!({ "choices": [{ "message": { "tool_calls": [
                        { "id": "c", "function": { "name": name, "arguments": args } }
                    ] } }] }))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, model).await.ok() });
        let url = format!("http://{addr}/v1");
        let cfg = AssistantConfig::from_lookup(move |k| match k {
            "ZORVIA_ASSISTANT_ENABLED" | "ZORVIA_AI_ENABLED" => Some("1".into()),
            "ZORVIA_AI_PROVIDER" => Some("openai".into()),
            "ZORVIA_AI_BASE_URL" => Some(url.clone()),
            "ZORVIA_AI_MODEL" => Some("llama".into()),
            _ => None,
        });
        assert!(cfg.is_active());
        let log = Arc::new(StdMutex::new(vec![]));
        let router = stub(log.clone()).route("/api/vms/{name}/x", get(|| async { StatusCode::OK }));
        let router = Router::new()
            .route(
                "/api/vms/web-1",
                get(|| async {
                    AxumJson(json!({
                        "name": "web-1",
                        "cloudInitUserData": "#cloud-config\npassword: s3cretpw",
                        "note": "token=abc123secret",
                    }))
                }),
            )
            .fallback_service(router);
        let resp = handle_chat(
            &cfg,
            &HttpUpstream::new(&cfg).unwrap(),
            &McpConfig::default(),
            router,
            &HeaderMap::new(),
            br#"{"messages":[{"role":"user","content":"password=typedpw then delete web-1"}]}"#,
            Some(&identity()),
            k(),
            &ReplayStore::new(),
            &ChatLimiter::default(),
        )
        .await;
        let (s, v) = body_json(resp).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert_eq!(v["status"], "needs_approval");
        assert_eq!(v["pending"]["tool"], "delete_vm");
        assert!(log.lock().unwrap().is_empty(), "nothing ran");
        let sent = seen.lock().unwrap().join("\n");
        assert!(sent.contains("web-1"));
        for secret in ["s3cretpw", "abc123secret", "typedpw"] {
            assert!(!sent.contains(secret), "{secret} reached the model");
        }
    }
}
