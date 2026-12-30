use axum::{Json, extract::rejection::JsonRejection};
use serde::Deserialize;

use crate::api::errors::ApiError;

const MAX_SIZE: u64 = 500 * 1024 * 1024;
const ALLOWED_TYPES: [&str; 3] = ["video/mp4", "video/quicktime", "video/webm"];

#[derive(Deserialize)]
pub struct CreateUploadRequest {
    filename: String,
    size_bytes: u64,
    content_type: String,
}

pub async fn create_upload(
    payload: Result<Json<CreateUploadRequest>, JsonRejection>,
) -> Result<&'static str, ApiError> {
    let Ok(Json(req)) = payload else {
        return Err(ApiError::InvalidRequest);
    };

    if req.filename.trim().is_empty() || req.size_bytes == 0 {
        return Err(ApiError::InvalidRequest);
    }

    if req.size_bytes > MAX_SIZE {
        return Err(ApiError::FileTooLarge);
    }

    if !ALLOWED_TYPES.contains(&req.content_type.as_str()) {
        return Err(ApiError::UnsupportedType);
    }

    Ok("Ok")
}
