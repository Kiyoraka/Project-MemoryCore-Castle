CREATE TABLE stories (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 world VARCHAR(120) NOT NULL,
 title VARCHAR(255) NOT NULL DEFAULT '',
 setting MEDIUMTEXT NOT NULL,
 summary MEDIUMTEXT NOT NULL,
 updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
 UNIQUE KEY ux_stories_world (world)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE story_parts (
 story_id BIGINT UNSIGNED NOT NULL,
 part INT UNSIGNED NOT NULL,
 body MEDIUMTEXT NOT NULL,
 updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
 PRIMARY KEY (story_id, part)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE story_beats (
 story_id BIGINT UNSIGNED NOT NULL,
 number INT UNSIGNED NOT NULL,
 card MEDIUMTEXT NOT NULL,
 made_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 PRIMARY KEY (story_id, number)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE albums (
 slug VARCHAR(120) NOT NULL PRIMARY KEY,
 title VARCHAR(255) NOT NULL DEFAULT '',
 album MEDIUMTEXT NOT NULL,
 updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE songs (
 album VARCHAR(120) NOT NULL,
 slug VARCHAR(120) NOT NULL,
 title VARCHAR(255) NOT NULL DEFAULT '',
 song MEDIUMTEXT NOT NULL,
 updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
 PRIMARY KEY (album, slug)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE studio_docs (
 kind VARCHAR(12) NOT NULL,
 name VARCHAR(160) NOT NULL,
 doc MEDIUMTEXT NOT NULL,
 updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
 PRIMARY KEY (kind, name)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE media (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 kind VARCHAR(12) NOT NULL,
 path VARCHAR(500) NOT NULL,
 prompt MEDIUMTEXT NOT NULL,
 title VARCHAR(255) NOT NULL DEFAULT '',
 helper VARCHAR(60) NOT NULL DEFAULT '',
 bytes BIGINT UNSIGNED NOT NULL DEFAULT 0,
 sha256 CHAR(64) NOT NULL DEFAULT '',
 made_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 UNIQUE KEY ux_media_path (path(255))
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- the rest of the member's words as rows (Part E): a story's setting, summary, parts and beat cards
-- (story.rs, castle-beat.mjs), an album and its songs (music_studio.rs), a paint or photo document
-- (paint.rs, photo.rs), and each picture, video, song or voice with its prompt. Binary files stay files:
-- a media row keeps the relative path, size and sha256. Worlds stay files (their folder is a craft
-- folder the 3D helper, My tech and the WORLD room read).
