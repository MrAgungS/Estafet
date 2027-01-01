use aws_sdk_s3::Client;
use axum::{Router, routing::get, routing::post};
use sqlx::PgPool;
use std::sync::Arc;

use crate::{
    api::uploads::{confirm_upload, create_upload},
    config::ApiConfig,
};
mod errors;
mod uploads;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<ApiConfig>,
    pub s3: Client,
}

pub fn app(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/uploads", post(create_upload))
        .route("/uploads/{upload_id}/confirm", post(confirm_upload));
    Router::new().nest("/api/v1", api).with_state(state)
}

async fn health() -> &'static str {
    "ok"
}
