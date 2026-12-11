CREATE TABLE IF NOT EXISTS members (
  sign_in      VARCHAR(32)  NOT NULL PRIMARY KEY,
  email        VARCHAR(254) NOT NULL,
  full_name    VARCHAR(120) NOT NULL,
  role         VARCHAR(16)  NOT NULL DEFAULT 'staff',
  must_change  TINYINT(1)   NOT NULL DEFAULT 1,
  active       TINYINT(1)   NOT NULL DEFAULT 1,
  created_at   DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at   DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  KEY ix_members_role (role)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS features (
  feature_key  VARCHAR(40)  NOT NULL PRIMARY KEY,
  label        VARCHAR(80)  NOT NULL,
  sort         INT          NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS role_features (
  role         VARCHAR(16)  NOT NULL,
  feature_key  VARCHAR(40)  NOT NULL,
  is_on        TINYINT(1)   NOT NULL DEFAULT 0,
  PRIMARY KEY (role, feature_key)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS member_features (
  sign_in      VARCHAR(32)  NOT NULL,
  feature_key  VARCHAR(40)  NOT NULL,
  is_on        TINYINT(1)   NOT NULL,
  PRIMARY KEY (sign_in, feature_key)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS edition_settings (
  name         VARCHAR(40)  NOT NULL PRIMARY KEY,
  value        VARCHAR(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

INSERT IGNORE INTO features (feature_key, label, sort) VALUES
  ('outreach_leads', 'Outreach: leads', 10),
  ('outreach_send', 'Outreach: send', 20),
  ('signals_search', 'Signals: search', 30),
  ('signals_read', 'Signals: read', 40),
  ('scriptorium', 'Scriptorium', 50),
  ('people', 'People', 60);

INSERT IGNORE INTO role_features (role, feature_key, is_on) VALUES
  ('ceo', 'outreach_leads', 1), ('ceo', 'outreach_send', 1), ('ceo', 'signals_search', 1),
  ('ceo', 'signals_read', 1), ('ceo', 'scriptorium', 1), ('ceo', 'people', 1),
  ('bizdev', 'outreach_leads', 1), ('bizdev', 'outreach_send', 1), ('bizdev', 'signals_search', 1),
  ('bizdev', 'signals_read', 1), ('bizdev', 'scriptorium', 1), ('bizdev', 'people', 0),
  ('staff', 'outreach_leads', 1), ('staff', 'outreach_send', 0), ('staff', 'signals_search', 0),
  ('staff', 'signals_read', 1), ('staff', 'scriptorium', 1), ('staff', 'people', 0);

-- An edition with its own database (edition_db.rs, edition_unlock.rs): its people, one MySQL account
-- each (members.sign_in is that account's name), the features the CEO turns on per role and per person,
-- and the edition's own settings (unlocked_at, unlocked_by). must_change asks for a person's own
-- password before anything opens. People is the CEO's alone: the app never lets it on for another role.
