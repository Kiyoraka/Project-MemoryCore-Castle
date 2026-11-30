CREATE TABLE skill_proposals (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
 plugin VARCHAR(120) NOT NULL,
 name VARCHAR(120) NOT NULL,
 body MEDIUMTEXT NOT NULL,
 why TEXT NOT NULL,
 state VARCHAR(16) NOT NULL DEFAULT 'proposed',
 proposed_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
 decided_at DATETIME NULL,
 KEY ix_skill_proposals_state (state, id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE castle_switches (
 name VARCHAR(64) NOT NULL PRIMARY KEY,
 is_on TINYINT(1) NOT NULL,
 updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Forge (MemoryCore's self-improvement): the skills the companion proposes after doing the same task
-- by hand three times; each waits, proposed, until the member approves (installed as a database skill
-- with its thin stub) or declines it in Settings > Database > Skills. castle_switches mirrors the
-- member's switches the door must obey (it runs outside Castle and cannot read Castle's settings):
-- forge_proposals off makes `skill propose` refuse.
