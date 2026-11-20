BEGIN;

CREATE TABLE recipe_revision (
  image_id       TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  revision       INTEGER NOT NULL,
  schema_version INTEGER NOT NULL,
  recipe_json    TEXT NOT NULL,
  theme_id       TEXT,
  theme_version  INTEGER,
  label          TEXT NOT NULL,
  created_at     TEXT NOT NULL,
  PRIMARY KEY (image_id, revision)
);

PRAGMA user_version = 3;

COMMIT;
