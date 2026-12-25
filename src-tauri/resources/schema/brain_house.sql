-- A dream brain's own house (brain_store.rs): what was said with it, its notes, its dream diary, its day, and with
-- Reality on, what it did. Never a personality, rules or a self-description. {db} is the house's name.
CREATE TABLE IF NOT EXISTS `{db}`.`self` (
  id TINYINT NOT NULL PRIMARY KEY,
  kind VARCHAR(20) NOT NULL,
  model VARCHAR(200) NOT NULL,
  label VARCHAR(200) NOT NULL,
  made_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  schema_version INT NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS `{db}`.`talk` (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  day CHAR(10) NOT NULL,
  at VARCHAR(40) NOT NULL,
  at_ms BIGINT NOT NULL,
  who VARCHAR(10) NOT NULL,
  model VARCHAR(200) NOT NULL,
  text MEDIUMTEXT NOT NULL,
  picture VARCHAR(500) NULL,
  voice VARCHAR(500) NULL,
  tokens_in INT NULL,
  tokens_out INT NULL,
  ctx INT NULL,
  ms INT NULL,
  mark VARCHAR(10) NULL,
  KEY talk_at_ms (at_ms),
  KEY talk_day (day)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS `{db}`.`notes` (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  day CHAR(10) NOT NULL,
  at_ms BIGINT NOT NULL,
  summary TEXT NOT NULL,
  KEY notes_day (day)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS `{db}`.`dream_diary` (
  day CHAR(10) NOT NULL PRIMARY KEY,
  written_at VARCHAR(40) NOT NULL,
  entry TEXT NOT NULL,
  words INT NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
CREATE TABLE IF NOT EXISTS `{db}`.`log` (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  day CHAR(10) NOT NULL,
  at VARCHAR(40) NOT NULL,
  at_ms BIGINT NOT NULL,
  kind VARCHAR(30) NOT NULL,
  detail TEXT NOT NULL,
  KEY log_day (day)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
-- one row for each piece of work in a project: its branch waits until the member merges or drops it
CREATE TABLE IF NOT EXISTS `{db}`.`work` (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  day CHAR(10) NOT NULL,
  at VARCHAR(40) NOT NULL,
  at_ms BIGINT NOT NULL,
  place VARCHAR(500) NOT NULL,
  branch VARCHAR(200) NOT NULL,
  task TEXT NOT NULL,
  account TEXT NOT NULL,
  proof TEXT NOT NULL,
  state VARCHAR(12) NOT NULL,
  state_at VARCHAR(40) NULL,
  KEY work_day (day),
  UNIQUE KEY work_branch (place(180), branch)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
-- one row for each beat it played in a room of its own run
CREATE TABLE IF NOT EXISTS `{db}`.`rooms` (
  id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY,
  day CHAR(10) NOT NULL,
  at_ms BIGINT NOT NULL,
  room VARCHAR(20) NOT NULL,
  visit VARCHAR(120) NOT NULL,
  beat INT NOT NULL,
  card MEDIUMTEXT NOT NULL,
  UNIQUE KEY rooms_beat (room, visit, beat)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
