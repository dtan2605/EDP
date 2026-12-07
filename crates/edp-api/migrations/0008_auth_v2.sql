BEGIN;

-- GĐ1d23 (CR-008): xác thực v2. Cột MFA và phiên bản token trên `user`.
ALTER TABLE user ADD COLUMN token_version INTEGER NOT NULL DEFAULT 0;
ALTER TABLE user ADD COLUMN mfa_enabled INTEGER NOT NULL DEFAULT 0;
ALTER TABLE user ADD COLUMN mfa_secret_enc TEXT;
ALTER TABLE user ADD COLUMN mfa_confirmed_at TEXT;
ALTER TABLE user ADD COLUMN mfa_last_step INTEGER;
ALTER TABLE user ADD COLUMN mfa_failed_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE user ADD COLUMN mfa_first_failed_at TEXT;
ALTER TABLE user ADD COLUMN mfa_locked_until TEXT;

-- Mã khôi phục MFA: chỉ lưu băm, dùng một lần.
CREATE TABLE mfa_recovery_code (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id    TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  code_hash  TEXT NOT NULL,
  created_at TEXT NOT NULL,
  used_at    TEXT,
  UNIQUE (user_id, code_hash)
);
CREATE INDEX mfa_recovery_user ON mfa_recovery_code(user_id, used_at);

-- Vé tạm sau khi đúng mật khẩu nhưng chưa qua MFA (spec 4.1–4.3).
CREATE TABLE mfa_ticket (
  id         TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  purpose    TEXT NOT NULL CHECK (purpose IN ('verify','enroll')),
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  used_at    TEXT
);
CREATE INDEX mfa_ticket_user ON mfa_ticket(user_id, used_at);

-- Refresh token đục, xoay vòng theo họ (spec 4.5).
CREATE TABLE refresh_token (
  id         TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  family_id  TEXT NOT NULL,
  token_hash TEXT NOT NULL UNIQUE,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  used_at    TEXT,
  revoked_at TEXT,
  replaced_by TEXT
);
CREATE INDEX refresh_user ON refresh_token(user_id);
CREATE INDEX refresh_family ON refresh_token(family_id);

-- Lời mời một lần (FR-046, DEC-044).
CREATE TABLE registration_invite (
  id          TEXT PRIMARY KEY,
  email       TEXT NOT NULL,
  token_hash  TEXT NOT NULL UNIQUE,
  created_by  TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  created_at  TEXT NOT NULL,
  expires_at  TEXT NOT NULL,
  used_at     TEXT,
  revoked_at  TEXT,
  email_sent  INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX invite_created_by ON registration_invite(created_by, used_at, revoked_at);

-- Dựng lại audit_log: thêm hành động mới, request_id và result (FR-035 mở rộng).
CREATE TABLE audit_log_new (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id     TEXT,
  action      TEXT NOT NULL CHECK (action IN (
    'login','login_failed','logout',
    'account_create','account_lock','account_unlock','password_reset','password_change',
    'upload','export','delete','account_data_delete',
    'invite_create','invite_email_sent','invite_email_failed','invite_revoke','invite_accept',
    'mfa_enroll_start','mfa_enroll','mfa_verify_failed','mfa_disable','mfa_reset',
    'token_issue','token_refresh','token_revoke',
    'rate_limited')),
  target_id   TEXT,
  request_id  TEXT,
  result      TEXT NOT NULL DEFAULT 'ok',
  created_at  TEXT NOT NULL
);
INSERT INTO audit_log_new (id, user_id, action, target_id, created_at)
  SELECT id, user_id, action, target_id, created_at FROM audit_log;
DROP TABLE audit_log;
ALTER TABLE audit_log_new RENAME TO audit_log;
CREATE INDEX audit_created ON audit_log(created_at);

PRAGMA user_version = 8;

COMMIT;
