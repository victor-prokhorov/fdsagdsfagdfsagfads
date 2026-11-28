use crate::handlers;
use crate::middlewares;
use axum::{Router, middleware, routing::post};

pub fn create_app() -> Router {
    Router::new()
        .route("/search", post(handlers::binary_search_handler))
        .layer(middleware::from_fn(middlewares::trace_context_middleware))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{self, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn find_needle_in_haystack() {
        let app = create_app();

        let response = app
            .oneshot(
                http::Request::builder()
                    .method(http::Method::POST)
                    .uri("/search")
                    .header(http::header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref())
                    .body(Body::from(
                        serde_json::to_string(
                            &serde_json::json!({"haystack":[0, 10, 15], "needle": 10}),
                        )
                        .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body, serde_json::json!({"index": 1}));
    }
}
