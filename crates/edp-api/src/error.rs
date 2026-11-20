//! Lỗi API theo định dạng `{code, message, request_id}` (docs/api/openapi.yaml). `request_id` lấy từ task-local do middleware đặt.
//! `extra` (GĐ1d5c) là đối tượng JSON trộn thêm vào thân lỗi, ví dụ `current` của `REVISION_CONFLICT`.
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

tokio::task_local! {
    pub static REQUEST_ID: String;
}

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: &'static str,
    pub extra: Option<Value>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: &'static str) -> ApiError {
        ApiError { status, code, message, extra: None }
    }
    /// Thêm các trường của `extra` (phải là đối tượng JSON) vào thân lỗi.
    pub fn with_extra(mut self, extra: Value) -> ApiError {
        self.extra = Some(extra);
        self
    }
    pub fn auth_required() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "AUTH_REQUIRED", "Cần đăng nhập")
    }
    pub fn auth_invalid() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "AUTH_INVALID", "Email hoặc mật khẩu không đúng, hoặc tài khoản tạm thời không đăng nhập được")
    }
    pub fn forbidden() -> ApiError {
        ApiError::new(StatusCode::FORBIDDEN, "FORBIDDEN", "Không có quyền")
    }
    pub fn not_found() -> ApiError {
        ApiError::new(StatusCode::NOT_FOUND, "NOT_FOUND", "Không tìm thấy")
    }
    pub fn bad_request(code: &'static str, message: &'static str) -> ApiError {
        ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, code, message)
    }
    pub fn internal() -> ApiError {
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL", "Lỗi máy chủ")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let request_id = REQUEST_ID.try_with(|r| r.clone()).ok();
        let mut body = json!({"code": self.code, "message": self.message, "request_id": request_id});
        if let (Some(Value::Object(extra)), Some(obj)) = (self.extra, body.as_object_mut()) {
            for (k, v) in extra {
                obj.insert(k, v);
            }
        }
        (self.status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> ApiError {
        tracing::error!("lỗi cơ sở dữ liệu: {e}");
        ApiError::internal()
    }
}
