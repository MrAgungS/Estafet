use std::sync::Arc;

use axum::{Router, routing::get};
use sqlx::PgPool;

use crate::config::ApiConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<ApiConfig>,
}
pub fn app(state: AppState) -> Router {
    let api = Router::new().route("/health", get(health));
    Router::new().nest("/api/v1", api).with_state(state)
}

async fn health() -> &'static str {
    "ok"
}
