use axum::{routing::get, Router};
use tower_service::Service;
use worker::*;

#[event(fetch)]
async fn fetch(
    _req: Request,
    _env: Env,
    _ctx: Context,
) -> Result<Response> {

    Response::from_json(&serde_json::json!({
        "success": true,
        "message": "Hello from Rust API"
    }))
}