use axum::{
    extract::{rejection::QueryRejection, Path, Query, State},
    http::{header, HeaderValue},
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

use crate::{
    errors::{AppError, AppResult},
    models::{
        api_response::{ApiResponse, Meta, Pagination},
        repository::{apply_query, RepoListQueryRaw},
    },
    state::AppState,
};

/// Public, cacheable JSON response for GitHub-derived data.
fn public_json<T: Serialize>(data: T, meta: Meta) -> Response {
    let mut res = Json(ApiResponse::new(data, meta)).into_response();
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=60, stale-while-revalidate=300"),
    );
    res
}

/// `GET /v1/org`
pub async fn organization(State(state): State<AppState>) -> AppResult<Response> {
    let f = state.github.organization().await?;
    Ok(public_json(f.value, Meta::cached(f.cached)))
}

/// `GET /v1/org/stats`
pub async fn organization_stats(State(state): State<AppState>) -> AppResult<Response> {
    let f = state.github.organization_stats().await?;
    Ok(public_json(f.value, Meta::cached(f.cached)))
}

/// `GET /v1/repos`
pub async fn list_repositories(
    State(state): State<AppState>,
    query: Result<Query<RepoListQueryRaw>, QueryRejection>,
) -> AppResult<Response> {
    let Query(raw) = query.map_err(|_| AppError::BadRequest("Invalid query string".into()))?;
    let q = raw.validate()?;
    let f = state.github.repositories().await?;
    let (page, total) = apply_query(&f.value, &q);
    let total_pages = total.div_ceil(q.per_page).max(1);
    let meta = Meta {
        pagination: Some(Pagination {
            page: q.page,
            per_page: q.per_page,
            total,
            total_pages,
        }),
        ..Meta::cached(f.cached)
    };
    Ok(public_json(page, meta))
}

/// `GET /v1/repos/{name}`
pub async fn repository(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> AppResult<Response> {
    let f = state.github.repository(&name).await?;
    Ok(public_json(f.value, Meta::cached(f.cached)))
}

/// `GET /v1/repos/{name}/stats`
pub async fn repository_stats(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> AppResult<Response> {
    let f = state.github.repository_stats(&name).await?;
    Ok(public_json(f.value, Meta::cached(f.cached)))
}

/// `GET /v1/repos/{name}/readme`
pub async fn readme(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> AppResult<Response> {
    let f = state.github.readme(&name).await?;
    Ok(public_json(f.value, Meta::cached(f.cached)))
}

/// `GET /v1/repos/{name}/releases`
pub async fn releases(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> AppResult<Response> {
    let f = state.github.releases(&name).await?;
    Ok(public_json(f.value, Meta::cached(f.cached)))
}

/// `GET /v1/repos/{name}/languages`
pub async fn languages(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> AppResult<Response> {
    let f = state.github.languages(&name).await?;
    Ok(public_json(f.value, Meta::cached(f.cached)))
}
