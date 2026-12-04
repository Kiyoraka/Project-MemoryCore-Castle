CREATE TABLE companion_heart (
  id         BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  feeling    VARCHAR(16)   NOT NULL,
  strength   VARCHAR(8)    NOT NULL,
  cause      VARCHAR(200)  NOT NULL,
  felt_at    DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP,
  fades_at   DATETIME      NOT NULL,
  eased_at   DATETIME      NULL,
  eased_why  VARCHAR(200)  NULL,
  KEY ix_heart_live (eased_at, fades_at),
  KEY ix_heart_felt (felt_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- The companion's heart (heart.rs): what it feels right now, under the day's mood. One row per
-- feeling: one word from the fixed list, a strength (little | clearly | deeply) that fades after
-- 2, 8 or 24 hours, and always its cause in one plain line. A feeling is live until fades_at, or
-- until the companion eases it (eased_at, with eased_why). Every row is kept as the heart's history.
