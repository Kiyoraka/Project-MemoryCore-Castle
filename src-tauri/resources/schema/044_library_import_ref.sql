ALTER TABLE library_books ADD COLUMN import_ref VARCHAR(120) NULL;
CREATE UNIQUE INDEX ux_library_import ON library_books (import_ref);
-- LIBRARY: a book imported from another service (a ChatGPT conversation: chatgpt:<its id>) remembers
-- where it came from, so importing again updates it and never keeps it twice. Null for the member's own
-- books and for books kept from the Spiral Library, which keep origin_ref (012).
