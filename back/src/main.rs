mod app;
mod handlers;
mod middlewares;
mod services;
mod trace_context;

use app::create_app;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    let app = create_app();
    axum::serve(listener, app).await.unwrap();
}
