use std::{sync::Arc, time::Duration};

use sqlx::postgres::PgPoolOptions;

use backend::config::ApiConfig;
use backend::routes::{self, AppState};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let config = Arc::new(ApiConfig::from_env());

    let db = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database.database_url)
        .await
        .expect("could not connect to postgres");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("migration failed");

    let state = AppState {
        db,
        config: config.clone(),
    };
    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind(&config.bind_addr)
        .await
        .expect("could not bind address");
    println!("API listening on http://{}", config.bind_addr);

    axum::serve(listener, app).await.expect("server error");
}
