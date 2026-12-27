//! Registering Tower services as Aether routes.
//!
//! The adapter exists so middleware from the Tower ecosystem can wrap one route
//! without Aether adopting Tower internally. These tests speak the `Service` trait
//! directly; they do not depend on the `tower` crate.

use aether::prelude::*;
use std::convert::Infallible;
use std::future::{Ready, ready};
use std::task::{Context, Poll};
use tower_service::Service;

/// Answers every request with a fixed body.
#[derive(Clone)]
struct Constant(&'static str);

impl Service<RequestContext> for Constant {
    type Response = Response;
    type Error = Infallible;
    type Future = Ready<Result<Response, Infallible>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _req: RequestContext) -> Self::Future {
        ready(Ok(Response::text(self.0)))
    }
}

/// Always fails, so the error mapper is exercised.
#[derive(Clone)]
struct Failing;

impl Service<RequestContext> for Failing {
    type Response = Response;
    type Error = &'static str;
    type Future = Ready<Result<Response, &'static str>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _req: RequestContext) -> Self::Future {
        ready(Err("the service refused"))
    }
}

#[tokio::test]
async fn a_tower_service_answers_as_a_route() {
    let mut app = AetherApp::new();
    app = app.route_service(Method::Get, "/tower", Constant("from tower"));

    let client = TestClient::start(app).await;
    let res = client.get("/tower").send().await;
    assert_eq!(res.status, 200);
    assert_eq!(res.text(), "from tower");
    client.shutdown().await;
}

#[tokio::test]
async fn a_service_error_is_mapped_to_its_response() {
    let mut app = AetherApp::new();
    app = app.route_service_with(Method::Get, "/tower", Failing, |message| {
        Response::status(502, "Bad Gateway").header("X-Refusal", message)
    });

    let client = TestClient::start(app).await;
    let res = client.get("/tower").send().await;
    assert_eq!(res.status, 502);
    assert_eq!(res.header("x-refusal"), Some("the service refused"));
    client.shutdown().await;
}
