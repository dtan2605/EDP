BEGIN;

-- Chủ đề cá nhân (GĐ1d7b): độ lệch phơi sáng (EV) đặt vào normalize.exposure_offset; mặc định 0 cho dòng cũ.
ALTER TABLE personal_theme ADD COLUMN exposure_offset REAL NOT NULL DEFAULT 0;

PRAGMA user_version = 6;

COMMIT;
