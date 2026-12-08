use crate::models::users;
use axum::http::{header, HeaderValue, StatusCode};
use loco_rs::prelude::*;
use serde_json::Value;

/// Renders a browser page without permitting shared caching of its CSRF token.
///
/// # Errors
/// Returns template loading or rendering errors.
pub fn page(
    v: &TeraView,
    user: Option<&users::Model>,
    title: &str,
    template: &str,
    mut data: Value,
    status: StatusCode,
) -> Result<Response> {
    data["title"] = title.into();
    data["user"] = user.map_or(Value::Null, |u| data!({"id": u.id, "name": u.name}));
    let mut response = format::view(v, template, data)?;
    *response.status_mut() = status;
    // Pages may carry session-specific controls and authenticity tokens.
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(response)
}
