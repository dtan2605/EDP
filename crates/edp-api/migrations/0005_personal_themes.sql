BEGIN;

-- Chủ đề cá nhân (GĐ1d7a): phần toàn cục của Recipe, khóa tên không phân biệt hoa thường theo người dùng.
CREATE TABLE personal_theme (
  id           TEXT PRIMARY KEY,
  user_id      TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  name         TEXT NOT NULL,
  name_key     TEXT NOT NULL,
  version      INTEGER NOT NULL,
  recipe_json  TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL,
  UNIQUE (user_id, name_key)
);
CREATE INDEX personal_theme_user ON personal_theme(user_id, created_at);

PRAGMA user_version = 5;

COMMIT;
