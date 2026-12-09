//! End-to-end tests of the HTTP API against a mock GitHub server.

use std::net::SocketAddr;

use axum::{
    body::Body,
    extract::Path,
    http::{Request, StatusCode},
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use base64::Engine;
use hmac::{Hmac, Mac};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sha2::Sha256;
use sumox_api::{build_state, config::Config, router};
use tower::ServiceExt;

fn gh_repo(name: &str, lang: &str, stars: u64, private: bool, fork: bool) -> Value {
    json!({
        "id": stars + 1, "name": name, "full_name": format!("Sumox-Studios/{name}"),
        "private": private,
        "owner": {"login": "Sumox-Studios", "avatar_url": "https://avatars.githubusercontent.com/u/1", "html_url": "https://github.com/Sumox-Studios"},
        "html_url": format!("https://github.com/Sumox-Studios/{name}"),
        "description": format!("{name} project"), "fork": fork, "homepage": "",
        "language": lang, "stargazers_count": stars, "watchers_count": stars, "forks_count": 1,
        "open_issues_count": 2, "size": 10, "default_branch": "main", "topics": ["rust"],
        "archived": false, "is_template": false, "license": null,
        "visibility": if private { "private" } else { "public" },
        "created_at": "2026-01-01T00:00:00Z", "updated_at": format!("2026-0{}-01T00:00:00Z", (stars % 9) + 1),
        "pushed_at": "2026-06-01T00:00:00Z"
    })
}

async fn mock_github() -> String {
    let app = Router::new()
        .route(
            "/orgs/Sumox-Studios",
            get(|| async {
                Json(json!({
                    "login": "Sumox-Studios", "id": 1, "name": "Sumox Studios", "description": "",
                    "avatar_url": "https://avatars.githubusercontent.com/u/1", "html_url": "https://github.com/Sumox-Studios",
                    "blog": "https://sumox.net", "public_repos": 3, "followers": 4,
                    "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-02-01T00:00:00Z"
                }))
            }),
        )
        .route(
            "/orgs/Sumox-Studios/repos",
            get(|| async {
                Json(json!([
                    gh_repo("website", "TypeScript", 5, false, false),
                    gh_repo("engine", "Rust", 8, false, false),
                    gh_repo("forked-lib", "Rust", 1, false, true),
                    gh_repo("secret", "Go", 100, true, false),
                ]))
            }),
        )
        .route(
            "/repos/Sumox-Studios/{name}",
            get(|Path(name): Path<String>| async move {
                match name.as_str() {
                    "website" | "engine" => Json(gh_repo(&name, "Rust", 5, false, false)).into_response(),
                    "secret" => Json(gh_repo(&name, "Go", 1, true, false)).into_response(),
                    "flaky" => StatusCode::BAD_GATEWAY.into_response(),
                    _ => (StatusCode::NOT_FOUND, Json(json!({"message": "Not Found"}))).into_response(),
                }
            }),
        )
        .route(
            "/repos/Sumox-Studios/{name}/readme",
            get(|Path(name): Path<String>| async move {
                if name != "website" {
                    return (StatusCode::NOT_FOUND, Json(json!({"message": "Not Found"}))).into_response();
                }
                let content = base64::engine::general_purpose::STANDARD.encode("# Website\n\nHello");
                Json(json!({
                    "name": "README.md", "path": "README.md", "size": 16, "encoding": "base64",
                    "content": format!("{}\n", content),
                    "html_url": "https://github.com/Sumox-Studios/website/blob/main/README.md",
                    "download_url": "https://raw.githubusercontent.com/Sumox-Studios/website/main/README.md"
                }))
                .into_response()
            }),
        )
        .route(
            "/repos/Sumox-Studios/{name}/releases",
            get(|| async {
                Json(json!([
                    {"id": 2, "tag_name": "v1.1.0-draft", "name": "", "body": "", "html_url": "https://github.com/x", "draft": true, "prerelease": false, "created_at": "2026-03-01T00:00:00Z", "published_at": null, "assets": []},
                    {"id": 1, "tag_name": "v1.0.0", "name": "First", "body": "Notes", "html_url": "https://github.com/x", "draft": false, "prerelease": false, "created_at": "2026-02-01T00:00:00Z", "published_at": "2026-02-01T00:00:00Z", "assets": []}
                ]))
            }),
        )
        .route(
            "/repos/Sumox-Studios/{name}/languages",
            get(|| async { Json(json!({"Rust": 300, "TypeScript": 700})) }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

async fn app_with(config: Config) -> Router {
    router(build_state(config, None, None).unwrap())
}

async fn app() -> Router {
    app_with(Config::for_tests(mock_github().await)).await
}

async fn call(app: &Router, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, body)
}

fn get_req(uri: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .header("x-forwarded-for", "198.51.100.1")
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn organization_and_stats() {
    let app = app().await;
    let (status, headers, body) = call(&app, get_req("/v1/org")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], true);
    assert_eq!(body["data"]["name"], "Sumox Studios");
    assert_eq!(
        body["data"]["github_url"],
        "https://github.com/Sumox-Studios"
    );
    assert_eq!(body["data"]["description"], Value::Null);
    assert_eq!(body["meta"]["api_version"], "v1");
    assert_eq!(body["meta"]["cached"], false);
    assert!(headers.contains_key("x-ratelimit-limit"));
    assert_eq!(headers["x-content-type-options"], "nosniff");

    let (_, _, body) = call(&app, get_req("/v1/org")).await;
    assert_eq!(body["meta"]["cached"], true);

    let (status, _, body) = call(&app, get_req("/v1/org/stats")).await;
    assert_eq!(status, StatusCode::OK);
    // The private repository must never be counted.
    assert_eq!(body["data"]["public_repos"], 3);
    assert_eq!(body["data"]["total_stars"], 14);
    assert_eq!(body["data"]["forked_repos"], 1);
    assert_eq!(body["data"]["languages"][0]["name"], "Rust");
    assert_eq!(body["data"]["most_starred"]["name"], "engine");
}

#[tokio::test]
async fn list_repositories_with_filters() {
    let app = app().await;
    let (status, _, body) = call(&app, get_req("/v1/repos?sort=stars&per_page=2")).await;
    assert_eq!(status, StatusCode::OK);
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 2);
    assert_eq!(data[0]["name"], "engine");
    assert_eq!(body["meta"]["pagination"]["total"], 3);
    assert_eq!(body["meta"]["pagination"]["total_pages"], 2);
    assert!(data.iter().all(|r| r["name"] != "secret"));

    let (_, _, body) = call(&app, get_req("/v1/repos?language=rust&include_forks=false")).await;
    assert_eq!(body["data"].as_array().unwrap().len(), 1);

    let (_, _, body) = call(&app, get_req("/v1/repos?search=web")).await;
    assert_eq!(body["data"][0]["name"], "website");

    let (status, _, body) = call(&app, get_req("/v1/repos?per_page=1000&sort=bogus")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["success"], false);
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    assert_eq!(body["error"]["details"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn repository_endpoints() {
    let app = app().await;
    let (status, _, body) = call(&app, get_req("/v1/repos/website")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["full_name"], "Sumox-Studios/website");

    let (status, _, body) = call(&app, get_req("/v1/repos/website/readme")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["content"], "# Website\n\nHello");
    assert_eq!(
        body["data"]["raw_base_url"],
        "https://raw.githubusercontent.com/Sumox-Studios/website/main/"
    );

    let (status, _, body) = call(&app, get_req("/v1/repos/engine/readme")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["message"], "README not found");

    let (_, _, body) = call(&app, get_req("/v1/repos/website/releases")).await;
    let releases = body["data"].as_array().unwrap();
    assert_eq!(releases.len(), 1, "drafts are excluded");
    assert_eq!(releases[0]["tag_name"], "v1.0.0");

    let (_, _, body) = call(&app, get_req("/v1/repos/website/languages")).await;
    assert_eq!(body["data"]["total_bytes"], 1000);
    assert_eq!(body["data"]["languages"][0]["name"], "TypeScript");
    assert_eq!(body["data"]["languages"][0]["percentage"], 70.0);

    let (_, _, body) = call(&app, get_req("/v1/repos/website/stats")).await;
    assert_eq!(body["data"]["release_count"], 1);
    assert_eq!(body["data"]["latest_release"], "v1.0.0");
    assert_eq!(body["data"]["language_count"], 2);
}

#[tokio::test]
async fn private_and_unknown_repositories_are_not_found() {
    let app = app().await;
    for uri in [
        "/v1/repos/secret",
        "/v1/repos/missing",
        "/v1/repos/..",
        "/v1/repos/%2e%2e%2fetc",
        "/v1/repos/secret/readme",
    ] {
        let (status, _, body) = call(&app, get_req(uri)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"]["code"], "NOT_FOUND");
    }
}

#[tokio::test]
async fn upstream_failure_maps_to_503() {
    let app = app().await;
    let (status, _, body) = call(&app, get_req("/v1/repos/flaky")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "UPSTREAM_UNAVAILABLE");
}

#[tokio::test]
async fn system_endpoints() {
    let app = app().await;
    let (status, _, body) = call(&app, get_req("/v1/version")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["api_version"], "v1");

    let (status, _, body) = call(&app, get_req("/v1/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "degraded");

    let (status, _, body) = call(&app, get_req("/v1/status")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "operational");
    assert_eq!(body["data"]["github"]["organization"], "Sumox-Studios");

    let (status, _, body) = call(&app, get_req("/v1/openapi.json")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["openapi"], "3.1.0");
    assert_eq!(body["servers"][0]["url"], "http://localhost:8080");

    let (status, _, body) = call(&app, get_req("/v1/nope")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["success"], false);

    let req = Request::builder()
        .method("DELETE")
        .uri("/v1/org")
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = call(&app, req).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"]["code"], "METHOD_NOT_ALLOWED");
}

#[tokio::test]
async fn rate_limiting() {
    let mut config = Config::for_tests(mock_github().await);
    config.rate_limit_per_minute = 2;
    let app = app_with(config).await;
    for _ in 0..2 {
        let (status, _, _) = call(&app, get_req("/v1/version")).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = call(&app, get_req("/v1/version")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "RATE_LIMITED");
    assert!(headers.contains_key("retry-after"));
    assert_eq!(headers["x-ratelimit-remaining"], "0");

    // Health checks are never rate limited.
    let (status, _, _) = call(&app, get_req("/health")).await;
    assert_eq!(status, StatusCode::OK);

    // Invalid API keys are rejected rather than silently ignored.
    let req = Request::builder()
        .uri("/v1/version")
        .header("x-api-key", "sk_sumox_invalidinvalidinvalidinvalid")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = call(&app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

fn contact_req(body: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/v1/contact")
        .header("content-type", "application/json")
        .header("x-forwarded-for", "198.51.100.9")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn contact_validation_spam_and_storage() {
    let app = app().await;

    let (status, _, body) = call(&app, contact_req(json!({"name": "", "email": "bad"}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["details"].as_array().unwrap().len(), 4);

    let req = Request::builder()
        .method("POST")
        .uri("/v1/contact")
        .header("content-type", "application/json")
        .body(Body::from("{not json"))
        .unwrap();
    let (status, _, _) = call(&app, req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let valid = json!({
        "name": "Ada", "email": "ada@example.com", "subject": "Hello there",
        "message": "I would like to discuss a project with you.", "started_at": 0
    });
    // Honeypot submissions are acknowledged but discarded.
    let mut spam = valid.clone();
    spam["website"] = json!("http://spam.example");
    let (status, _, body) = call(&app, contact_req(spam)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["success"], true);

    // Without a database the form reports that it is unavailable.
    let (status, _, body) = call(&app, contact_req(valid)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "SERVICE_UNAVAILABLE");
}

#[tokio::test]
async fn cors_policy() {
    let app = app().await;
    // Any origin may read.
    let req = Request::builder()
        .uri("/v1/version")
        .header("origin", "https://example.org")
        .body(Body::empty())
        .unwrap();
    let (_, headers, _) = call(&app, req).await;
    assert_eq!(
        headers["access-control-allow-origin"],
        "https://example.org"
    );

    // Only configured origins may POST to the contact form.
    let preflight = |origin: &str| {
        Request::builder()
            .method("OPTIONS")
            .uri("/v1/contact")
            .header("origin", origin)
            .header("access-control-request-method", "POST")
            .body(Body::empty())
            .unwrap()
    };
    let (_, headers, _) = call(&app, preflight("https://evil.example")).await;
    assert!(!headers.contains_key("access-control-allow-origin"));
    let (_, headers, _) = call(&app, preflight("http://localhost:3000")).await;
    assert_eq!(
        headers["access-control-allow-origin"],
        "http://localhost:3000"
    );
}

#[tokio::test]
async fn admin_and_webhook_cache_invalidation() {
    let app = app().await;
    let req = Request::builder()
        .method("POST")
        .uri("/v1/admin/cache/invalidate")
        .header("authorization", "Bearer wrong")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = call(&app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let req = Request::builder()
        .method("POST")
        .uri("/v1/admin/cache/invalidate")
        .header("authorization", format!("Bearer {}", "a".repeat(40)))
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = call(&app, req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["invalidated"], true);

    let payload = br#"{"zen":"hi"}"#;
    let mut mac = Hmac::<Sha256>::new_from_slice(b"test-secret").unwrap();
    mac.update(payload);
    let sig = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    let req = Request::builder()
        .method("POST")
        .uri("/v1/webhooks/github")
        .header("x-github-event", "push")
        .header("x-hub-signature-256", sig)
        .body(Body::from(&payload[..]))
        .unwrap();
    let (status, _, body) = call(&app, req).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body["data"]["cache_invalidated"], true);

    let req = Request::builder()
        .method("POST")
        .uri("/v1/webhooks/github")
        .header("x-github-event", "push")
        .header("x-hub-signature-256", "sha256=00")
        .body(Body::from(&payload[..]))
        .unwrap();
    let (status, _, _) = call(&app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
