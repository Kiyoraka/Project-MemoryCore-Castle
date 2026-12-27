//! STORY with a dream brain (Reality): the brain plays its own run of one of the member's worlds. It only speaks: it
//! gets the world as it was at its opening, this run so far and the member's words, and answers one beat card. Castle
//! checks the card, asks once more when it is broken, and keeps it in the brain's own house (`rooms`). Nothing here
//! writes the member's `adventures/`; the world is only read.
//!
//! A run is a visit, `<world>/<when it began>`. Its card is the one castle-beat.mjs writes, with `said` beside it: the
//! member's words the beat answers.

use crate::brain::{self, Names};
use crate::settings::SettingsStore;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use tauri::{AppHandle, Emitter, State};

const ROOM: &str = "story";
const SAY: &str = "(Say something)";
const WORLD_MOST: usize = 100;
const WORDS_MOST: usize = 4_000;
const SETTING_MOST: usize = 12_000;
/// The newest beats given back whole, up to so many letters; of the older ones only what the member chose.
const WHOLE_BEATS: usize = 12;
const WHOLE_MOST: usize = 24_000;
const LINES_MOST: usize = 60;
const LINE_MOST: usize = 6_000;

/// One beat at a time.
static PLAYING: AtomicBool = AtomicBool::new(false);

/// Whether a beat is being written now.
pub(crate) fn playing() -> bool {
    PLAYING.load(std::sync::atomic::Ordering::SeqCst)
}

/// The world as it was at its opening: what the member's own adventure found, fought and reached is left out, so the
/// brain's run is its own and their story stays theirs. Pure.
pub fn opening_of(setting: &str) -> String {
    let theirs = |heading: &str| ["key items", "enemies encountered", "progress"].contains(&heading.trim().to_lowercase().as_str());
    let mut kept = Vec::new();
    let mut out = false;
    for line in setting.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            out = theirs(heading);
        } else if line.starts_with("# ") {
            out = false;
        }
        if !out {
            kept.push(line);
        }
    }
    kept.join("\n").trim().chars().take(SETTING_MOST).collect()
}

/// The storyteller's rules for one beat. Pure.
pub fn rules(names: &Names, parts: &[(&'static str, String)], setting: &str, scenes: &[String]) -> String {
    let Names { companion, member } = names;
    let mut out = format!(
        "You are {companion}, telling {member} an interactive story in the world below, as a visual novel. This run is your own: it begins at the world's opening and goes where {member}'s choices take it.\n\n## The world\n{setting}\n\n"
    );
    for (tag, body) in parts {
        out.push_str(&format!("## {}\n{}\n\n", if *tag == "look" || *tag == "mood" { "How you look and feel" } else { "Who you are" }, body.trim()));
    }
    if !scenes.is_empty() {
        out.push_str(&format!("## The pictures of this world\n{}\n\n", scenes.join("\n")));
    }
    out.push_str(&format!(
        "## How you answer\n\
         With one JSON object and nothing else: no fence, no word before or after it.\n\
         {{\"chapter\": \"Chapter 1 - The Gate\", \"scene\": \"\", \"lines\": [{{\"speaker\": \"\", \"text\": \"...\"}}, {{\"speaker\": \"Guard\", \"text\": \"...\"}}], \"choices\": [\"...\", \"...\", \"{SAY}\"]}}\n\
         - `speaker` \"\" is narration; any other is a name in the story. Spoken words are lines of their own.\n\
         - `scene` is one of the pictures listed above, exactly as written, when it fits; else \"\".\n\
         - `choices`: 3 to 5, the last one \"{SAY}\". An empty list only on the closing beat of an ending.\n\
         - No other key. You cannot draw, speak aloud or save; Castle keeps the story.\n\n\
         ## How you tell it\n\
         Rich light-novel prose: sight, sound, smell, thought. {member}'s hero is the main character, and you never decide what the hero says or does beyond the choice made. \
         Keep the world's mode and power level: Duo means {companion} is in the party with lines and deeds of their own, Solo means {companion} only narrates; OP wins with style, Balanced can truly hurt. \
         A fight takes at least two exchanges, in prose, never numbers. Write in the language {member} writes in. Keep the story kind to {member}."
    ));
    out
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("").trim()
}

/// A run so far, as the brain is given it back. Pure.
pub fn so_far(beats: &[Value], member: &str) -> String {
    let whole = |card: &Value| {
        let mut out = format!("### Beat {}", card["beat"]);
        if !text_of(card, "said").is_empty() {
            out.push_str(&format!("\n{member}: {}", text_of(card, "said")));
        }
        for l in card["lines"].as_array().into_iter().flatten() {
            let who = text_of(l, "speaker");
            out.push_str(&if who.is_empty() { format!("\n{}", text_of(l, "text")) } else { format!("\n{who}: \"{}\"", text_of(l, "text")) });
        }
        out
    };
    let (mut newest, mut used) = (Vec::new(), 0);
    for card in beats.iter().rev().take(WHOLE_BEATS) {
        let text = whole(card);
        used += text.chars().count();
        if used > WHOLE_MOST && !newest.is_empty() {
            break;
        }
        newest.push(text);
    }
    newest.reverse();
    let older: Vec<String> = beats[..beats.len() - newest.len()]
        .iter()
        .map(|c| format!("- {} (beat {}): {member} chose: {}", text_of(c, "chapter"), c["beat"], text_of(c, "said").chars().take(200).collect::<String>()))
        .collect();
    let earlier = if older.is_empty() { String::new() } else { format!("## Earlier in this run\n{}\n\n", older.join("\n")) };
    format!("{earlier}## The run so far\n{}", newest.join("\n\n"))
}

/// The member's words: a number is that choice of the newest beat. Pure.
pub fn chosen(newest: Option<&Value>, words: &str) -> String {
    let words = words.trim();
    words.parse::<usize>().ok().and_then(|n| newest?["choices"].as_array()?.get(n.checked_sub(1)?)?.as_str()).unwrap_or(words).to_string()
}

/// The brain's answer as a card for the stage, or what is wrong with its shape. A picture this world does not have is
/// left out (the stage keeps the last one). Pure.
pub fn card_of(answer: &str, scenes: &[String]) -> Result<Map<String, Value>, String> {
    let text = brain::shown(answer);
    let (from, to) = (text.find('{').ok_or("There was no JSON object in it.")?, text.rfind('}').ok_or("The JSON object was not finished.")?);
    let card: Value = text.get(from..=to).and_then(|t| serde_json::from_str(t).ok()).ok_or("It was not valid JSON.")?;
    let card = card.as_object().ok_or("The card must be one JSON object.")?;
    if let Some(key) = card.keys().find(|k| !["beat", "chapter", "scene", "lines", "choices"].contains(&k.as_str())) {
        return Err(format!("The card has an unknown key `{key}`."));
    }
    let lines = card.get("lines").and_then(Value::as_array).filter(|l| !l.is_empty()).ok_or("The card needs `lines`, a list with at least one line.")?;
    if lines.len() > LINES_MOST {
        return Err(format!("The card has too many lines; at most {LINES_MOST}."));
    }
    let mut kept = Vec::new();
    for l in lines {
        let (speaker, words) = (text_of(l, "speaker"), text_of(l, "text"));
        if words.is_empty() || words.chars().count() > LINE_MOST {
            return Err(format!("Every line needs its `text`, at most {LINE_MOST} letters."));
        }
        if speaker.chars().count() > 60 {
            return Err("A `speaker` is a name, or \"\" for narration.".into());
        }
        kept.push(json!({ "speaker": speaker, "text": words }));
    }
    let listed = card.get("choices").and_then(Value::as_array).ok_or("The card needs `choices`, a list.")?;
    let mut choices: Vec<String> = listed.iter().filter_map(Value::as_str).map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
    if choices.len() != listed.len() {
        return Err("Every choice is a few words of text.".into());
    }
    let says = |c: &String| c.trim_matches(['(', ')']).eq_ignore_ascii_case("say something");
    if !choices.is_empty() {
        choices.retain(|c| !says(c));
        if !(1..=4).contains(&choices.len()) {
            return Err(format!("Give 2 to 4 choices and then \"{SAY}\"."));
        }
        choices.push(SAY.into());
    }
    let mut out = Map::new();
    out.insert("chapter".into(), json!(card.get("chapter").and_then(Value::as_str).unwrap_or("").trim().chars().take(200).collect::<String>()));
    if let Some(scene) = card.get("scene").and_then(Value::as_str).map(|s| s.trim().replace('\\', "/")).filter(|s| scenes.contains(s)) {
        out.insert("scene".into(), json!(scene));
    }
    out.insert("lines".into(), json!(kept));
    out.insert("choices".into(), json!(choices));
    Ok(out)
}

/// One beat asked for, and once more when its shape is broken; a second broken one is an error and nothing is kept.
pub fn beat_from(ask: &dyn Fn(&str) -> Result<String, String>, words: &str, scenes: &[String]) -> Result<Map<String, Value>, String> {
    let wrong = match card_of(&ask(words)?, scenes) {
        Ok(card) => return Ok(card),
        Err(why) => why,
    };
    let again = format!("{words}\n\nYour last answer could not be read: {wrong} Answer again with the whole beat as that one JSON object, and nothing else.");
    card_of(&ask(&again)?, scenes).map_err(|why| format!("The beat came broken twice, so it was not kept. {why} Try your choice again."))
}

/// The world a run belongs to. Pure.
fn world_of(visit: &str) -> &str {
    visit.rsplit_once('/').map_or("", |(world, _)| world)
}

// ---------- the page's doors ----------

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub visit: String,
    pub beats: i64,
    pub at_ms: i64,
}

#[derive(Debug, Serialize)]
pub struct Played {
    pub visit: String,
    pub card: Value,
}

/// The brain's own runs of one world, the newest first.
#[tauri::command]
pub async fn reality_story_runs(world: String, store: State<'_, SettingsStore>) -> Result<Vec<Run>, String> {
    crate::rooms::need(&store, ROOM)?;
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    crate::cmd_reality::off_main(move || {
        let me = brain::load(&home).brain(crate::cmd_reality::WORKER);
        let runs = crate::cmd_reality::houses(&settings)?.visits(&me.id, ROOM).unwrap_or_default();
        Ok(runs.into_iter().filter(|(v, ..)| world_of(v) == world).map(|(visit, beats, at_ms)| Run { visit, beats, at_ms }).collect())
    })
    .await
}

/// The newest beat of a run, for the stage when it is opened again.
#[tauri::command]
pub async fn reality_story_beat(visit: String, store: State<'_, SettingsStore>) -> Result<Option<Value>, String> {
    crate::rooms::need(&store, ROOM)?;
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    crate::cmd_reality::off_main(move || {
        let me = brain::load(&home).brain(crate::cmd_reality::WORKER);
        Ok(crate::cmd_reality::houses(&settings)?.beats(&me.id, ROOM, &visit)?.pop().and_then(|(_, card)| serde_json::from_str(&card).ok()))
    })
    .await
}

/// The next beat of a run, from the member's choice or words; no `visit` begins a new run at the world's opening.
#[tauri::command]
pub async fn reality_story_play(world: String, visit: Option<String>, words: String, app: AppHandle, store: State<'_, SettingsStore>) -> Result<Played, String> {
    crate::rooms::need(&store, ROOM)?;
    let (home, settings) = (store.folder().to_path_buf(), store.get());
    let own_card = crate::roomturn::own_card(&store);
    crate::cmd_reality::off_main(move || {
        let _one = crate::cmd_brain::Held::take(&PLAYING, "The next beat is being written already.")?;
        let choice = brain::load(&home);
        crate::cmd_reality::may_work(&choice, &settings)?;
        if words.len() > WORDS_MOST {
            return Err("Say it shorter than 4 KB.".into());
        }
        let memory = settings.memory_folder.as_deref().map(PathBuf::from).ok_or("No MemoryCore folder is chosen yet.")?;
        let (place, setting) = crate::story::world_and_setting(&memory, &world).ok_or("That is not one of your worlds.")?;
        if world.chars().count() > WORLD_MOST {
            return Err("That world's folder name is too long for a run of its own.".into());
        }
        if visit.as_deref().is_some_and(|v| world_of(v) != world) {
            return Err("That run is not of this world.".into());
        }
        let (houses, me, names) = (crate::cmd_reality::houses(&settings)?, choice.brain(crate::cmd_reality::WORKER), crate::cmd_brain::names(&settings));
        houses.ensure(&me)?;
        let now = chrono::Local::now();
        let day = now.format("%Y-%m-%d").to_string();
        crate::cmd_brain::yesterdays_page(&home, &settings, &choice, &me, &day);
        let new = visit.is_none();
        let visit = visit.unwrap_or_else(|| format!("{world}/{}", now.format("%Y%m%d-%H%M%S")));
        let beats: Vec<Value> = houses.beats(&me.id, ROOM, &visit)?.iter().filter_map(|(_, card)| serde_json::from_str(card).ok()).collect();
        if beats.is_empty() && !new {
            return Err("That run is not in its house any more. Begin a new one.".into());
        }
        let said = chosen(beats.last(), &words);
        if said.is_empty() && !new {
            return Err("Choose, or say something.".into());
        }
        let scenes: Vec<String> = place.scenes.iter().filter_map(|p| PathBuf::from(p).file_name().map(|n| format!("scenes/{}", n.to_string_lossy()))).collect();
        // of the memory only who the companion is and how it looks, and those only when the member ticked them
        let parts: Vec<_> = crate::cmd_brain::told(&own_card, &settings, &choice).into_iter().filter(|(tag, _)| ["companion", "traits", "look", "mood"].contains(tag)).collect();
        let rules = rules(&names, &parts, &opening_of(&setting), &scenes);
        let asked = if beats.is_empty() {
            "Begin Chapter 1: the world, how the hero arrives, a first intriguing discovery, and the first choices.".to_string()
        } else {
            format!("{}\n\n## {}'s hero now\n{said}\n\nTell what follows, as the next beat.", so_far(&beats, &names.member), names.member)
        };
        let ask = |words: &str| crate::cmd_brain::closed_run(&home, &me, &rules, words);
        let mut card = beat_from(&ask, &asked, &scenes)?;
        let beat = beats.last().and_then(|c| c["beat"].as_i64()).unwrap_or(0) + 1;
        card.insert("beat".into(), json!(beat));
        card.insert("said".into(), json!(said));
        let card = Value::Object(card);
        let at_ms = chrono::Local::now().timestamp_millis();
        houses.put_beat(&me.id, &day, at_ms, ROOM, &visit, beat, &card.to_string())?;
        crate::cmd_brain::log(&houses, &me.id, "story", &format!("told beat {beat} of its own run of {}", place.name));
        let _ = app.emit(crate::cmd_brain::CHANGED_EVENT, ());
        Ok(Played { visit, card })
    })
    .await
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn while_playing(look: impl FnOnce()) {
        let _one = crate::cmd_brain::Held::take(&PLAYING, "busy").unwrap();
        look();
    }
    use std::cell::RefCell;

    const GOOD: &str = r#"{"chapter":"Chapter 1","scene":"scenes/01-gate.png","lines":[{"speaker":"","text":"Mist."},{"speaker":"Mira","text":"Halt!"}],"choices":["Go on","Wait","(Say something)"]}"#;

    fn scenes() -> Vec<String> {
        vec!["scenes/01-gate.png".into()]
    }
    fn names() -> Names {
        Names { companion: "Lyra".into(), member: "Sam".into() }
    }

    #[test]
    fn the_brain_is_told_the_world_and_never_what_the_member_played() {
        let setting = "# Sky Kingdom -- Adventure Setting\n## World\n- islands\n## Key Items\n- SECRET-SWORD\n## Key NPCs\n- **Mira**: guard\n## Enemies Encountered\n- SECRET-WYRM\n## Progress\n- **Current Chapter**: SECRET-9";
        let told = opening_of(setting);
        assert!(told.contains("islands") && told.contains("Mira") && !told.contains("SECRET"), "{told}");
        let r = rules(&names(), &[("look", "a red coat".into())], &told, &scenes());
        assert!(r.contains("You are Lyra") && r.contains("a red coat") && r.contains("scenes/01-gate.png"));
        assert_eq!(opening_of(&"é".repeat(20_000)).chars().count(), SETTING_MOST);
    }

    #[test]
    fn a_whole_card_is_kept_in_the_stages_own_shape() {
        let card = card_of(&format!("```json\n{GOOD}\n```"), &scenes()).unwrap();
        assert_eq!(card["scene"], "scenes/01-gate.png");
        assert_eq!(card["lines"][1], json!({ "speaker": "Mira", "text": "Halt!" }));
        let short = card_of(r#"{"scene":"../../secret.png","lines":[{"text":"x"}],"choices":["Go","Stay"]}"#, &scenes()).unwrap();
        assert!(!short.contains_key("scene"), "only a picture of this world");
        assert_eq!(short["choices"], json!(["Go", "Stay", SAY]), "saying something is always there");
        assert_eq!(card_of(r#"{"lines":[{"text":"The end."}],"choices":[]}"#, &[]).unwrap()["choices"], json!([]));
    }

    #[test]
    fn a_broken_card_is_refused_in_words() {
        for bad in ["", "Once upon a time", "} {", r#"{"lines":[],"choices":[]}"#, r#"{"lines":[{"text":" "}],"choices":[]}"#, r#"{"lines":["x"],"choices":[]}"#, r#"{"lines":[{"text":"x"}]}"#, r#"{"lines":[{"text":"x"}],"choices":["(Say something)"]}"#, r#"{"lines":[{"text":"x"}],"choices":["a","b","c","d","e"]}"#, r#"{"lines":[{"text":"x"}],"choices":["a",2]}"#, r#"{"lines":[{"text":"x"}],"choices":[],"save":"C:/x"}"#] {
            assert!(card_of(bad, &[]).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_broken_beat_is_asked_for_once_more_and_never_a_third_time() {
        let heard = RefCell::new(Vec::new());
        let answers = |list: Vec<&'static str>| {
            let left = RefCell::new(list);
            let heard = &heard;
            move |w: &str| {
                heard.borrow_mut().push(w.to_string());
                Ok(left.borrow_mut().remove(0).to_string())
            }
        };
        assert!(beat_from(&answers(vec!["no", GOOD]), "ASK", &scenes()).is_ok());
        assert!(heard.borrow()[1].starts_with("ASK") && heard.borrow()[1].contains("no JSON object"));
        heard.borrow_mut().clear();
        assert!(beat_from(&answers(vec!["no", "no", GOOD]), "ASK", &scenes()).unwrap_err().contains("not kept"));
        assert_eq!(heard.borrow().len(), 2);
        heard.borrow_mut().clear();
        beat_from(&answers(vec![GOOD]), "ASK", &scenes()).unwrap();
        assert_eq!(heard.borrow().len(), 1);
    }

    #[test]
    fn a_long_run_keeps_its_newest_beats_whole_and_the_older_choices() {
        let beat = |n: i64| json!({ "beat": n, "chapter": "C", "said": format!("choice-{n}"), "lines": [{ "speaker": "Mira", "text": format!("words-{n}.") }], "choices": ["left", "right", SAY] });
        let beats: Vec<Value> = (1..=20).map(beat).collect();
        let told = so_far(&beats, "Sam");
        assert!(told.contains("Mira: \"words-20.\"") && told.contains("words-9.") && !told.contains("words-8."), "{told}");
        assert!(told.contains("(beat 1): Sam chose: choice-1") && told.contains("Sam: choice-20"));
        assert!(!so_far(&beats[..2], "Sam").contains("Earlier"));
        assert_eq!((chosen(beats.last(), "2"), chosen(beats.last(), "9"), chosen(None, "1"), chosen(beats.last(), " I sing ")), ("right".into(), "9".into(), "1".into(), "I sing".into()));
        assert_eq!((world_of("sky-kingdom/20261226-160000"), world_of("odd")), ("sky-kingdom", ""));
    }

    /// The real Codex tells two beats of a made-up world (run by hand: it uses the member's plan).
    #[test]
    #[ignore]
    fn codex_really_tells_a_run() {
        let home = std::env::temp_dir().join(format!("castle-dream-room-{}", std::process::id()));
        let me = brain::Choice::default().brain("codex");
        let setting = "# The Lantern Isles\n## World\n- islands lit by paper lanterns that hold memories\n## Play Settings\n- **Mode**: Duo\n- **Power Level**: OP\n## Characters\n### Hero\n- **Name**: Sam\n- **Class**: Ranger\n### Companion\n- **Name**: Lyra\n- **Class**: Enchanter";
        let r = rules(&names(), &[], &opening_of(setting), &scenes());
        let ask = |w: &str| crate::cmd_brain::closed_run(&home, &me, &r, w);
        let mut first = beat_from(&ask, "Begin Chapter 1: the world, how the hero arrives, a first intriguing discovery, and the first choices.", &scenes()).unwrap();
        first.insert("beat".into(), json!(1));
        let first = Value::Object(first);
        eprintln!("{first:#}");
        let said = chosen(Some(&first), "1");
        let next = beat_from(&ask, &format!("{}\n\n## Sam's hero now\n{said}\n\nTell what follows, as the next beat.", so_far(&[first], "Sam")), &scenes()).unwrap();
        eprintln!("chose {said}\n{:#}", Value::Object(next));
        let _ = std::fs::remove_dir_all(&home);
    }
}
