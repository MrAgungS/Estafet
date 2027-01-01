use aws_sdk_s3::presigning::PresigningConfig;
use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::api::{AppState, errors::ApiError};

const MAX_SIZE: u64 = 500 * 1024 * 1024;
const PRESIGNING_TIME: u64 = 15 * 60;
const ALLOWED_TYPES: [&str; 3] = ["video/mp4", "video/quicktime", "video/webm"];

#[derive(Deserialize)]
pub struct CreateUploadRequest {
    filename: String,
    size_bytes: u64,
    content_type: String,
}

#[derive(Serialize)]
struct UploadHeaders {
    #[serde(rename = "Content-Type")]
    content_type: String,
}

#[derive(Serialize)]
pub struct CreateUploadResponse {
    upload_id: Uuid,
    upload_url: String,
    method: &'static str,
    headers: UploadHeaders,
    #[serde(with = "time::serde::rfc3339")]
    expires_at: OffsetDateTime,
}

pub async fn create_upload(
    State(state): State<AppState>,
    payload: Result<Json<CreateUploadRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreateUploadResponse>), ApiError> {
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

    let upload_id = Uuid::new_v4();
    let key = format!("uploads/{}", upload_id);

    let presigning =
        PresigningConfig::expires_in(Duration::from_secs(PRESIGNING_TIME)).map_err(|e| {
            eprintln!("presigning config error: {e}");
            ApiError::Internal
        })?;

    let presigned = state
        .s3
        .put_object()
        .bucket(&state.config.s3.bucket)
        .key(&key)
        .content_type(&req.content_type)
        .presigned(presigning)
        .await
        .map_err(|e| {
            eprintln!("Presign error: {e}");
            ApiError::Internal
        })?;

    let expires_at: time::OffsetDateTime = sqlx::query_scalar(
        r#"INSERT INTO 
        upload_sessions (id, object_key, filename, content_type, declared_size, expires_at)
        VALUES ($1, $2, $3, $4, $5, NOW() + ($6 * INTERVAL '1 second')) 
        RETURNING expires_at"#,
    )
    .bind(upload_id)
    .bind(&key)
    .bind(&req.filename)
    .bind(&req.content_type)
    .bind(req.size_bytes as i64)
    .bind(PRESIGNING_TIME as i64)
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        eprintln!("Insert uploads session error: {e}");
        ApiError::Internal
    })?;

    let res = CreateUploadResponse {
        upload_id,
        upload_url: presigned.uri().to_string(),
        method: "PUT",
        headers: UploadHeaders {
            content_type: req.content_type,
        },
        expires_at,
    };

    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn confirm_upload(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<String, ApiError> {
    let Path(id) = id.map_err(|_| ApiError::InvalidRequest)?;

    let row: Option<(String, Option<Uuid>, bool)> = sqlx::query_as(
        r#"
            SELECT status, video_id, expires_at <= NOW()
            FROM upload_sessions WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        eprintln!("select upload session error: {e}");
        ApiError::Internal
    })?;

    let Some((status, video_id, expired)) = row else {
        return Err(ApiError::UploadNotFound);
    };

    if status == "confirmed" {
        let Some(video_id) = video_id else {
            eprintln!("upload session {id} is confirmed but has no video_id");
            return Err(ApiError::Internal);
        };

        return Ok(video_id.to_string());
    }

    if expired {
        return Err(ApiError::UploadExpired);
    }

    Ok("ok".to_string())
}
