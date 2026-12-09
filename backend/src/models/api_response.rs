//! The response envelope shared by every endpoint.

use axum::{
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

use crate::errors::FieldError;

pub const API_VERSION: &str = "v1";

#[derive(Debug, Clone, Serialize, Default)]
pub struct Meta {
    pub api_version: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<Pagination>,
}

impl Meta {
    pub fn new() -> Self {
        Self {
            api_version: API_VERSION,
            cached: None,
            pagination: None,
        }
    }

    pub fn cached(cached: bool) -> Self {
        Self {
            cached: Some(cached),
            ..Self::new()
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Pagination {
    pub page: u32,
    pub per_page: u32,
    pub total: u32,
    pub total_pages: u32,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: T,
    pub meta: Meta,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn new(data: T, meta: Meta) -> Self {
        Self {
            success: true,
            data,
            meta,
        }
    }

    pub fn ok(data: T) -> Self {
        Self::new(data, Meta::new())
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<FieldError>>,
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub success: bool,
    pub error: ApiError,
    pub meta: Meta,
}
