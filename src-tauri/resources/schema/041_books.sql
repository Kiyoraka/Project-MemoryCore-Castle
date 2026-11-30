CREATE TABLE decisions (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 decided_on DATE NOT NULL,
 title VARCHAR(255) NOT NULL,
 choice TEXT NOT NULL,
 reasons TEXT NOT NULL,
 set_aside TEXT NOT NULL,
 project VARCHAR(255) NOT NULL DEFAULT '',
 created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 KEY ix_decisions_date (decided_on)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE post_mortems (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 happened_on DATE NOT NULL,
 title VARCHAR(255) NOT NULL,
 what_happened TEXT NOT NULL,
 cause TEXT NOT NULL,
 fix TEXT NOT NULL,
 lesson TEXT NOT NULL,
 project VARCHAR(255) NOT NULL DEFAULT '',
 created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 KEY ix_post_mortems_date (happened_on)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE topics (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 name VARCHAR(160) NOT NULL,
 created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 UNIQUE KEY uq_topics_name (name)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE topic_entries (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 topic_id BIGINT UNSIGNED NOT NULL,
 noted_on DATE NOT NULL,
 kind VARCHAR(16) NOT NULL,
 body TEXT NOT NULL,
 created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 KEY ix_topic_entries_topic (topic_id, noted_on),
 CONSTRAINT fk_topic_entry_topic FOREIGN KEY (topic_id) REFERENCES topics (id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- The companion's three books (MemoryCore's Decision Log, Post-Mortem and Topic Diary): a choice
-- that was not obvious with its reasons and the options set aside; a failure with its cause, fix
-- and lesson; and reusable knowledge kept by topic (a fix, a command, a lesson or a discovery).
-- The companion writes them through the door; DIARY reads them; recall searches them.
