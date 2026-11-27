use axum::{Json, http::StatusCode};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::services;

#[derive(Debug, Deserialize)]
pub struct SearchRequest {
    pub haystack: Vec<i32>,
    pub needle: i32,
}

#[derive(Debug, Serialize)]
pub struct SearchResponse {
    pub index: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    #[serde(rename = "type")]
    pub type_uri: String,
    pub title: String,
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

const MAX_ARRAY_SIZE: usize = 10_000;

pub async fn binary_search_handler(
    axum::extract::Extension(trace_ctx): axum::extract::Extension<
        crate::trace_context::TraceContext,
    >,
    Json(payload): Json<SearchRequest>,
) -> Result<Json<SearchResponse>, (StatusCode, Json<ErrorResponse>)> {
    tracing::info!(
        trace_id = %trace_ctx.trace_id,
        "processing binary search request"
    );
    if payload.haystack.is_empty() {
        return Err(create_error_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "http://localhost:3000/errors/empty-array",
            "Empty Array",
            "The haystack array cannot be empty",
            &trace_ctx,
        ));
    }
    if payload.haystack.len() > MAX_ARRAY_SIZE {
        return Err(create_error_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            "http://localhost:3000/errors/array-too-large",
            "Array Too Large",
            &format!(
                "Array size {} exceeds maximum allowed size of {}",
                payload.haystack.len(),
                MAX_ARRAY_SIZE
            ),
            &trace_ctx,
        ));
    }
    if !is_sorted(&payload.haystack) {
        return Err(create_error_response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "http://localhost:3000/errors/unsorted-array",
            "Unsorted Array",
            "The haystack array must be sorted in ascending order",
            &trace_ctx,
        ));
    }
    let index = services::binary_search(&payload.haystack, payload.needle);
    tracing::info!(
        trace_id = %trace_ctx.trace_id,
        "binary search completed"
    );
    Ok(Json(SearchResponse {
        index,
    }))
}

fn is_sorted(haystack: &[i32]) -> bool {
    haystack.windows(2).all(|w| w[0] <= w[1])
}

fn create_error_response(
    status: StatusCode,
    type_uri: &str,
    title: &str,
    detail: &str,
    trace_ctx: &crate::trace_context::TraceContext,
) -> (StatusCode, Json<ErrorResponse>) {
    tracing::warn!(
        trace_id = %trace_ctx.trace_id,
        error_type = type_uri,
        "request validation failed"
    );
    (
        status,
        Json(ErrorResponse {
            type_uri: type_uri.to_string(),
            title: title.to_string(),
            status: status.as_u16(),
            detail: Some(detail.to_string()),
            instance: None,
            trace_id: Some(trace_ctx.trace_id.clone()),
            timestamp: Some(Utc::now().to_rfc3339()),
        }),
    )
}
