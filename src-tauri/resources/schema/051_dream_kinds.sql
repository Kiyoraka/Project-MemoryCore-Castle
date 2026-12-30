ALTER TABLE dream_changes ADD COLUMN kind VARCHAR(12) NOT NULL DEFAULT 'replace', ADD COLUMN was_lines MEDIUMTEXT NULL, ADD COLUMN becomes_lines MEDIUMTEXT NULL;

-- a dream's change has a kind: replace (the whole section, as every row before this one) | drop | merge | add.
-- old_body and new_body stay the whole section for every kind, so Accept and Undo work the same way; was_lines and
-- becomes_lines hold only the lines a drop, a merge or an add is about (NULL: the whole section, a replace).
-- the states are now proposed | accepted | dismissed (the member said No) | undone
