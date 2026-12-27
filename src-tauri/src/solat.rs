//! HOME's SOLAT widget: the prayer times of one of JAKIM's zones in Malaysia, from JAKIM's own e-solat.
//!
//! Every time and the Hijri date come from JAKIM. Castle never works a prayer time out and asks nobody else: with
//! nothing saved for today it says so and shows no time. The times of the next ninety days are kept on this computer,
//! so the card works offline. Only the zone's code is ever sent.
//!
//! The zones are JAKIM's too: its own list, read once a day, with the list of Dec 27 2026 inside Castle for when it
//! cannot be reached. A code JAKIM answers for but does not list yet can be typed. A code may come to stand for other
//! places (Selangor's nine zones of 2027), so the places are kept with the member's choice and a change is said.

use crate::settings::{Settings, SettingsStore};
use chrono::{DateTime, Datelike, Days, FixedOffset, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const HOME: &str = "https://www.e-solat.gov.my/";
const TIMES: &str = "https://www.e-solat.gov.my/index.php?r=esolatApi/TakwimSolat";
const BUILT_IN: &str = include_str!("../resources/solat-zones.txt");
const ZONES_FILE: &str = "solat-zones.json";
/// How far ahead one reading keeps, and how old it may be before Castle asks again.
const DAYS_AHEAD: u64 = 90;
const FRESH_DAYS: i64 = 7;
/// After JAKIM could not be reached, how long Castle leaves it alone.
const REST: Duration = Duration::from_secs(10 * 60);
const ANSWER_MAX: u64 = 2 * 1024 * 1024;
pub const REMIND: [u8; 6] = [0, 5, 10, 15, 20, 30];
/// The five prayers, in the day's order.
const PRAYERS: [&str; 5] = ["Subuh", "Zohor", "Asar", "Maghrib", "Isyak"];

/// What the member chose for the widget.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SolatSettings {
    /// JAKIM's code ("SGR01"), or "" until one is chosen
    pub zone: String,
    /// the places the code stood for when it was chosen
    pub places: String,
    /// the reminder, in minutes before each prayer; 0 is off
    pub remind_minutes: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub code: String,
    pub state: String,
    pub places: String,
}

/// One day's times, each "HH:MM" in Malaysia.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    /// "2026-12-27"
    pub date: String,
    /// JAKIM's Hijri date, "1448-07-17"
    pub hijri: String,
    pub imsak: String,
    pub subuh: String,
    pub syuruk: String,
    pub zohor: String,
    pub asar: String,
    pub maghrib: String,
    pub isyak: String,
}

impl Day {
    fn prayers(&self) -> [&str; 5] {
        [&self.subuh, &self.zohor, &self.asar, &self.maghrib, &self.isyak]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Kept {
    zone: String,
    saved: DateTime<Utc>,
    days: Vec<Day>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct KeptZones {
    /// the day in Malaysia they were read
    day: String,
    zones: Vec<Zone>,
}

/// What the card shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub zone: String,
    pub state: String,
    pub places: String,
    /// the zone's places are no longer those the member chose
    pub changed: bool,
    pub remind_minutes: u8,
    pub today: String,
    pub day: Option<Day>,
    pub tomorrow: Option<Day>,
    /// why there are no times, or that the saved ones are shown
    pub message: Option<String>,
}

// ---------- reading what JAKIM says (pure) ----------

/// Malaysia's clock: UTC+8 all year.
fn myt() -> FixedOffset {
    FixedOffset::east_opt(8 * 3600).expect("a fixed offset")
}

fn day_in_malaysia(now: DateTime<Utc>) -> NaiveDate {
    now.with_timezone(&myt()).date_naive()
}

/// A code as JAKIM writes them: three letters and two digits.
fn clean_code(text: &str) -> Option<String> {
    let code = text.trim().to_ascii_uppercase();
    let b = code.as_bytes();
    (b.len() == 5 && b[..3].iter().all(u8::is_ascii_uppercase) && b[3..].iter().all(u8::is_ascii_digit)).then_some(code)
}

fn plain(text: &str) -> String {
    let text = text.replace("&amp;", "&").replace("&#039;", "'").replace("&#39;", "'").replace("&quot;", "\"");
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(200).collect()
}

/// The zones in the drop-down of JAKIM's front page: `<optgroup label="Selangor">`, `<option value='SGR01' ...>SGR01 - Gombak, ...`.
fn zones_in(page: &str) -> Vec<Zone> {
    let mut state = String::new();
    let mut found: Vec<Zone> = Vec::new();
    for tag in page.split('<').skip(1) {
        let Some((inside, text)) = tag.split_once('>') else { continue };
        let value = |name: &str| {
            let rest = inside.split_once(name)?.1.trim_start().strip_prefix('=')?.trim_start();
            let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
            rest[1..].split(quote).next()
        };
        if inside.starts_with("optgroup") {
            state = plain(value("label").unwrap_or(""));
        } else if inside.starts_with("option") {
            let Some(code) = value("value").and_then(clean_code) else { continue };
            let text = plain(text);
            let places = text.strip_prefix(code.as_str()).unwrap_or(&text).trim_start_matches([' ', '-']).to_string();
            if !places.is_empty() && !found.iter().any(|z| z.code == code) {
                found.push(Zone { code, state: state.clone(), places });
            }
        }
    }
    found
}

fn built_in() -> Vec<Zone> {
    let zone = |line: &str| {
        let mut parts = line.splitn(3, '|').map(str::to_string);
        Some(Zone { code: parts.next()?, state: parts.next()?, places: parts.next()? })
    };
    BUILT_IN.lines().filter_map(zone).collect()
}

/// The zone of a code; for one JAKIM does not list yet, the state its letters belong to and no places.
fn zone_of(zones: &[Zone], code: &str) -> Zone {
    let state = || zones.iter().find(|z| z.code[..3] == code[..3]).map(|z| z.state.clone()).unwrap_or_default();
    zones.iter().find(|z| z.code == code).cloned().unwrap_or_else(|| Zone { code: code.into(), state: state(), places: String::new() })
}

/// "27-Dis-2026" or "01-Jan-2027"; JAKIM writes the month in Malay or in English.
fn date_in(text: &str) -> Option<NaiveDate> {
    let mut parts = text.split('-');
    let (day, month, year) = (parts.next()?.parse().ok()?, parts.next()?.to_ascii_lowercase(), parts.next()?.parse().ok()?);
    let month = match month.as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" | "mac" => 3,
        "apr" => 4,
        "may" | "mei" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" | "ogo" | "ogos" => 8,
        "sep" => 9,
        "oct" | "okt" => 10,
        "nov" => 11,
        "dec" | "dis" => 12,
        _ => return None,
    };
    NaiveDate::from_ymd_opt(year, month, day)
}

/// The days in JAKIM's answer; none when JAKIM says it has none. One field that is not what it should be and the whole
/// answer is refused: a prayer time is never guessed at.
fn days_in(text: &str) -> Option<Vec<Day>> {
    let answer: Value = serde_json::from_str(text).ok()?;
    match answer["status"].as_str()? {
        "OK!" => {}
        "NO_RECORD!" => return Some(Vec::new()),
        _ => return None,
    }
    let days = answer["prayerTime"].as_array().filter(|d| !d.is_empty())?;
    let time = |day: &Value, name: &str| {
        let text = day[name].as_str()?;
        let time = chrono::NaiveTime::parse_from_str(text, "%H:%M:%S").or_else(|_| chrono::NaiveTime::parse_from_str(text, "%H:%M")).ok()?;
        Some(time.format("%H:%M").to_string())
    };
    days.iter()
        .map(|day| {
            let hijri = day["hijri"].as_str().filter(|h| h.len() == 10 && h.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }))?;
            let read = Day {
                date: date_in(day["date"].as_str()?)?.to_string(),
                hijri: hijri.into(),
                imsak: time(day, "imsak")?,
                subuh: time(day, "fajr")?,
                syuruk: time(day, "syuruk")?,
                zohor: time(day, "dhuhr")?,
                asar: time(day, "asr")?,
                maghrib: time(day, "maghrib")?,
                isyak: time(day, "isha")?,
            };
            let p = read.prayers();
            p.windows(2).all(|w| w[0] < w[1]).then_some(read)
        })
        .collect()
}

/// The prayer to remind of now: its key (once each), its name, its time and the minutes left.
fn due(days: &[&Day], minutes: u8, now: DateTime<Utc>) -> Option<(String, &'static str, String, i64)> {
    let now = now.with_timezone(&myt()).naive_local();
    for day in days {
        for (name, time) in PRAYERS.into_iter().zip(day.prayers()) {
            let at = NaiveDateTime::parse_from_str(&format!("{} {time}", day.date), "%Y-%m-%d %H:%M").ok()?;
            let left = (at - now).num_seconds();
            if left > 0 && left <= i64::from(minutes) * 60 {
                return Some((format!("{}-{name}", day.date), name, time.into(), (left + 59) / 60));
            }
        }
    }
    None
}

// ---------- asking JAKIM, and what is kept ----------

/// What Castle asks: the front page, or one zone's times between two days.
enum Ask<'a> {
    Zones,
    Times(&'a str, NaiveDate, NaiveDate),
}

fn ask_jakim(what: Ask) -> Result<String, String> {
    use std::io::Read;
    let cannot = |_| "JAKIM e-solat could not be reached.".to_string();
    let client = reqwest::blocking::Client::builder().user_agent(concat!("MemoryCoreCastle/", env!("CARGO_PKG_VERSION"))).timeout(Duration::from_secs(20)).build().map_err(cannot)?;
    let request = match what {
        Ask::Zones => client.get(HOME),
        Ask::Times(zone, from, to) => client
            .post(format!("{TIMES}&period=duration&zone={zone}"))
            .header("content-type", "application/x-www-form-urlencoded")
            .body(format!("datestart={from}&dateend={to}")),
    };
    let answer = request.send().and_then(|r| r.error_for_status()).map_err(cannot)?;
    let mut text = Vec::new();
    answer.take(ANSWER_MAX).read_to_end(&mut text).map_err(|_| "JAKIM e-solat could not be reached.".to_string())?;
    Ok(String::from_utf8_lossy(&text).into_owned())
}

/// Written whole beside it first, so a half-written file is never read.
fn keep(file: &Path, what: &impl Serialize) {
    let part = file.with_extension("part");
    let written = serde_json::to_vec(what).ok().and_then(|text| std::fs::write(&part, text).ok());
    if written.is_some() {
        let _ = std::fs::rename(part, file);
    }
}

fn read<T: serde::de::DeserializeOwned>(file: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

/// One zone's times from `today` on, as far as JAKIM gives them. A span over New Year is asked in two parts: JAKIM
/// may have only one of the years, and a new zone begins with one.
fn times(zone: &str, today: NaiveDate, ask: &dyn Fn(Ask) -> Result<String, String>) -> Result<Vec<Day>, String> {
    let end = today + Days::new(DAYS_AHEAD);
    let new_year = NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).filter(|d| *d <= end);
    let parts = match new_year {
        Some(first) => vec![(today, first - Days::new(1)), (first, end)],
        None => vec![(today, end)],
    };
    let mut days = Vec::new();
    for (from, to) in parts {
        // one part that cannot be read and nothing new is kept: the saved times are better than half of the new ones
        days.extend(days_in(&ask(Ask::Times(zone, from, to))?).ok_or("JAKIM e-solat sent something Castle could not read.")?);
    }
    if days.is_empty() { Err(format!("JAKIM has no prayer times for {zone}.")) } else { Ok(days) }
}

/// The list last kept, or Castle's own copy, and the day it was kept.
fn known(folder: &Path) -> (Vec<Zone>, String) {
    let kept: Option<KeptZones> = read(&folder.join(ZONES_FILE));
    match kept.filter(|k| !k.zones.is_empty() && k.zones.iter().all(|z| clean_code(&z.code).as_ref() == Some(&z.code))) {
        Some(k) => (k.zones, k.day),
        None => (built_in(), String::new()),
    }
}

/// The zones to choose from: JAKIM's list, read once a day, else the last one kept, else Castle's own copy.
fn zones(folder: &Path, today: NaiveDate, ask: &dyn Fn(Ask) -> Result<String, String>) -> Vec<Zone> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|p| p.into_inner());
    let (known, day) = known(folder);
    if day == today.to_string() {
        return known;
    }
    let read = ask(Ask::Zones).map(|page| zones_in(&page)).unwrap_or_default();
    // half a page, or a page made new: the list Castle knows is better than a few of its zones
    let zones = if read.len() * 2 > known.len() { read } else { known };
    // kept for today either way, so a site that is down is not asked at every look
    keep(&folder.join(ZONES_FILE), &KeptZones { day: today.to_string(), zones: zones.clone() });
    zones
}

fn kept_times(folder: &Path, zone: &str) -> Option<Kept> {
    read(&folder.join(format!("solat-{zone}.json"))).filter(|k: &Kept| k.zone == zone)
}

/// Asks JAKIM when what is kept is a week old, once a day while it has nothing for today, and when the member asks
/// (`force`). Says why when it could not.
fn refresh(folder: &Path, zone: &str, now: DateTime<Utc>, force: bool, ask: &dyn Fn(Ask) -> Result<String, String>) -> Option<String> {
    static FAILED: Mutex<Option<(String, Instant, String)>> = Mutex::new(None);
    let mut failed = FAILED.lock().unwrap_or_else(|p| p.into_inner());
    let today = day_in_malaysia(now);
    if !force {
        let fresh = |k: &Kept| (0..FRESH_DAYS).contains(&(now - k.saved).num_days()) && (day_in_malaysia(k.saved) == today || k.days.iter().any(|d| d.date == today.to_string()));
        if kept_times(folder, zone).as_ref().is_some_and(fresh) {
            return None;
        }
        if let Some((_, _, why)) = failed.as_ref().filter(|(z, at, _)| z == zone && at.elapsed() < REST) {
            return Some(why.clone());
        }
    }
    match times(zone, today, ask) {
        Ok(days) => {
            *failed = None;
            keep(&folder.join(format!("solat-{zone}.json")), &Kept { zone: zone.into(), saved: now, days });
            None
        }
        Err(why) => {
            *failed = Some((zone.into(), Instant::now(), why.clone()));
            Some(why)
        }
    }
}

/// What the card shows, from what is kept alone. `problem` is why JAKIM could not be asked just now.
fn view(folder: &Path, chosen: &SolatSettings, now: DateTime<Utc>, problem: Option<String>) -> View {
    let today = day_in_malaysia(now);
    let zone = zone_of(&known(folder).0, &chosen.zone);
    let kept = kept_times(folder, &zone.code);
    let has = |day: NaiveDate| kept.as_ref().and_then(|k| k.days.iter().find(|d| d.date == day.to_string()).cloned());
    let day = has(today);
    // the watch asks again after a week: a day past that, it could not
    let old = kept.as_ref().is_some_and(|k| (now - k.saved).num_days() > FRESH_DAYS);
    let message = match (&day, problem) {
        (Some(_), None) if !old => None,
        (Some(_), _) => Some("Saved times: JAKIM could not be reached.".to_string()),
        (None, problem) => Some(match kept.as_ref().and_then(|k| k.days.iter().map(|d| &d.date).filter(|d| **d > today.to_string()).min()) {
            Some(first) => format!("JAKIM gives times for {} from {first}.", zone.code),
            None => format!("{} Castle never works a prayer time out itself.", problem.unwrap_or_else(|| "No times are saved for today.".into())),
        }),
    };
    View {
        changed: !chosen.places.is_empty() && !zone.places.is_empty() && zone.places != chosen.places,
        zone: zone.code,
        state: zone.state,
        places: zone.places,
        remind_minutes: chosen.remind_minutes,
        today: today.to_string(),
        tomorrow: has(today + Days::new(1)),
        day,
        message,
    }
}

/// The member's choice, once a zone is chosen. The code names a file and goes to JAKIM: one that is not a code is no zone.
fn chosen(settings: &Settings) -> Option<SolatSettings> {
    let zone = clean_code(&settings.solat.zone)?;
    Some(SolatSettings { zone, ..settings.solat.clone() })
}

/// The card's look. Times kept for today are shown at once (`start` renews them); JAKIM is waited for only without them.
fn look(store: &SettingsStore, force: bool) -> Option<View> {
    let (folder, chosen, now) = (store.folder(), chosen(&store.get())?, Utc::now());
    let kept = view(&folder, &chosen, now, None);
    if kept.day.is_some() && !force {
        return Some(kept);
    }
    let problem = refresh(&folder, &chosen.zone, now, force, &ask_jakim);
    Some(view(&folder, &chosen, now, problem))
}

/// The card's times, or None until a zone is chosen.
#[tauri::command]
pub async fn solat_read(app: AppHandle, force: bool) -> Result<Option<View>, String> {
    tauri::async_runtime::spawn_blocking(move || look(&app.state::<SettingsStore>(), force)).await.map_err(|_| "The prayer times stopped before they were read.".to_string())
}

/// The zones to choose from.
#[tauri::command]
pub async fn solat_zones(app: AppHandle) -> Result<Vec<Zone>, String> {
    tauri::async_runtime::spawn_blocking(move || zones(&app.state::<SettingsStore>().folder(), day_in_malaysia(Utc::now()), &ask_jakim)).await.map_err(|_| "The zones could not be read.".to_string())
}

/// Chooses a zone (a new one JAKIM does not list is asked for first) and the reminder. The Settings page never overwrites them.
#[tauri::command]
pub async fn solat_save(app: AppHandle, zone: String, remind_minutes: u8) -> Result<Option<View>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<SettingsStore>();
        let code = clean_code(&zone).ok_or("A zone is three letters and two digits, like SGR01.")?;
        let zones = known(&store.folder()).0;
        if store.get().solat.zone != code && !zones.iter().any(|z| z.code == code) {
            times(&code, day_in_malaysia(Utc::now()), &ask_jakim)?;
        }
        let mut next = store.get();
        next.solat = SolatSettings { places: zone_of(&zones, &code).places, zone: code, remind_minutes: if REMIND.contains(&remind_minutes) { remind_minutes } else { 0 } };
        crate::settings::save(&store.path, &next).map_err(|_| "The zone could not be saved.".to_string())?;
        *store.current.lock().unwrap() = next;
        Ok(look(&store, false))
    })
    .await
    .map_err(|_| "The zone could not be saved.".to_string())?
}

/// The zone and the reminder count only while the card is on HOME: that is where they are switched off.
fn on_home(settings: &Settings) -> Option<SolatSettings> {
    chosen(settings).filter(|_| settings.widgets_on.iter().any(|w| w == "solat"))
}

/// While the card is on HOME: the zones and the times renewed when they are due, and the reminder before each prayer, once
/// each, on Castle's own notifications.
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut said = String::new();
        loop {
            std::thread::sleep(Duration::from_secs(20));
            let store = app.state::<SettingsStore>();
            let Some(chosen) = on_home(&store.get()) else { continue };
            let (folder, now) = (store.folder(), Utc::now());
            // the reminder first: a slow JAKIM never holds it up
            let shown = view(&folder, &chosen, now, None);
            let days: Vec<&Day> = [&shown.day, &shown.tomorrow].into_iter().flatten().collect();
            if let Some((key, name, time, left)) = due(&days, chosen.remind_minutes, now).filter(|(key, ..)| *key != said) {
                said = key;
                crate::alerts::fire_anywhere(&app, "solat", &format!("{name} at {time}"), &format!("In {left} {}. {} · JAKIM e-solat", if left == 1 { "minute" } else { "minutes" }, shown.zone));
            }
            zones(&folder, day_in_malaysia(now), &ask_jakim);
            refresh(&folder, &chosen.zone, now, false, &ask_jakim);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::RefCell;

    fn at(text: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(text).unwrap().with_timezone(&Utc)
    }

    /// JAKIM's answer for every day from `from` to `to`.
    fn answer(from: NaiveDate, to: NaiveDate) -> String {
        const MONTHS: [&str; 12] = ["Jan", "Feb", "Mac", "Apr", "Mei", "Jun", "Jul", "Ogos", "Sep", "Okt", "Nov", "Dis"];
        let days: Vec<Value> = from
            .iter_days()
            .take_while(|d| *d <= to)
            .map(|d| json!({ "hijri": "1448-07-17", "date": format!("{:02}-{}-{}", d.day(), MONTHS[d.month0() as usize], d.year()), "day": "Sunday", "imsak": "05:54:00", "fajr": "06:04:00", "syuruk": "07:14:00", "dhuha": "07:39:00", "dhuhr": "13:17:00", "asr": "16:40:00", "maghrib": "19:14:00", "isha": "20:29:00" }))
            .collect();
        json!({ "prayerTime": days, "status": "OK!" }).to_string()
    }

    const NONE: &str = r#"{"prayerTime":{"data":["No data available for the current request"]},"status":"NO_RECORD!"}"#;

    /// A refresh and then the card, as they come after each other in Castle.
    fn seen(folder: &Path, chosen: &SolatSettings, now: DateTime<Utc>, force: bool, ask: &dyn Fn(Ask) -> Result<String, String>) -> View {
        let problem = refresh(folder, &chosen.zone, now, force, ask);
        view(folder, chosen, now, problem)
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("castle-solat-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn chose(zone: &str, places: &str) -> SolatSettings {
        SolatSettings { zone: zone.into(), places: places.into(), remind_minutes: 0 }
    }

    #[test]
    fn the_zones_are_read_from_jakims_own_list() {
        let page = r#"<select><option selected>Tukar Zon..</option><optgroup label="Selangor"><option value='SGR01' data-parent='10' class='hs'>SGR01 - Gombak, Petaling &amp; S.Alam </option>
            <option value='SGR02'>SGR02 - Kuala Selangor</option></optgroup><optgroup label="Wilayah Persekutuan"><option value='WLY01'>WLY01 - Kuala Lumpur</option><option value='x'>x</option></optgroup>"#;
        let zones = zones_in(page);
        assert_eq!(zones.iter().map(|z| (z.code.as_str(), z.state.as_str(), z.places.as_str())).collect::<Vec<_>>(), [("SGR01", "Selangor", "Gombak, Petaling & S.Alam"), ("SGR02", "Selangor", "Kuala Selangor"), ("WLY01", "Wilayah Persekutuan", "Kuala Lumpur")]);
        assert!(zones_in("<html>down for maintenance</html>").is_empty());
        let own = built_in();
        assert!(own.len() >= 59 && own.iter().all(|z| clean_code(&z.code).as_ref() == Some(&z.code) && !z.state.is_empty() && !z.places.is_empty()));
    }

    #[test]
    fn a_new_list_is_taken_and_a_broken_one_is_not() {
        let folder = temp("zones");
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        let asked = RefCell::new(0);
        let down = |_: Ask| {
            *asked.borrow_mut() += 1;
            Err("down".to_string())
        };
        assert_eq!(zones(&folder, day(27), &down), built_in(), "Castle's own copy when JAKIM is away");
        zones(&folder, day(27), &down);
        assert_eq!(*asked.borrow(), 1, "once a day");
        let few = |_: Ask| Ok("<option value='SGR01'>SGR01 - Petaling</option>".to_string());
        assert_eq!(zones(&folder, day(28), &few), built_in(), "one zone is not the list");
        let page: String = built_in().iter().map(|z| format!("<option value='{0}'>{0} - {1}</option>", z.code, if z.code == "SGR01" { "Gombak" } else { &z.places })).chain(["<option value='SGR09'>SGR09 - Sabak Bernam</option>".to_string()]).collect();
        let new = zones(&folder, day(29), &|_| Ok(page.clone()));
        assert_eq!((zone_of(&new, "SGR01").places.as_str(), zone_of(&new, "SGR09").places.as_str()), ("Gombak", "Sabak Bernam"));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn an_answer_is_read_whole_or_refused() {
        let from = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
        let days = days_in(&answer(from, from + Days::new(2))).unwrap();
        assert_eq!(days.iter().map(|d| d.date.as_str()).collect::<Vec<_>>(), ["2026-12-30", "2026-12-31", "2027-01-01"]);
        assert_eq!((days[0].subuh.as_str(), days[0].isyak.as_str(), days[0].hijri.as_str()), ("06:04", "20:29", "1448-07-17"));
        let good = answer(from, from);
        for (what, broken) in [
            ("another status", good.replace("OK!", "ERROR!")),
            ("not a time", good.replace("13:17:00", "25:17:00")),
            ("a prayer out of its order", good.replace("13:17:00", "03:17:00")),
            ("a missing prayer", good.replace("\"isha\"", "\"other\"")),
            ("not a date", good.replace("30-Dis-2026", "31-Feb-2026")),
            ("a page", "<pre>Error 500</pre>".into()),
        ] {
            assert!(days_in(&broken).is_none(), "{what}");
        }
        assert_eq!(days_in(NONE), Some(Vec::new()), "JAKIM has none for those days");
    }

    #[test]
    fn the_times_are_kept_and_shown_offline_never_made_up() {
        let folder = temp("offline");
        let spans = RefCell::new(Vec::new());
        let jakim = |what: Ask| match what {
            Ask::Zones => Err("down".to_string()),
            Ask::Times(_, from, to) => {
                spans.borrow_mut().push((from.to_string(), to.to_string()));
                Ok(answer(from, to))
            }
        };
        let down = |_: Ask| Err("JAKIM e-solat could not be reached.".to_string());
        let zone = chose("KTN01", "");
        // two in the morning in Malaysia is still the day before in UTC
        let now = at("2026-12-26T18:00:00Z");
        let first = seen(&folder, &zone, now, false, &jakim);
        assert_eq!((first.today.as_str(), first.message, first.state.as_str()), ("2026-12-27", None, "Kelantan"));
        assert_eq!(*spans.borrow(), [("2026-12-27".to_string(), "2026-12-31".to_string()), ("2027-01-01".into(), "2027-03-27".into())], "asked in two parts over New Year");
        seen(&folder, &zone, now + chrono::Duration::days(3), false, &jakim);
        assert_eq!(spans.borrow().len(), 2, "kept, not asked again");
        let later = seen(&folder, &zone, now + chrono::Duration::days(8), false, &down);
        assert_eq!(later.day.unwrap().date, "2027-01-04");
        assert!(later.message.unwrap().starts_with("Saved times"));
        assert_eq!(view(&folder, &zone, now + chrono::Duration::days(7), None).message, None);
        assert!(view(&folder, &zone, now + chrono::Duration::days(8), None).message.is_some(), "old times say so without asking");
        // one year answered, the other a broken page: nothing that was saved is lost
        let half = |what: Ask| match what {
            Ask::Times(_, from, to) if from.year() == 2027 => Ok(answer(from, to)),
            _ => Ok("<pre>Error 500</pre>".to_string()),
        };
        assert_eq!(seen(&folder, &zone, now + chrono::Duration::days(1), true, &half).day.unwrap().date, "2026-12-28");
        let gone = seen(&folder, &zone, now + chrono::Duration::days(200), true, &down);
        assert_eq!((gone.day, gone.tomorrow), (None, None));
        assert!(gone.message.unwrap().contains("never works a prayer time out"));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_zone_that_begins_later_or_changed_its_places_says_so() {
        let folder = temp("changed");
        let jakim = |what: Ask| match what {
            Ask::Zones => Err("down".to_string()),
            Ask::Times(_, from, _) if from.year() == 2026 => Ok(NONE.to_string()),
            Ask::Times(_, from, to) => Ok(answer(from, to)),
        };
        let now = at("2026-12-27T04:00:00Z");
        let new = seen(&folder, &chose("SGR07", ""), now, false, &jakim);
        assert_eq!((new.day, new.state.as_str(), new.places.as_str(), new.changed), (None, "Selangor", "", false));
        assert_eq!(new.message.unwrap(), "JAKIM gives times for SGR07 from 2027-01-01.");
        let places = zone_of(&built_in(), "SGR01").places;
        let begun = seen(&folder, &chose("SGR07", ""), at("2026-12-31T17:00:00Z"), false, &|_| Err("down".to_string()));
        assert_eq!((begun.day.unwrap().date.as_str(), begun.message), ("2027-01-01", None), "its first day comes without asking again");
        assert!(!seen(&folder, &chose("SGR01", &places), now, false, &jakim).changed);
        assert!(seen(&folder, &chose("SGR01", "Petaling"), now, false, &jakim).changed);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    #[ignore = "asks JAKIM"]
    fn jakim_answers() {
        let folder = temp("live");
        let zones = zones(&folder, day_in_malaysia(Utc::now()), &ask_jakim);
        assert!(zones.len() >= 40);
        for code in ["SGR01", "WLY01", "SGR07"] {
            let v = seen(&folder, &chose(code, ""), Utc::now(), true, &ask_jakim);
            println!("{}", serde_json::to_string(&v).unwrap());
            assert!(v.day.is_some() || v.message.is_some());
        }
        assert!(folder.join("solat-SGR01.json").exists() && folder.join(ZONES_FILE).exists());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_reminder_is_due_in_the_minutes_before_a_prayer() {
        let day = days_in(&answer(NaiveDate::from_ymd_opt(2026, 12, 27).unwrap(), NaiveDate::from_ymd_opt(2026, 12, 27).unwrap())).unwrap().remove(0);
        let at_myt = |time: &str| at(&format!("2026-12-27T{time}+08:00"));
        let (key, name, time, left) = due(&[&day], 10, at_myt("13:07:30")).unwrap();
        assert_eq!((key.as_str(), name, time.as_str(), left), ("2026-12-27-Zohor", "Zohor", "13:17", 10));
        assert_eq!(due(&[&day], 10, at_myt("13:06:59")), None, "not yet");
        assert_eq!(due(&[&day], 10, at_myt("13:17:00")), None, "its time has come");
        assert_eq!(due(&[&day], 0, at_myt("13:16:00")), None, "off");
    }

    #[test]
    fn only_a_card_on_home_with_a_real_zone_is_watched() {
        let mut s = Settings { widgets_on: vec!["solat".into()], solat: SolatSettings { zone: "WLY01".into(), places: String::new(), remind_minutes: 10 }, ..Settings::default() };
        assert_eq!(on_home(&s).as_ref(), Some(&s.solat));
        s.solat.zone = "../../x".into();
        assert_eq!(on_home(&s), None);
        s.solat.zone = "WLY01".into();
        s.widgets_on.clear();
        assert_eq!(on_home(&s), None);
        let folder = temp("damaged");
        std::fs::write(folder.join(ZONES_FILE), r#"{"day":"2026-12-27","zones":[{"code":"x","state":"","places":""}]}"#).unwrap();
        assert_eq!(known(&folder).0, built_in(), "a damaged list is not used");
        let _ = std::fs::remove_dir_all(folder);
        for bad in ["", "SGR1", "SGR012", "12345", "SG/01", "SGR0&"] {
            assert_eq!(clean_code(bad), None, "{bad}");
        }
        assert_eq!(clean_code(" sgr01 ").as_deref(), Some("SGR01"));
    }
}
