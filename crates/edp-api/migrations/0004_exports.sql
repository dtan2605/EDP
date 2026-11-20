BEGIN;

-- EV chuẩn hóa dùng cho mô hình mặt nạ của revision (GĐ1d5d): do job auto_edit ghi (analysis.exposure_ev); revision tay và khôi phục kế thừa.
ALTER TABLE recipe_revision ADD COLUMN mask_ev REAL;

CREATE TABLE export (
  id          TEXT PRIMARY KEY,
  user_id     TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  status      TEXT NOT NULL CHECK (status IN ('running','packing','done','partial','failed','expired')),
  config_json TEXT NOT NULL,
  file_name   TEXT,
  size_bytes  INTEGER,
  expires_at  TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  finished_at TEXT
);
CREATE INDEX export_user ON export(user_id, created_at DESC);

CREATE TABLE export_item (
  export_id       TEXT NOT NULL REFERENCES export(id) ON DELETE CASCADE,
  image_id        TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  job_id          TEXT NOT NULL,
  recipe_revision INTEGER NOT NULL,
  stem            TEXT NOT NULL,
  status          TEXT NOT NULL CHECK (status IN ('queued','running','done','failed')),
  error_code      TEXT,
  error_detail    TEXT,
  files_json      TEXT,
  report_json     TEXT,
  PRIMARY KEY (export_id, image_id)
);
CREATE INDEX export_item_image ON export_item(image_id);

PRAGMA user_version = 4;

COMMIT;
