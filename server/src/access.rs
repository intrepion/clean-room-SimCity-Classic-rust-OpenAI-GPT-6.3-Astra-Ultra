use axum::{
    Json,
    body::{Body, to_bytes},
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Role {
    Host,
    Planner,
}

pub(crate) struct Gate {
    host: String,
    planner: String,
    window: Mutex<(Instant, [u8; 3])>,
}
impl Gate {
    // Fixed storage even when every invalid request uses a different token.
    fn allow(&self, role: Option<Role>) -> bool {
        let bucket = match role {
            Some(Role::Host) => 0,
            Some(Role::Planner) => 1,
            None => 2,
        };
        let Ok(mut window) = self.window.lock() else {
            return false;
        };
        if window.0.elapsed() >= Duration::from_secs(60) {
            *window = (Instant::now(), [0; 3]);
        }
        let used = &mut window.1[bucket];
        if *used >= 60 {
            return false;
        }
        *used += 1;
        true
    }

    pub fn new(host: &str, planner: &str) -> std::io::Result<Self> {
        if host == planner
            || [host, planner].iter().any(|key| {
                key.len() != 64
                    || !key
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            })
        {
            return Err(std::io::Error::other(
                "set distinct 64-digit lowercase hex host and planner tokens",
            ));
        }

        Ok(Self {
            host: host.to_owned(),
            planner: planner.to_owned(),
            window: Mutex::new((Instant::now(), [0; 3])),
        })
    }
}

fn reject(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(serde_json::json!({"code":code,"message":message})),
    )
        .into_response()
}

pub(crate) async fn protect(
    State(gate): State<Arc<Gate>>,
    mut req: Request,
    next: Next,
) -> Response {
    let bearer = req
        .headers()
        .get(header::AUTHORIZATION)
        .map(|h| h.as_bytes())
        .and_then(|v| v.strip_prefix(b"Bearer "))
        .unwrap_or_default();
    let role = match (
        bool::from(bearer.ct_eq(gate.host.as_bytes())),
        bool::from(bearer.ct_eq(gate.planner.as_bytes())),
    ) {
        (true, false) => Some(Role::Host),
        (false, true) => Some(Role::Planner),
        _ => None,
    };
    if !gate.allow(role) {
        return reject(
            StatusCode::TOO_MANY_REQUESTS,
            "resource_exhausted",
            "Request limit reached",
        );
    }
    let Some(role) = role else {
        return reject(
            StatusCode::UNAUTHORIZED,
            "unauthenticated",
            "Bearer token required",
        );
    };
    if req.method() != axum::http::Method::POST
        || !req
            .headers()
            .get("connect-protocol-version")
            .is_some_and(|v| v == "1")
    {
        return reject(
            StatusCode::BAD_REQUEST,
            "invalid_argument",
            "Use a Connect v1 POST",
        );
    }
    let media_type = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok());
    if !matches!(media_type, Some("application/json" | "application/proto"))
        || req.headers().contains_key(header::CONTENT_ENCODING)
    {
        return reject(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "invalid_argument",
            "Use uncompressed application/json or application/proto",
        );
    }
    req.extensions_mut().insert(role);
    let (parts, body) = req.into_parts();
    let body = match tokio::time::timeout(Duration::from_secs(3), to_bytes(body, 4096)).await {
        Ok(Ok(bytes)) => Body::from(bytes),
        Ok(Err(_)) => {
            return reject(
                StatusCode::PAYLOAD_TOO_LARGE,
                "resource_exhausted",
                "Invalid body or over 4096 bytes",
            );
        }
        Err(_) => {
            return reject(
                StatusCode::REQUEST_TIMEOUT,
                "deadline_exceeded",
                "Body timeout",
            );
        }
    };
    next.run(Request::from_parts(parts, body)).await
}
