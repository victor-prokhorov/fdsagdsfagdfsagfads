use axum::http::HeaderMap;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct TraceContext {
    pub version: String,
    pub trace_id: String,
    pub parent_id: String,
    pub trace_flags: String,
}

impl TraceContext {
    pub fn parse(value: &str) -> Option<Self> {
        let parts: Vec<&str> = value.split('-').collect();
        if parts.len() != 4 {
            return None;
        }
        if parts[0] != "00" {
            return None;
        }
        if parts[1].len() != 32 || !parts[1].chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        if parts[1] == "00000000000000000000000000000000" {
            return None;
        }
        if parts[2].len() != 16 || !parts[2].chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        if parts[2] == "0000000000000000" {
            return None;
        }
        if parts[3].len() != 2 || !parts[3].chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        Some(TraceContext {
            version: parts[0].to_string(),
            trace_id: parts[1].to_string(),
            parent_id: parts[2].to_string(),
            trace_flags: parts[3].to_string(),
        })
    }

    pub fn new() -> Self {
        let trace_id = format!("{:032x}", Uuid::new_v4().as_u128());
        let parent_id = format!("{:016x}", Uuid::new_v4().as_u128() & 0xffffffffffffffff);
        TraceContext {
            version: "00".to_string(),
            trace_id,
            parent_id,
            trace_flags: "01".to_string(),
        }
    }

    pub fn to_header_value(&self) -> String {
        format!("{}-{}-{}-{}", self.version, self.trace_id, self.parent_id, self.trace_flags)
    }

    pub fn child_span(&self) -> Self {
        let parent_id = format!("{:016x}", Uuid::new_v4().as_u128() & 0xffffffffffffffff);
        TraceContext {
            version: self.version.clone(),
            trace_id: self.trace_id.clone(),
            parent_id,
            trace_flags: self.trace_flags.clone(),
        }
    }
}

impl Default for TraceContext {
    fn default() -> Self {
        Self::new()
    }
}

pub fn extract_trace_context(headers: &HeaderMap) -> TraceContext {
    headers
        .get("traceparent")
        .and_then(|v| v.to_str().ok())
        .and_then(TraceContext::parse)
        .unwrap_or_else(TraceContext::new)
}
