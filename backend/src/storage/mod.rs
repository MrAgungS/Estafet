use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::Client;

use crate::config::S3Config;

pub async fn create_client(config: &S3Config) -> Client {
    let shared_config = aws_config::load_defaults(BehaviorVersion::latest()).await;

    let s3_config = aws_sdk_s3::config::Builder::from(&shared_config)
        .endpoint_url(&config.endpoint)
        .region(Region::new(config.region.clone()))
        .force_path_style(true)
        .build();

    Client::from_conf(s3_config)
}
