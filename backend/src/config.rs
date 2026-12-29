use std::env;

pub struct DatabaseConfig {
    pub database_url: String,
}

impl DatabaseConfig {
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
        }
    }
}

pub struct S3Config {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
}

impl S3Config {
    pub fn from_env() -> Self {
        Self {
            endpoint: env::var("S3_ENDPOINT").expect("S3_ENDPOINT must be set"),
            region: env::var("S3_REGION").expect("S3_REGION must be set"),
            bucket: env::var("S3_BUCKET").expect("S3_BUCKET must be set"),
        }
    }
}

pub struct ApiConfig {
    pub database: DatabaseConfig,
    pub s3: S3Config,
    pub bind_addr: String,
}

impl ApiConfig {
    pub fn from_env() -> Self {
        Self {
            database: DatabaseConfig::from_env(),
            s3: S3Config::from_env(),
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string()),
        }
    }
}
