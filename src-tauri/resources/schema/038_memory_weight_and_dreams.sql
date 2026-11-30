ALTER TABLE session_sections ADD COLUMN sleeps TINYINT UNSIGNED NOT NULL DEFAULT 0, ADD COLUMN cap_tokens INT UNSIGNED NULL;

ALTER TABLE session_section_history ADD COLUMN refused TINYINT UNSIGNED NOT NULL DEFAULT 0;

CREATE TABLE dream_changes (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 target VARCHAR(255) NOT NULL,
 old_body MEDIUMTEXT NOT NULL,
 new_body MEDIUMTEXT NOT NULL,
 reason VARCHAR(500) NOT NULL,
 proof VARCHAR(300) NOT NULL,
 state VARCHAR(12) NOT NULL DEFAULT 'proposed',
 proposed_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 decided_at DATETIME NULL,
 KEY ix_dream_changes_state (state, id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_bin;

-- a lighter wake (S-1130-5): a session section may sleep until asked, may carry a cap (a write that
-- leaves it above the cap and heavier is refused, its words kept in the history marked refused), and a
-- dream proposes changes the member accepts or undoes by id (proposed | accepted | undone)
