//! Application error type. Every error is rendered with the public error envelope and
//! never leaks internal details (those are logged instead).

use axum::{
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

use crate::models::api_response::{ApiError, ErrorBody, Meta};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    BadRequest(String),
    #[error("validation failed")]
    Validation(Vec<FieldError>),
    #[error("unauthorized")]
    Unauthorized,
    #[error("method not allowed")]
    MethodNotAllowed,
    #[error("rate limited")]
    RateLimited { retry_after_secs: u64 },
    #[error("upstream rate limited")]
    UpstreamRateLimited,
    #[error("upstream unavailable")]
    UpstreamUnavailable,
    #[error("service unavailable: {0}")]
    ServiceUnavailable(String),
    #[error("internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

impl FieldError {
    pub fn new(field: &str, message: &str) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

impl AppError {
    pub fn internal<E: std::fmt::Display>(err: E) -> Self {
        AppError::Internal(err.to_string())
    }

    pub fn status(&self) -> StatusCode {
        match self {
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::Unauthorized => StatusCode::UNAUTHORIZED,
            AppError::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            AppError::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
            AppError::UpstreamRateLimited | AppError::UpstreamUnavailable => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            AppError::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::BadRequest(_) => "BAD_REQUEST",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::Unauthorized => "UNAUTHORIZED",
            AppError::MethodNotAllowed => "METHOD_NOT_ALLOWED",
            AppError::RateLimited { .. } => "RATE_LIMITED",
            AppError::UpstreamRateLimited => "UPSTREAM_RATE_LIMITED",
            AppError::UpstreamUnavailable => "UPSTREAM_UNAVAILABLE",
            AppError::ServiceUnavailable(_) => "SERVICE_UNAVAILABLE",
            AppError::Internal(_) => "INTERNAL_ERROR",
        }
    }

    /// Message that is safe to show to API consumers.
    pub fn public_message(&self) -> String {
        match self {
            AppError::NotFound(msg) | AppError::BadRequest(msg) => msg.clone(),
            AppError::Validation(_) => "One or more fields are invalid".into(),
            AppError::Unauthorized => "Missing or invalid credentials".into(),
            AppError::MethodNotAllowed => "Method not allowed for this endpoint".into(),
            AppError::RateLimited { retry_after_secs } => {
                format!("Rate limit exceeded. Try again in {retry_after_secs} seconds")
            }
            AppError::UpstreamRateLimited => {
                "GitHub API rate limit reached. Please try again later".into()
            }
            AppError::UpstreamUnavailable => "GitHub is temporarily unavailable".into(),
            AppError::ServiceUnavailable(msg) => msg.clone(),
            AppError::Internal(_) => "An unexpected error occurred".into(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        match &self {
            AppError::Internal(detail) => tracing::error!(error = %detail, "internal error"),
            AppError::UpstreamUnavailable | AppError::UpstreamRateLimited => {
                tracing::warn!(code = self.code(), "upstream error")
            }
            _ => tracing::debug!(code = self.code(), "request error"),
        }

        let details = match &self {
            AppError::Validation(fields) => Some(fields.clone()),
            _ => None,
        };

        let body = ErrorBody {
            success: false,
            error: ApiError {
                code: self.code().to_string(),
                message: self.public_message(),
                details,
            },
            meta: Meta::new(),
        };

        let mut response = (status, Json(body)).into_response();
        if let AppError::RateLimited { retry_after_secs } = self {
            if let Ok(v) = HeaderValue::from_str(&retry_after_secs.to_string()) {
                response.headers_mut().insert("retry-after", v);
            }
        }
        response
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Internal(format!("database: {err}"))
    }
}

pub type AppResult<T> = Result<T, AppError>;
