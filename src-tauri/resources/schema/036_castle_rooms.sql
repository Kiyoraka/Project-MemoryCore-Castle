CREATE TABLE castle_rooms (
 room VARCHAR(40) NOT NULL PRIMARY KEY,
 state VARCHAR(12) NOT NULL,
 changed_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- one row per room the member installed or removed (state installed | removed): the choice travels
-- with the memory backup, and every upgrade reads it before it sets anything up for a room
