use axum::{
    extract::{rejection::JsonRejection, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Extension, Json,
};

use crate::{
    errors::{AppError, AppResult},
    middleware::{rate_limit::apply_headers, security::ClientContext},
    models::{
        api_response::ApiResponse,
        contact::{ContactAccepted, ContactRequest, SpamVerdict},
    },
    services::contact::store_submission,
    state::AppState,
};

/// `POST /v1/contact` – accepts a contact form submission.
pub async fn submit(
    State(state): State<AppState>,
    Extension(client): Extension<ClientContext>,
    headers: HeaderMap,
    body: Result<Json<ContactRequest>, JsonRejection>,
) -> AppResult<impl IntoResponse> {
    let Json(req) = body.map_err(|rej| match rej {
        JsonRejection::MissingJsonContentType(_) => {
            AppError::BadRequest("Content-Type must be application/json".into())
        }
        _ => AppError::BadRequest("Request body must be valid JSON".into()),
    })?;

    let valid = req.validate().map_err(AppError::Validation)?;

    let decision = state
        .limiter
        .check(
            &format!("contact:{}", client.ip_hash),
            state.config.contact_rate_limit_per_hour,
            3_600,
        )
        .await;
    if !decision.allowed {
        return Err(AppError::RateLimited {
            retry_after_secs: decision.reset_secs.max(1),
        });
    }

    let now_ms = chrono::Utc::now().timestamp_millis();
    if let SpamVerdict::Spam(reason) = req.spam_verdict(now_ms) {
        tracing::info!(reason, "discarded contact submission flagged as spam");
        // Respond as if accepted so automated senders learn nothing.
        let fake = ContactAccepted {
            id: uuid::Uuid::new_v4(),
            received_at: chrono::Utc::now().to_rfc3339(),
        };
        return Ok((StatusCode::CREATED, Json(ApiResponse::ok(fake))).into_response());
    }

    let db = state.db.as_ref().ok_or_else(|| {
        AppError::ServiceUnavailable("The contact form is temporarily unavailable".into())
    })?;
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    let accepted = store_submission(db, &valid, &client.ip_hash, user_agent).await?;
    tracing::info!(id = %accepted.id, "contact submission stored");

    let mut res = (StatusCode::CREATED, Json(ApiResponse::ok(accepted))).into_response();
    let mut hourly = decision;
    hourly.limit = state.config.contact_rate_limit_per_hour;
    // Expose the contact quota under dedicated headers so it does not clash with the
    // per-minute API limit headers.
    apply_headers(&mut res, &hourly);
    let h = res.headers_mut();
    for (from, to) in [
        ("x-ratelimit-limit", "x-contact-limit"),
        ("x-ratelimit-remaining", "x-contact-remaining"),
        ("x-ratelimit-reset", "x-contact-reset"),
    ] {
        if let Some(v) = h.remove(from) {
            h.insert(to, v);
        }
    }
    Ok(res)
}
