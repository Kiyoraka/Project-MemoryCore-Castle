//! Every skill by section in the database, the way Home's skill book keeps its own (`tools/skilldb`,
//! the Keep the same): one row per `## ` section of a skill's SKILL.md (`mirror::skill_sections`, the
//! one splitter), in order. An index of `skill_files`: the whole text stays there, the rows are rebuilt
//! from it at launch, and joined back in order they give the same bytes (`render`).

use mysql::prelude::Queryable;

fn sql(what: &'static str) -> impl Fn(mysql::Error) -> String {
    move |_| format!("{what} did not work in the memory database.")
}

/// A skill's text put back together from its parts, in order (pure).
pub fn render(parts: &[(String, String, String)]) -> String {
    parts.iter().map(|(_, _, body)| body.as_str()).collect()
}

/// Rebuilds every skill's sections from its stored SKILL.md. Returns how many skills were indexed.
pub fn reindex(conn: &mut impl Queryable) -> Result<usize, String> {
    let skills: Vec<(String, String, String)> =
        conn.query("SELECT plugin, name, body FROM skill_files WHERE path = 'SKILL.md'").map_err(sql("Reading the skills"))?;
    conn.query_drop("DELETE FROM skill_sections").map_err(sql("Clearing the skill index"))?;
    for (plugin, name, body) in &skills {
        for (position, (key, heading, part)) in crate::mirror::skill_sections(body).into_iter().enumerate() {
            conn.exec_drop(
                "INSERT INTO skill_sections (plugin, skill, position, sect_key, heading, body) VALUES (?, ?, ?, ?, ?, ?)",
                (plugin, name, position as u32, key, heading.chars().take(250).collect::<String>(), part),
            )
            .map_err(sql("Indexing a skill"))?;
        }
    }
    Ok(skills.len())
}

/// How many sections a skill has (Settings > Database > Skills shows it, Task 45.1).
#[allow(dead_code)]
pub fn count(conn: &mut impl Queryable, plugin: &str, skill: &str) -> u64 {
    conn.exec_first("SELECT COUNT(*) FROM skill_sections WHERE plugin = ? AND skill = ?", (plugin, skill)).ok().flatten().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sections_joined_back_give_the_same_bytes() {
        let text = "---\nname: shard\ndescription: d\n---\n# Shard\nintro\n\n## When\nnow\n\n## How\n- one\n- two\n";
        let parts = crate::mirror::skill_sections(text);
        assert!(parts.len() >= 3, "top, When, How");
        assert_eq!(render(&parts), text);
    }
}
