//! Which rooms a client edition opens (edition.rs): the ones the Portfolio lists for the signed-in
//! account. `/api/member/me` says `edition` (the account's edition, or null) and `features` (the
//! room ids it may open); the last good answer is kept in Castle's settings folder
//! (`entitlement.json`) so the edition still opens offline, for GRACE_SECS after the last check.
//! HOME is always open. The public Castle never asks: every room stays as the member set it.
//!
//! This only hides rooms; the real lock is the Portfolio refusing an account the data or service
//! of a room it does not have (403 ROOM_NOT_IN_EDITION). Castle's code is public.

use crate::edition::Edition;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::RwLock;

/// Rooms an edition always opens, whatever the account's list says.
pub const ALWAYS: [&str; 1] = ["home"];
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
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------- pure ----------

/// Whether a room is open: always in the public Castle; in an edition, HOME, and a room the
/// account's own edition lists, while the answer is younger than GRACE_SECS. Pure, tested.
pub fn open_for(answer: Option<&Entitlement>, edition: &Edition, room: &str, now: u64) -> bool {
    if edition.is_public() || ALWAYS.contains(&room) {
        return true;
    }
    let Some(a) = answer else { return false };
    a.edition.as_deref() == Some(edition.slug) && now.saturating_sub(a.checked) <= GRACE_SECS && a.features.iter().any(|f| f == room)
}

/// What a fresh answer means for this edition: keep it (the account is this edition's), or why
/// not. Pure, tested.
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
pub fn remember(edition: Option<String>, features: Vec<String>) {
    let answer = Entitlement { edition, features, checked: now() };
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
    let edition = crate::edition::current();
    if edition.is_public() {
        return true;
    }
    open_for(kept().as_ref(), edition, room, now())
}

/// A fresh `/me` read in an edition: keep its answer or forget the old one. A read that could not
/// reach the Portfolio changes nothing (the grace keeps the edition open).
pub fn take(status: &crate::signin::MemberStatus) {
    let edition = crate::edition::current();
    if edition.is_public() {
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
        Ok(()) => remember(status.edition.clone(), status.features.clone().unwrap_or_default()),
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
}

/// The view from a fresh status (or none: from what is kept). Pure in shape, tested through open_for.
pub fn view(edition: &Edition, answer: Option<&Entitlement>, status: Option<&crate::signin::MemberStatus>, now: u64) -> EntitlementView {
    if edition.is_public() {
        return EntitlementView { gate: false, open: true, rooms: None, problem: None };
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
        Some(a) if problem.is_none() => EntitlementView { gate: true, open: true, rooms: Some(a.features.clone()), problem: None },
        _ => EntitlementView { gate: true, open: false, rooms: None, problem: problem.or_else(|| answer.map(|_| "Sign in again to open your rooms.".to_string())) },
    }
}

/// The gate's answer now: reads the member's status afresh (an edition only) and keeps it.
#[tauri::command]
pub async fn entitlement_now() -> EntitlementView {
    tauri::async_runtime::spawn_blocking(|| {
        let edition = crate::edition::current();
        if edition.is_public() {
            return view(edition, None, None, now());
        }
        let status = crate::signin::member_status_now();
        take(&status);
        view(edition, kept().as_ref(), Some(&status), now())
    })
    .await
    .unwrap_or(EntitlementView { gate: true, open: false, rooms: None, problem: Some("The gate could not be read.".into()) })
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
    };

    fn answer(edition: &str, features: &[&str], checked: u64) -> Entitlement {
        Entitlement { edition: Some(edition.into()), features: features.iter().map(|f| f.to_string()).collect(), checked }
    }

    #[test]
    fn the_public_castle_opens_every_room_and_never_asks() {
        assert!(open_for(None, &PUBLIC, "market", 0));
        assert!(allowed("market"), "the test build is the public Castle");
        assert_eq!(view(&PUBLIC, None, None, 0), EntitlementView { gate: false, open: true, rooms: None, problem: None });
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
        assert_eq!(view(&IZWAN, Some(&a), Some(&ok), 1_000), EntitlementView { gate: true, open: true, rooms: Some(vec!["chat".into()]), problem: None });
        let other = MemberStatus { edition: Some("cassia".into()), ..ok.clone() };
        let shut = view(&IZWAN, None, Some(&other), 1_000);
        assert!(!shut.open && shut.problem.as_deref() == Some("This account belongs to another edition."));
        let signed_out = MemberStatus::default();
        assert_eq!(view(&IZWAN, None, Some(&signed_out), 1_000).problem, None, "signed out: the gate simply asks to sign in");
        assert!(!view(&IZWAN, Some(&a), None, 1_000 + GRACE_SECS + 5).open, "too old");
    }
}
