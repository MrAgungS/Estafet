use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;

#[derive(Debug)]
pub enum ApiError {
    InvalidRequest,
    FileTooLarge,
    UnsupportedType,
    Internal,
    UploadNotFound,
    UploadExpired,
}

#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match self {
            ApiError::InvalidRequest => (
                StatusCode::BAD_REQUEST,
                "INVALID_REQUEST",
                "Request body is invalid.",
            ),
            ApiError::FileTooLarge => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "FILE_TOO_LARGE",
                "File exceeds the 500 MiB limit.",
            ),
            ApiError::UnsupportedType => (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "UNSUPPORTED_TYPE",
                "Content type not allowed.",
            ),
            ApiError::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "Something went wrong.",
            ),
            ApiError::UploadNotFound => (
                StatusCode::NOT_FOUND,
                "UPLOAD_NOT_FOUND",
                "Request Upload was not found",
            ),
            ApiError::UploadExpired => (
                StatusCode::GONE,
                "UPLOAD_EXPIRED",
                "Upload session has expired",
            ),
        };

        let body = ErrorBody {
            error: ErrorDetail { code, message },
        };

        (status, Json(body)).into_response()
    }
}
