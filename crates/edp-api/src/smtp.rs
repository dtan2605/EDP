//! Gửi lời mời qua SMTP (GĐ1d23, FR-046; tùy chọn — thiếu cấu hình thì chỉ trả liên kết).
//!
//! `EDP_SMTP_URL` quyết định TLS: `smtps://` dùng TLS ngay, `smtp://` nâng cấp STARTTLS khi máy chủ hỗ trợ.
//! Địa chỉ người nhận và liên kết rời máy chủ tới SMTP — đây là ngoại lệ NFR-011 đã ghi trong CR-008;
//! không có dữ liệu ảnh nào được gửi.
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

#[derive(Clone)]
pub struct Mailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl std::fmt::Debug for Mailer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Mailer(…)")
    }
}

impl Mailer {
    /// `None` khi thiếu `EDP_SMTP_URL` hoặc `EDP_SMTP_FROM` (đã kiểm đi cùng nhau ở `Config`).
    pub fn from_config(url: Option<&str>, from: Option<&str>) -> Option<Mailer> {
        let (url, from) = (url?, from?);
        let from: Mailbox = match from.parse() {
            Ok(m) => m,
            Err(e) => {
                tracing::error!("EDP_SMTP_FROM không hợp lệ: {e}");
                return None;
            }
        };
        // Mật khẩu nằm trong URL; không log URL.
        let transport = match AsyncSmtpTransport::<Tokio1Executor>::from_url(url) {
            Ok(t) => t.build(),
            Err(e) => {
                tracing::error!("EDP_SMTP_URL không hợp lệ: {e}");
                return None;
            }
        };
        Some(Mailer { transport, from })
    }

    /// Gửi thư mời ngắn (EN + VI). Trả lỗi dạng chuỗi để handler ghi `invite_email_failed`.
    pub async fn send_invite(&self, to: &str, link: &str, hours: i64) -> Result<(), String> {
        let to: Mailbox = to.parse().map_err(|e| format!("địa chỉ người nhận không hợp lệ: {e}"))?;
        let body = format!(
            "You have been invited to EDP.\nOpen this link to set your password (valid {hours} hours):\n{link}\n\n\
             Bạn được mời dùng EDP.\nMở liên kết sau để đặt mật khẩu (hiệu lực {hours} giờ):\n{link}\n\n\
             If you did not expect this message, ignore it. / Nếu bạn không chờ thư này, hãy bỏ qua.\n"
        );
        let msg = Message::builder()
            .from(self.from.clone())
            .to(to)
            .subject("EDP invitation / Lời mời dùng EDP")
            .body(body)
            .map_err(|e| format!("không dựng được thư: {e}"))?;
        self.transport.send(msg).await.map(|_| ()).map_err(|e| format!("SMTP: {e}"))
    }
}

/// Dựng transport có thời hạn chờ (giây) từ URL; dùng cho test với máy chủ giả lập.
pub fn transport(url: &str, timeout_seconds: u64) -> Result<AsyncSmtpTransport<Tokio1Executor>, String> {
    let builder = AsyncSmtpTransport::<Tokio1Executor>::from_url(url).map_err(|e| e.to_string())?;
    Ok(builder.timeout(Some(std::time::Duration::from_secs(timeout_seconds.max(1)))).build())
}

/// Thông tin đăng nhập tách khỏi URL (dùng khi URL không có user:pass).
pub fn credentials(user: &str, password: &str) -> Credentials {
    Credentials::new(user.to_owned(), password.to_owned())
}
