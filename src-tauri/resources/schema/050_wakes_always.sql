ALTER TABLE session_sections ADD COLUMN wakes_always TINYINT UNSIGNED NOT NULL DEFAULT 0;

-- a lighter wake: a session section the member keeps awake whatever its age (wake_note_tokens)
