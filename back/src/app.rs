use crate::handlers;
use crate::middlewares;
use axum::{middleware, routing::post, Router};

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
    use proptest::prelude::*;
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

    mod property_tests {
        use super::*;

        async fn search_request(haystack: Vec<i32>, needle: i32) -> http::Response<Body> {
            create_app()
                .oneshot(
                    http::Request::builder()
                        .method(http::Method::POST)
                        .uri("/search")
                        .header(http::header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref())
                        .body(Body::from(
                            serde_json::to_string(&serde_json::json!({
                                "haystack": haystack,
                                "needle": needle
                            }))
                            .unwrap(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap()
        }

        proptest! {
            #[test]
            fn needle_is_at_the_right_index(
                mut haystack in prop::collection::vec(any::<i32>(), 1..=crate::services::MAX_HAYSTACK_SIZE),
                random_needle: i32,
                pick: prop::sample::Index,
                use_present_needle: bool,
            ) {
                haystack.sort();
                // Half the cases search for a value that IS present; a random
                // i32 alone would almost never hit the "found" path.
                let needle = if use_present_needle { haystack[pick.index(haystack.len())] } else { random_needle };
                let runtime = tokio::runtime::Runtime::new().unwrap();

                let response = runtime.block_on(search_request(haystack.clone(), needle));

                prop_assert_eq!(response.status(), StatusCode::OK);
                let body = runtime.block_on(response.into_body().collect()).unwrap().to_bytes();
                let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
                let index = body["index"].as_u64();
                if let Some(i) = index {
                    prop_assert_eq!(haystack[i as usize], needle);
                } else {
                    prop_assert!(!haystack.contains(&needle));
                }
            }
        }
    }
}
