BEGIN;

-- Lô xử lý riêng từng ảnh (GĐ1d19, spec mục 3): một lô là một lần áp chủ đề và/hoặc câu yêu cầu cho nhiều ảnh.
CREATE TABLE batch (
  id           TEXT PRIMARY KEY,
  user_id      TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  theme_id     TEXT,
  theme_version INTEGER,
  command      TEXT,
  status       TEXT NOT NULL CHECK (status IN ('queued','running','done','cancelled','failed')),
  total        INTEGER NOT NULL,
  done         INTEGER NOT NULL DEFAULT 0,
  failed       INTEGER NOT NULL DEFAULT 0,
  created_at   TEXT NOT NULL,
  finished_at  TEXT
);
CREATE INDEX batch_user ON batch(user_id, created_at DESC);
CREATE INDEX batch_status ON batch(status, created_at);

-- Mục của lô: một ảnh một mục; xóa ảnh thì mục đi theo (ON DELETE CASCADE).
CREATE TABLE batch_item (
  batch_id     TEXT NOT NULL REFERENCES batch(id) ON DELETE CASCADE,
  image_id     TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  position     INTEGER NOT NULL,
  status       TEXT NOT NULL CHECK (status IN ('queued','running','done','failed','skipped')),
  revision     INTEGER,
  report_json  TEXT,
  error_code   TEXT,
  error_detail TEXT,
  started_at   TEXT,
  finished_at  TEXT,
  PRIMARY KEY (batch_id, image_id)
);
CREATE INDEX batch_item_image ON batch_item(image_id);

PRAGMA user_version = 7;

COMMIT;
