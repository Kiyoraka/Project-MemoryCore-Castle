-- Which main companion wrote a diary page: claude, codex, agy or grok (the member may change their main; the pages
-- stay the companion's own). Empty for a page from before this, or one brought in from a file.

ALTER TABLE diary_entries ADD COLUMN written_by VARCHAR(20) NULL;
