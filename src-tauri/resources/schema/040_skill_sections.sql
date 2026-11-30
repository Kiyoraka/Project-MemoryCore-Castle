CREATE TABLE skill_sections (
 plugin VARCHAR(120) NOT NULL,
 skill VARCHAR(120) NOT NULL,
 position INT UNSIGNED NOT NULL,
 sect_key VARCHAR(160) NOT NULL,
 heading VARCHAR(255) NOT NULL,
 body MEDIUMTEXT NOT NULL,
 PRIMARY KEY (plugin, skill, position),
 KEY ix_skill_sections_key (plugin, skill, sect_key)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_bin;

-- every skill by section, the way Home's skill book keeps its own (tools/skilldb): one row per "## "
-- section of a skill's SKILL.md, in order, the part before the first heading as "top". An index of
-- skill_files (the whole text stays there): rebuilt at launch, and joined back it gives the same bytes
