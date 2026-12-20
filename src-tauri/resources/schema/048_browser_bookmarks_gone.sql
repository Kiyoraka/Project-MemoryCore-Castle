CREATE TABLE browser_bookmarks_gone (
  url_hash      CHAR(64)      NOT NULL PRIMARY KEY,
  gone_at       DATETIME      NOT NULL DEFAULT CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
-- The bookmarks the member deleted (BROWSER's bar and folders, vault.rs remove_bookmarks): only the
-- SHA-256 of each address (browser_bookmarks.url_hash), never the address, so a Chrome import never
-- brings one back. The star takes a hash off again when the member bookmarks that page anew.
