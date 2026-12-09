use std::sync::OnceLock;

use axum::{
    extract::State,
    http::{header, HeaderValue},
    response::{IntoResponse, Response},
};

use crate::state::AppState;

const SPEC: &str = include_str!("../../openapi/openapi.json");

static RENDERED: OnceLock<String> = OnceLock::new();

/// Returns the OpenAPI document with the server URL set to `API_BASE_URL`.
pub fn render(base_url: &str) -> String {
    let mut spec: serde_json::Value =
        serde_json::from_str(SPEC).expect("embedded OpenAPI document is valid JSON");
    spec["servers"] = serde_json::json!([{ "url": base_url, "description": "Sumox Studios API" }]);
    serde_json::to_string(&spec).expect("serializable")
}

/// `GET /v1/openapi.json`
pub async fn openapi(State(state): State<AppState>) -> Response {
    let body = RENDERED
        .get_or_init(|| render(&state.config.base_url))
        .clone();
    let mut res = body.into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600"),
    );
    res
}

#[cfg(test)]
mod tests {
    #[test]
    fn spec_is_openapi_31_with_server() {
        let v: serde_json::Value =
            serde_json::from_str(&super::render("https://example.test")).unwrap();
        assert_eq!(v["openapi"], "3.1.0");
        assert_eq!(v["servers"][0]["url"], "https://example.test");
        assert!(v["paths"]["/v1/repos/{name}/readme"].is_object());
    }
}
