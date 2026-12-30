use std::{sync::Arc, time::Duration};

use backend::storage::create_client;
use sqlx::postgres::PgPoolOptions;

use backend::api::{self, AppState};
use backend::config::ApiConfig;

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

    let s3client = create_client(&config.s3).await;

    s3client
        .head_bucket()
        .bucket(&config.s3.bucket)
        .send()
        .await
        .expect("cannot access S3 bucket, is Garage running?");

    let state = AppState {
        db,
        config: config.clone(),
        s3: s3client,
    };

    let app = api::app(state);

    let listener = tokio::net::TcpListener::bind(&config.bind_addr)
        .await
        .expect("could not bind address");
    println!("API listening on http://{}", config.bind_addr);

    axum::serve(listener, app).await.expect("server error");
}
