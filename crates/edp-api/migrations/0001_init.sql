BEGIN;

CREATE TABLE user (
  id                    TEXT PRIMARY KEY,
  email                 TEXT NOT NULL UNIQUE,
  password_hash         TEXT NOT NULL,
  is_admin              INTEGER NOT NULL DEFAULT 0,
  created_at            TEXT NOT NULL,
  disabled_at           TEXT,
  quota_bytes           INTEGER,
  must_change_password  INTEGER NOT NULL DEFAULT 1,
  failed_count          INTEGER NOT NULL DEFAULT 0,
  first_failed_at       TEXT,
  locked_until          TEXT
);

CREATE TABLE session (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  created_at    TEXT NOT NULL,
  last_seen_at  TEXT NOT NULL,
  revoked_at    TEXT
);
CREATE INDEX session_user ON session(user_id);

CREATE TABLE audit_log (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id     TEXT,
  action      TEXT NOT NULL CHECK (action IN (
    'login','login_failed','logout',
    'account_create','account_lock','account_unlock','password_reset','password_change',
    'upload','export','delete','account_data_delete')),
  target_id   TEXT,
  created_at  TEXT NOT NULL
);
CREATE INDEX audit_created ON audit_log(created_at);

PRAGMA user_version = 1;

COMMIT;
