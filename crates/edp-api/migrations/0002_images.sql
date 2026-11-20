BEGIN;

CREATE TABLE image (
  id             TEXT PRIMARY KEY,
  user_id        TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  filename       TEXT NOT NULL,
  stored_name    TEXT NOT NULL,
  sha256         TEXT NOT NULL,
  size_bytes     INTEGER NOT NULL,
  make           TEXT,
  model          TEXT,
  width          INTEGER,
  height         INTEGER,
  status         TEXT NOT NULL CHECK (status IN ('queued','processing','ready','failed')),
  error_code     TEXT,
  error_detail   TEXT,
  libraw_version TEXT,
  created_at     TEXT NOT NULL
);
CREATE INDEX image_user ON image(user_id, created_at DESC);

CREATE TABLE job (
  id            TEXT PRIMARY KEY,
  image_id      TEXT REFERENCES image(id) ON DELETE CASCADE,
  kind          TEXT NOT NULL CHECK (kind IN ('ingest','auto_edit','mask','export')),
  status        TEXT NOT NULL CHECK (status IN ('queued','running','done','failed')),
  attempt       INTEGER NOT NULL DEFAULT 0,
  error_code    TEXT,
  payload_json  TEXT NOT NULL,
  result_json   TEXT,
  created_at    TEXT NOT NULL,
  started_at    TEXT,
  finished_at   TEXT
);
CREATE INDEX job_status ON job(status, created_at);

PRAGMA user_version = 2;

COMMIT;
