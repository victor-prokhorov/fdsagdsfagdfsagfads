use crate::trace_context;
use axum::{extract::Request, http::HeaderValue, middleware::Next, response::Response};

pub async fn trace_context_middleware(mut request: Request, next: Next) -> Response {
    let parent_ctx = trace_context::extract_trace_context(request.headers());
    let child_ctx = parent_ctx.child_span();
    let traceparent_value = child_ctx.to_header_value();
    request.extensions_mut().insert(child_ctx);
    let mut response = next.run(request).await;
    if let Ok(header_value) = HeaderValue::from_str(&traceparent_value) {
        response.headers_mut().insert("traceparent", header_value);
    }
    response
}
