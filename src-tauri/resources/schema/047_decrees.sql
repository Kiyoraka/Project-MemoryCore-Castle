CREATE TABLE decrees (
  id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  number        INT UNSIGNED  NOT NULL,
  words         VARCHAR(400)  NOT NULL,
  reason        VARCHAR(1000) NULL,
  said_on       DATE          NULL,
  status        VARCHAR(8)    NOT NULL DEFAULT 'active',
  created_at    DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at    DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  UNIQUE KEY ux_decrees_number (number)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE decree_history (
  id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  decree_id     BIGINT UNSIGNED NOT NULL,
  words         VARCHAR(400)  NOT NULL,
  reason        VARCHAR(1000) NULL,
  said_on       DATE          NULL,
  status        VARCHAR(8)    NOT NULL,
  replaced_at   DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  KEY ix_decree_history (decree_id, id),
  CONSTRAINT fk_decree_history_decree FOREIGN KEY (decree_id) REFERENCES decrees (id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
-- The member's decrees (decrees.rs): their own standing rules for the companion, one row each, in
-- their own words. Only the member writes them (the PROFILE tab); the companion's door reads them
-- (`castle-memory decree list | show`) and has no verb that changes one. The active ones are placed
-- first in the memory at every wake, above everything else she reads.
-- number never changes once given and a decree is never deleted, so it can always be cited as
-- Decree N. words is the rule in one line; reason is why it exists (kept, not read at a wake);
-- said_on is the day the member said it. status: active (it binds) or lifted (kept, no longer binds).
