CREATE TABLE IF NOT EXISTS memory_copies (
  sign_in      VARCHAR(32)  CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL,
  kind         VARCHAR(32)  NOT NULL,
  ref          VARCHAR(190) NOT NULL,
  title        VARCHAR(255) NOT NULL DEFAULT '',
  body         MEDIUMTEXT   NOT NULL,
  digest       CHAR(64)     NOT NULL,
  updated_at   DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (sign_in, kind, ref)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE OR REPLACE SQL SECURITY DEFINER VIEW my_memory AS
  SELECT sign_in, kind, ref, title, body, digest, updated_at
  FROM memory_copies
  WHERE sign_in = LEFT(USER(), CHAR_LENGTH(USER()) - LOCATE('@', REVERSE(USER())))
  WITH CHECK OPTION;

CREATE OR REPLACE SQL SECURITY DEFINER VIEW memory_activity AS
  SELECT sign_in, COUNT(*) AS items, MAX(updated_at) AS last_copied
  FROM memory_copies
  GROUP BY sign_in;

-- Each person's memory, copied one way from their own PC at Save diary (memory_copy.rs), private to
-- them. Nobody is granted memory_copies itself. A person is granted my_memory only: the view runs as
-- its definer and shows the rows whose sign_in is the name the person signed in with, and WITH CHECK
-- OPTION refuses a row written under any other name. USER() is the client's own login (name@host),
-- not the definer, and the name is cut at the LAST @ because a sign-in name may itself be an email.
-- sign_in compares byte for byte (utf8mb4_bin), so two names differing only in case never meet.
-- memory_activity is the CEO's: how many items each person keeps and when they last copied, and
-- never a title, a reference or a body.
