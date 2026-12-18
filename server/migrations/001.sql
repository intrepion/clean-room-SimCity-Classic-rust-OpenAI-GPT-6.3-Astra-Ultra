CREATE TABLE city (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  revision INTEGER NOT NULL CHECK (revision >= 1),
  snapshot TEXT NOT NULL
) STRICT;

CREATE TABLE receipts (
  role TEXT NOT NULL,
  request_id TEXT NOT NULL,
  project TEXT NOT NULL,
  ticks INTEGER NOT NULL,
  applied_revision INTEGER NOT NULL UNIQUE,
  PRIMARY KEY (role, request_id)
) STRICT;
PRAGMA application_id = 0x45424253; -- EBBS
PRAGMA user_version = 1;
