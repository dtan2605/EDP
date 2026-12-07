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
    /// GĐ1d23: `Retry-After` (giây) cho 429.
    pub retry_after: Option<i64>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: &'static str) -> ApiError {
        ApiError { status, code, message, extra: None, retry_after: None }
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
    // ----- GĐ1d23 -----
    pub fn rate_limited(retry_after: i64) -> ApiError {
        let mut e = ApiError::new(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", "Quá nhiều yêu cầu, thử lại sau");
        e.retry_after = Some(retry_after.max(1));
        e.with_extra(json!({"retry_after": retry_after.max(1)}))
    }
    pub fn auth_not_configured() -> ApiError {
        ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "AUTH_NOT_CONFIGURED", "Máy chủ chưa cấu hình khóa xác thực")
    }
    pub fn insecure_transport() -> ApiError {
        ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "AUTH_INSECURE_TRANSPORT", "Chỉ dùng MFA hoặc JWT khi máy chủ chạy trên loopback hoặc có TLS")
    }
    pub fn mfa_ticket_invalid() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "MFA_TICKET_INVALID", "Phiên xác thực hai lớp không hợp lệ hoặc đã hết hạn")
    }
    pub fn mfa_invalid() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "MFA_INVALID", "Mã xác thực hai lớp không đúng")
    }
    pub fn mfa_locked() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "MFA_LOCKED", "Tạm khóa xác thực hai lớp, thử lại sau")
    }
    pub fn mfa_required_for_admin() -> ApiError {
        ApiError::new(StatusCode::FORBIDDEN, "MFA_REQUIRED_FOR_ADMIN", "Quản trị bắt buộc bật xác thực hai lớp")
    }
    pub fn token_invalid() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "TOKEN_INVALID", "Token không hợp lệ hoặc đã hết hạn")
    }
    pub fn token_reused() -> ApiError {
        ApiError::new(StatusCode::UNAUTHORIZED, "TOKEN_REUSED", "Refresh token đã dùng lại; cả họ token đã bị thu hồi")
    }
    pub fn invite_invalid() -> ApiError {
        ApiError::bad_request("INVITE_INVALID", "Lời mời không hợp lệ, đã dùng hoặc đã hết hạn")
    }
    pub fn invite_limit() -> ApiError {
        ApiError::new(StatusCode::CONFLICT, "INVITE_LIMIT", "Đã đạt số lời mời đang chờ tối đa")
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
        let mut resp = (self.status, Json(body)).into_response();
        if let Some(secs) = self.retry_after {
            if let Ok(v) = axum::http::HeaderValue::from_str(&secs.to_string()) {
                resp.headers_mut().insert("retry-after", v);
            }
        }
        resp
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> ApiError {
        tracing::error!("lỗi cơ sở dữ liệu: {e}");
        ApiError::internal()
    }
}
