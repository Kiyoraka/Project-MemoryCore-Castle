CREATE TABLE recall_chunks (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 entry_id BIGINT UNSIGNED NOT NULL,
 entry_date DATE NULL,
 title VARCHAR(255) NOT NULL,
 ord INT UNSIGNED NOT NULL,
 text_sha CHAR(64) NOT NULL,
 preview VARCHAR(240) NOT NULL,
 chunker TINYINT UNSIGNED NOT NULL DEFAULT 1,
 UNIQUE KEY ux_recall_chunks_entry_ord (entry_id, ord),
 KEY ix_recall_chunks_sha (text_sha)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE recall_vectors (
 text_sha CHAR(64) NOT NULL,
 model VARCHAR(40) NOT NULL,
 dims SMALLINT UNSIGNED NOT NULL,
 vector MEDIUMBLOB NOT NULL,
 created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 PRIMARY KEY (text_sha, model)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- the diary by meaning: one row per piece of an entry and one vector per text and model (little-endian
-- f32, length 1). An index, never a record: rebuilt from diary_entries at any time, and its rows never
-- travel in the memory backup (door.rs CACHE_TABLES)
