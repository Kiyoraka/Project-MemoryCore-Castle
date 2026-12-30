//! Which rooms this Castle opens. A client edition (edition.rs) opens only the ones the Portfolio
//! lists for its signed-in account. The public Castle (his word at the Portfolio's desk, Dec 4 2026:
//! types open rooms, "everything ticket at first") opens Castle's own rooms by the member's list -
//! the card's `features` when signed in, the Traveller's list (`/api/public/castle/types`) when not -
//! and every room no list governs (a pack's). With no list read yet, everything is open.
//!
//! The edition's account: `/api/member/me` says `edition` (the account's edition, or null) and `features` (the
//! room ids it may open); the last good answer is kept in Castle's settings folder
//! (`entitlement.json`) so the edition still opens offline, for GRACE_SECS after the last check.
//! HOME is always open. The public Castle never asks: every room stays as the member set it.
//!
//! This only hides rooms; the real lock is the Portfolio refusing an account the data or service
//! of a room it does not have (403 ROOM_NOT_IN_EDITION). Castle's code is public.

use crate::answer::{self, Within};
use crate::edition::Edition;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::RwLock;

/// Trying an edition before it is built (his word, Dec 5 2026: "I need to test the izwan so when i gate
/// to him, it has no problem"): `CASTLE_EDITION_PREVIEW=theme,library,...` in a developer build.
pub const PREVIEW_VAR: &str = "CASTLE_EDITION_PREVIEW";

/// The answer a try stands in for: the listed features, as if the edition's own account had just
/// signed in - only in a developer build of an edition; a release build or the public Castle never. Pure.
pub fn preview(debug: bool, value: Option<&str>, edition: &Edition, now: u64) -> Option<Entitlement> {
    if !debug || edition.is_public() {
        return None;
    }
    let features: Vec<String> = value?.split(',').map(|f| f.trim().to_lowercase()).filter(|f| !f.is_empty()).collect();
    Some(Entitlement { edition: Some(edition.slug.to_string()), features, checked: now, traveller: false })
}

/// Rooms an edition always opens, whatever the account's list says.
pub const ALWAYS: [&str; 1] = ["home"];
/// Rooms the public Castle opens for every member type, whatever the Portfolio's list for that type says:
/// COMMAND runs the companion on the member's own computers, so no type is kept out of it. A client
/// edition still opens it only when its account holds it.
pub const OPEN_TO_EVERYONE: [&str; 1] = ["command"];
/// How long the last good answer opens the edition without a new check: seven days.
pub const GRACE_SECS: u64 = 7 * 24 * 3600;
pub const FILE_NAME: &str = "entitlement.json";

/// The last good answer from the Portfolio.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Entitlement {
    pub edition: Option<String>,
    pub features: Vec<String>,
    /// seconds since 1970
    pub checked: u64,
    /// the Traveller's list (signed out), not a card's
    #[serde(default)]
    pub traveller: bool,
}

/// The rooms the Portfolio governs: Castle's own (HOME, settings.rs ROOMS and the window tiles).
/// A pack's room, or any other id, is never on its lists and stays open.
pub fn governed(room: &str) -> bool {
    room == "home" || crate::settings::ROOMS.contains(&room) || crate::settings::WINDOW_TILES.contains(&room)
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------- pure ----------

/// Whether a room is open. HOME always. The public Castle: a room no list governs, or no list read
/// yet, is open; else the kept list (the card's or the Traveller's) names it - the last list holds
/// offline. An edition: a room the account's own edition lists, while the answer is younger than
/// GRACE_SECS. Pure, tested.
pub fn open_for(answer: Option<&Entitlement>, edition: &Edition, room: &str, now: u64) -> bool {
    if ALWAYS.contains(&room) {
        return true;
    }
    if edition.is_public() {
        return !governed(room) || OPEN_TO_EVERYONE.contains(&room) || answer.is_none_or(|a| a.features.iter().any(|f| f == room));
    }
    let Some(a) = answer else { return false };
    a.edition.as_deref() == Some(edition.slug) && now.saturating_sub(a.checked) <= GRACE_SECS && a.features.iter().any(|f| f == room)
}

/// What a fresh answer means for this edition: keep it (the account is this edition's), or why
/// not. Pure, tested.
/// The rooms an edition with its own database opens once its person signs in (its company features, a special edition's build only): the whole
/// Castle - every core room and window tile - with the COMPANY room's dashboard by their role.
pub fn database_rooms() -> Vec<String> {
    std::iter::once(&"company")
        .chain(crate::settings::ROOMS.iter())
        .chain(crate::settings::WINDOW_TILES.iter())
        .filter(|r| crate::edition::ships_room(r))
        .map(|r| r.to_string())
        .collect()
}

pub fn judge(edition: &Edition, account_edition: Option<&str>) -> Result<(), String> {
    match account_edition {
        Some(slug) if slug == edition.slug => Ok(()),
        Some(_) => Err("This account belongs to another edition.".into()),
        None => Err(format!("This account is not part of {}.", edition.product_name)),
    }
}

// ---------- the kept answer ----------

static KEPT: RwLock<Option<Option<Entitlement>>> = RwLock::new(None);

fn file() -> Option<PathBuf> {
    crate::settings::disk_folder().map(|folder| folder.join(FILE_NAME))
}

/// The last good answer (read from disk once, then from memory).
pub fn kept() -> Option<Entitlement> {
    // the test build never reads the member's own list from their settings folder
    if cfg!(test) {
        return None;
    }
    // trying an edition (scripts/edition-try.mjs): a developer build opens it with the listed features
    if let Some(tried) = preview(cfg!(debug_assertions), std::env::var(PREVIEW_VAR).ok().as_deref(), crate::edition::current(), now()) {
        return Some(tried);
    }
    if let Some(known) = KEPT.read().ok().and_then(|k| k.clone()) {
        return known;
    }
    let read = file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str::<Entitlement>(&t).ok());
    if let Ok(mut k) = KEPT.write() {
        *k = Some(read.clone());
    }
    read
}

/// Keeps a fresh good answer.
pub fn remember(edition: Option<String>, features: Vec<String>, traveller: bool) {
    let answer = Entitlement { edition, features, checked: now(), traveller };
    if let Some(f) = file() {
        let _ = std::fs::write(f, serde_json::to_string(&answer).unwrap_or_default());
    }
    if let Ok(mut k) = KEPT.write() {
        *k = Some(Some(answer));
    }
}

/// Forgets the answer (signed out, run out, or the account is not this edition's).
pub fn forget() {
    if let Some(f) = file() {
        let _ = std::fs::remove_file(f);
    }
    if let Ok(mut k) = KEPT.write() {
        *k = Some(None);
    }
}

/// Whether this build opens a room now.
pub fn allowed(room: &str) -> bool {
    open_for(kept().as_ref(), crate::edition::current(), room, now())
}

/// The rooms the Traveller opens, from the Portfolio's public door (`{ traveller: [...] }`); None
/// when it cannot be read. Pure in shape, tested through `traveller_rooms`.
pub fn traveller_rooms(body: &str) -> Option<Vec<String>> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let list = v.get("traveller")?.as_array()?;
    Some(list.iter().filter_map(|r| r.as_str()).map(|r| r.trim().to_lowercase()).filter(|r| !r.is_empty()).collect())
}

fn read_traveller() -> Option<Vec<String>> {
    let http = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(15)).build().ok()?;
    let answer = http.get(format!("{}/api/public/castle/types", crate::signin::portfolio())).send().ok()?;
    if !answer.status().is_success() {
        return None;
    }
    traveller_rooms(&answer.text_within(answer::JSON, std::time::Duration::from_secs(15)).ok()?)
}

/// What a fresh status means for the public Castle's list. Pure, tested.
#[derive(Debug, PartialEq)]
pub enum PublicTake {
    /// keep this card's rooms
    Card(Vec<String>),
    /// signed out (or a card that is not active): read the Traveller's list
    Traveller,
    /// an older Portfolio with no list: everything open
    Forget,
    /// the Portfolio could not be read: the last list holds
    Keep,
}

pub fn public_take(status: &crate::signin::MemberStatus) -> PublicTake {
    if !status.signed_in || status.expired || status.card == "inactive" {
        return PublicTake::Traveller;
    }
    if status.problem.is_some() || status.card != "active" {
        return PublicTake::Keep;
    }
    match &status.features {
        Some(rooms) => PublicTake::Card(rooms.clone()),
        None => PublicTake::Forget,
    }
}

/// A fresh `/me` read: keep its answer or forget the old one. A read that could not reach the
/// Portfolio changes nothing (the last list holds; an edition's grace keeps it open).
pub fn take(status: &crate::signin::MemberStatus) {
    let edition = crate::edition::current();
    if edition.is_public() {
        match public_take(status) {
            PublicTake::Card(rooms) => remember(None, rooms, false),
            PublicTake::Traveller => {
                if let Some(rooms) = read_traveller() {
                    remember(None, rooms, true);
                }
            }
            PublicTake::Forget => forget(),
            PublicTake::Keep => {}
        }
        return;
    }
    if !status.signed_in || status.expired || status.card == "inactive" {
        forget();
        return;
    }
    if status.problem.is_some() || status.card != "active" {
        return;
    }
    match judge(edition, status.edition.as_deref()) {
        Ok(()) => remember(status.edition.clone(), status.features.clone().unwrap_or_default(), false),
        Err(_) => forget(),
    }
}

/// What the page needs: whether this build has a gate, whether it is open, and its rooms.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EntitlementView {
    pub gate: bool,
    pub open: bool,
    /// the rooms open beside HOME (None in the public Castle: every room as the member set it)
    pub rooms: Option<Vec<String>>,
    /// why the gate stays shut, when it is
    pub problem: Option<String>,
    /// the public Castle: Castle's own rooms this member's list leaves out (the page hides them)
    pub closed: Vec<String>,
    /// the public Castle: whose list it is - "traveller", "card", or None (no list yet)
    pub list: Option<String>,
}

/// Castle's own rooms the list leaves out. Pure, tested.
pub fn closed_for(answer: Option<&Entitlement>, edition: &Edition, now: u64) -> Vec<String> {
    std::iter::once("home")
        .chain(crate::settings::ROOMS.iter().copied())
        .chain(crate::settings::WINDOW_TILES.iter().copied())
        .filter(|room| !open_for(answer, edition, room, now))
        .map(str::to_string)
        .collect()
}

/// The view from a fresh status (or none: from what is kept). Pure in shape, tested through open_for.
pub fn view(edition: &Edition, answer: Option<&Entitlement>, status: Option<&crate::signin::MemberStatus>, now: u64) -> EntitlementView {
    if edition.is_public() {
        let list = answer.map(|a| if a.traveller { "traveller" } else { "card" }.to_string());
        return EntitlementView { gate: false, open: true, rooms: None, problem: None, closed: closed_for(answer, edition, now), list };
    }
    let fresh = answer.filter(|a| a.edition.as_deref() == Some(edition.slug) && now.saturating_sub(a.checked) <= GRACE_SECS);
    let problem = status.and_then(|s| {
        if !s.signed_in {
            None
        } else if s.card == "inactive" {
            Some("Your Library card is not active.".to_string())
        } else if s.problem.is_none() && s.card == "active" {
            judge(edition, s.edition.as_deref()).err()
        } else {
            None
        }
    });
    match fresh {
        Some(a) if problem.is_none() => EntitlementView { gate: true, open: true, rooms: Some(a.features.clone()), problem: None, closed: Vec::new(), list: None },
        _ => EntitlementView { gate: true, open: false, rooms: None, problem: problem.or_else(|| answer.map(|_| "Sign in again to open your rooms.".to_string())), closed: Vec::new(), list: None },
    }
}

/// The rooms' answer now: reads the member's status afresh (which keeps its list) and says it.
#[tauri::command]
pub async fn entitlement_now() -> EntitlementView {
    tauri::async_runtime::spawn_blocking(|| {
        let edition = crate::edition::current();
        // an edition with its own database asks that database, never the Portfolio, about its people
        if edition.db.is_some() {
            // the company features (private, a special edition's build only) check the kept login again
            #[cfg(feature = "company")]
            if let Some(folder) = crate::settings::disk_folder() {
                crate::company::recheck(&folder);
            }
            return view(edition, kept().as_ref(), None, now());
        }
        let status = crate::signin::member_status_now();
        view(edition, kept().as_ref(), Some(&status), now())
    })
    .await
    .unwrap_or(EntitlementView { gate: true, open: false, rooms: None, problem: Some("The gate could not be read.".into()), closed: Vec::new(), list: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edition::PUBLIC;
    use crate::signin::MemberStatus;

    const IZWAN: Edition = Edition {
        slug: "izwan",
        product_name: "MemoryCore Castle Izwan",
        identifier: "com.memorycore.castle.izwan",
        scheme: "memorycore-castle-izwan",
        feed: None,
        colours: None,
        db: None,
    };

    fn answer(edition: &str, features: &[&str], checked: u64) -> Entitlement {
        Entitlement { edition: Some(edition.into()), features: features.iter().map(|f| f.to_string()).collect(), checked, traveller: false }
    }

    fn list(features: &[&str], traveller: bool) -> Entitlement {
        Entitlement { edition: None, features: features.iter().map(|f| f.to_string()).collect(), checked: 0, traveller }
    }

    #[test]
    fn the_public_castle_opens_castles_own_rooms_by_the_members_list() {
        let card = list(&["home", "chat", "library"], false);
        assert!(open_for(Some(&card), &PUBLIC, "chat", 0));
        assert!(!open_for(Some(&card), &PUBLIC, "market", 0), "a room he unticked for this type");
        assert!(open_for(Some(&card), &PUBLIC, "home", 0), "HOME always");
        assert!(open_for(Some(&card), &PUBLIC, "pack-tide", 0), "a pack's room is on no list and stays open");
        assert!(!open_for(Some(&card), &PUBLIC, "browser", 0), "the window tiles are governed too");
        // the last list holds offline, however old
        assert!(open_for(Some(&card), &PUBLIC, "chat", u64::MAX / 2));
        let closed = closed_for(Some(&card), &PUBLIC, 0);
        assert!(closed.contains(&"market".to_string()) && !closed.contains(&"chat".to_string()) && !closed.contains(&"home".to_string()));
        let v = view(&PUBLIC, Some(&card), None, 0);
        assert_eq!((v.gate, v.open, v.list.as_deref()), (false, true, Some("card")));
        assert_eq!(view(&PUBLIC, Some(&list(&["home"], true)), None, 0).list.as_deref(), Some("traveller"));
        assert!(closed_for(None, &PUBLIC, 0).is_empty(), "no list yet: nothing closed");
    }

    #[test]
    fn command_is_open_to_every_type_in_the_public_castle_but_not_in_an_edition_that_lacks_it() {
        // a traveller's list and a card's list that both leave COMMAND out
        for traveller in [true, false] {
            let without = list(&["home", "chat"], traveller);
            assert!(open_for(Some(&without), &PUBLIC, "command", 0));
            assert!(!closed_for(Some(&without), &PUBLIC, 0).contains(&"command".to_string()));
        }
        let a = Entitlement { edition: Some(IZWAN.slug.to_string()), features: vec!["chat".into()], checked: 1_000, traveller: false };
        assert!(!open_for(Some(&a), &IZWAN, "command", 1_000), "an edition opens only what its account holds");
    }

    #[test]
    fn a_fresh_read_keeps_the_card_the_traveller_or_the_last_list() {
        let card = MemberStatus { signed_in: true, card: "active".into(), features: Some(vec!["chat".into()]), ..MemberStatus::default() };
        assert_eq!(public_take(&card), PublicTake::Card(vec!["chat".into()]));
        assert_eq!(public_take(&MemberStatus::default()), PublicTake::Traveller, "signed out");
        assert_eq!(public_take(&MemberStatus { card: "inactive".into(), ..card.clone() }), PublicTake::Traveller);
        assert_eq!(public_take(&MemberStatus { problem: Some("offline".into()), card: "unknown".into(), ..card.clone() }), PublicTake::Keep);
        assert_eq!(public_take(&MemberStatus { features: None, ..card.clone() }), PublicTake::Forget, "an older Portfolio");
        assert_eq!(traveller_rooms(r#"{"traveller":["home"," Chat ",""],"civilian":["x"]}"#), Some(vec!["home".to_string(), "chat".to_string()]));
        assert_eq!(traveller_rooms("{}"), None);
    }

    #[test]
    fn the_public_castle_opens_every_room_and_never_asks() {
        assert!(open_for(None, &PUBLIC, "market", 0), "no list read yet: open");
        assert_eq!(view(&PUBLIC, None, None, 0), EntitlementView { gate: false, open: true, rooms: None, problem: None, closed: Vec::new(), list: None });
    }

    #[test]
    fn a_feature_that_is_not_a_room_is_never_governed_and_travels_to_the_page() {
        // `research` (Tech tree buying) and a pack's id are features the page reads, never rooms
        for id in ["research", "rider-caster"] {
            assert!(!governed(id), "{id} is not one of Castle's rooms");
        }
        let a = answer("izwan", &["theme", "library", "scriptorium", "rider-caster"], 1_000);
        let v = view(&IZWAN, Some(&a), None, 1_000);
        assert!(v.gate && v.open);
        let rooms = v.rooms.unwrap();
        assert!(rooms.contains(&"rider-caster".to_string()) && !rooms.contains(&"research".to_string()), "the page reads the list as it came");
        // the public Castle never hides a feature id behind its list
        assert!(open_for(Some(&list(&["home"], false)), &PUBLIC, "research", 0));
    }

    #[test]
    fn a_try_opens_an_edition_only_in_a_developer_build() {
        let tried = preview(true, Some(" theme, Library,,scriptorium,rider-caster "), &IZWAN, 1_000).unwrap();
        assert_eq!(tried.features, vec!["theme", "library", "scriptorium", "rider-caster"]);
        assert!(open_for(Some(&tried), &IZWAN, "library", 1_000) && !open_for(Some(&tried), &IZWAN, "market", 1_000));
        let v = view(&IZWAN, Some(&tried), None, 1_000);
        assert!(v.gate && v.open, "no sign-in door while trying");
        assert_eq!(preview(false, Some("theme"), &IZWAN, 1_000), None, "a release build ignores it");
        assert_eq!(preview(true, Some("theme"), &PUBLIC, 1_000), None, "the public Castle ignores it");
        assert_eq!(preview(true, None, &IZWAN, 1_000), None, "no value, no try");
    }

    #[test]
    fn an_edition_with_its_own_database_opens_the_whole_castle_once_signed_in() {
        let own = Edition { db: Some(crate::edition::DbDoor { host: "h", port_text: "25060", name: "n", ca: None, tls: true }), ..IZWAN };
        let rooms = database_rooms();
        assert!(crate::settings::ROOMS.iter().all(|r| rooms.iter().any(|x| x == r)), "every core room");
        assert!(!open_for(None, &own, "chat", 1_000), "nothing but HOME before a sign-in");
        let signed: Vec<&str> = rooms.iter().map(String::as_str).collect();
        let a = answer("izwan", &signed, 1_000);
        assert!(crate::settings::ROOMS.iter().all(|r| open_for(Some(&a), &own, r, 1_000)));
        assert!(!open_for(Some(&a), &own, "chat", 1_000 + GRACE_SECS + 1), "the grace runs out offline too");
        let shut = view(&own, None, None, 1_000);
        assert!(shut.gate && !shut.open && shut.problem.is_none(), "a database door never shows a Portfolio problem");
        assert!(view(&own, Some(&a), None, 1_000).open);
    }

    #[test]
    fn an_edition_opens_home_and_only_the_rooms_its_account_lists() {
        let a = answer("izwan", &["chat", "library"], 1_000);
        assert!(open_for(None, &IZWAN, "home", 1_000), "HOME always");
        assert!(!open_for(None, &IZWAN, "chat", 1_000), "nothing else before a sign-in");
        assert!(open_for(Some(&a), &IZWAN, "chat", 1_000));
        assert!(open_for(Some(&a), &IZWAN, "library", 1_000));
        assert!(!open_for(Some(&a), &IZWAN, "market", 1_000));
        assert!(!open_for(Some(&answer("cassia", &["chat"], 1_000)), &IZWAN, "chat", 1_000), "another edition's answer opens nothing");
    }

    #[test]
    fn the_last_answer_holds_for_seven_days_offline() {
        let a = answer("izwan", &["chat"], 1_000);
        assert!(open_for(Some(&a), &IZWAN, "chat", 1_000 + GRACE_SECS));
        assert!(!open_for(Some(&a), &IZWAN, "chat", 1_000 + GRACE_SECS + 1));
    }

    #[test]
    fn an_account_of_another_edition_or_none_is_turned_away() {
        assert!(judge(&IZWAN, Some("izwan")).is_ok());
        assert_eq!(judge(&IZWAN, Some("cassia")).unwrap_err(), "This account belongs to another edition.");
        assert!(judge(&IZWAN, None).unwrap_err().contains("not part of MemoryCore Castle Izwan"));
    }

    #[test]
    fn the_gate_view_opens_with_the_rooms_or_says_why_not() {
        let ok = MemberStatus { signed_in: true, card: "active".into(), edition: Some("izwan".into()), features: Some(vec!["chat".into()]), ..MemberStatus::default() };
        let a = answer("izwan", &["chat"], 1_000);
        assert_eq!(view(&IZWAN, Some(&a), Some(&ok), 1_000), EntitlementView { gate: true, open: true, rooms: Some(vec!["chat".into()]), problem: None, closed: Vec::new(), list: None });
        let other = MemberStatus { edition: Some("cassia".into()), ..ok.clone() };
        let shut = view(&IZWAN, None, Some(&other), 1_000);
        assert!(!shut.open && shut.problem.as_deref() == Some("This account belongs to another edition."));
        let signed_out = MemberStatus::default();
        assert_eq!(view(&IZWAN, None, Some(&signed_out), 1_000).problem, None, "signed out: the gate simply asks to sign in");
        assert!(!view(&IZWAN, Some(&a), None, 1_000 + GRACE_SECS + 5).open, "too old");
    }
}
