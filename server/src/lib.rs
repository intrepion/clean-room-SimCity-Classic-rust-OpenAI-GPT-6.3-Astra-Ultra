//! Loopback transport for one optional Bellwether Cut session.
use axum::{Router, middleware::from_fn_with_state};
use connectrpc::{ConnectError, Encodable, RequestContext, ServiceRequest, ServiceResult};
use std::{path::Path, sync::Arc};
use store::Session;
mod access;
mod store;
use access::{Gate, Role, protect};

connectrpc::include_generated!();
use ebbstreet::v1::{Harbor, ReadRequest, Snapshot, SubmitRequest};

pub fn app(db: &Path, host: &str, planner: &str) -> std::io::Result<Router> {
    let tokens = Arc::new(Gate::new(host, planner)?);
    let rpc = connectrpc::Router::new()
        .add_service(Arc::new(Session::open(db)?))
        .into_axum_service();
    Ok(Router::new()
        .fallback_service(rpc)
        .layer(from_fn_with_state(tokens, protect)))
}

impl Harbor for Session {
    async fn read<'a>(
        &'a self,
        _ctx: RequestContext,
        _req: ServiceRequest<'_, ReadRequest>,
    ) -> ServiceResult<impl Encodable<Snapshot> + use<'a>> {
        self.process(None).await.map(connectrpc::Response::new)
    }
    async fn submit<'a>(
        &'a self,
        ctx: RequestContext,
        req: ServiceRequest<'_, SubmitRequest>,
    ) -> ServiceResult<impl Encodable<Snapshot> + use<'a>> {
        let role = *ctx
            .extensions()
            .get::<Role>()
            .ok_or_else(|| ConnectError::unauthenticated("Missing credentials"))?;
        if role != Role::Host && req.ticks != 0 {
            return Err(ConnectError::permission_denied(
                "Only the host can advance time",
            ));
        }
        if req.expected_revision == 0
            || !(1..=64).contains(&req.request_id.len())
            || !req
                .request_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
            || req.ticks > 6000
            || (req.ticks == 0) == req.project.is_empty()
        {
            return Err(ConnectError::invalid_argument(
                "Provide a revision, 1-64 character request ID and one project or 1-6000 ticks",
            ));
        }
        self.process(Some((role, req.to_owned_message())))
            .await
            .map(connectrpc::Response::new)
    }
}
