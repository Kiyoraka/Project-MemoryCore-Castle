CREATE TABLE agents (
  name          VARCHAR(100) NOT NULL PRIMARY KEY,
  body          MEDIUMTEXT   NOT NULL,
  updated_at    DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_bin;

CREATE TABLE agent_history (
  id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
  name          VARCHAR(100) NOT NULL,
  body          MEDIUMTEXT   NOT NULL,
  replaced_at   DATETIME     NOT NULL DEFAULT CURRENT_TIMESTAMP,
  KEY ix_agent_history (name, id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_bin;
-- The companion's subagents (Claude Code's agents: a front matter with name, description, model,
-- tools, then the agent's instructions), kept here as their one true copy. When the member switches
-- it on (castle_switches 'agents_to_claude'), Castle writes each one to ~/.claude/agents/<name>.md,
-- marked as written by Castle, and leaves any agent file the member wrote alone.
