mod handlers;
mod middleware;
mod services;
mod trace_context;

use axum::{Router, middleware as axum_middleware, routing::post};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let app = Router::new()
        .route("/search", post(handlers::binary_search_handler))
        .layer(axum_middleware::from_fn(middleware::trace_context_middleware));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
