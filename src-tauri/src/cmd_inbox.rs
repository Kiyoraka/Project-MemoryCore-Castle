//! The member's own inbox, as commands (Phase 82): their mailboxes, the companion's sorting, their Clean
//! and Undo. Every app password stays in Rust; the IMAP and the CLI run off the main thread.

use crate::inbox::{self, Cleaned, Mail, Mailbox, Sorted, Verdict};
use crate::settings::SettingsStore;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// One mailbox as the screen shows it: its newest mail with the companion's verdicts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxView {
    pub mailbox: Mailbox,
    pub mails: Vec<SortedMail>,
    pub unread: u32,
    /// why this mailbox could not be read or sorted; the others are read all the same
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SortedMail {
    #[serde(flatten)]
    pub mail: Mail,
    pub verdict: Option<Verdict>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub boxes: Vec<BoxView>,
    /// the last 30 days of cleaned mail, newest first, for Undo
    pub cleaned: Vec<Cleaned>,
}

/// How many mails a press moved, and each mailbox that could not do its part, named.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    pub count: usize,
    pub errors: Vec<String>,
}

/// One mail the member ticked for Clean.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanItem {
    pub mailbox: String,
    pub uid: u32,
    pub message_id: String,
    pub key: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub subject: String,
}

/// The notes file is read, changed and written by one command at a time.
static NOTES: Mutex<()> = Mutex::new(());
/// One sorting at a time: a second press while the CLI works is told so.
static SORTING: AtomicBool = AtomicBool::new(false);

struct SortingNow;

impl Drop for SortingNow {
    fn drop(&mut self) {
        SORTING.store(false, Ordering::SeqCst);
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

fn mailboxes(app: &AppHandle) -> Vec<Mailbox> {
    app.state::<SettingsStore>().get().inbox_mailboxes
}

/// The notes changed and written back in one go.
fn with_notes<T>(app: &AppHandle, change: impl FnOnce(&mut Sorted) -> T) -> Result<T, String> {
    let _held = NOTES.lock().unwrap_or_else(|e| e.into_inner());
    let path = inbox::sorted_path(&app.state::<SettingsStore>().folder());
    let mut sorted = Sorted::read(&path);
    sorted.prune(now_ms());
    let out = change(&mut sorted);
    sorted.write(&path)?;
    Ok(out)
}

fn notes(app: &AppHandle) -> Sorted {
    let _held = NOTES.lock().unwrap_or_else(|e| e.into_inner());
    let mut sorted = Sorted::read(&inbox::sorted_path(&app.state::<SettingsStore>().folder()));
    sorted.prune(now_ms());
    sorted
}

/// The mailbox list changed and saved; only the mailbox commands write it.
fn save_mailboxes(app: &AppHandle, change: impl FnOnce(&mut Vec<Mailbox>) -> Result<(), String>) -> Result<(), String> {
    let store = app.state::<SettingsStore>();
    let mut current = store.current.lock().unwrap();
    let mut next = current.clone();
    change(&mut next.inbox_mailboxes)?;
    next.inbox_mailboxes = inbox::kept_mailboxes(next.inbox_mailboxes);
    crate::settings::save(&store.path, &next).map_err(|_| "The mailbox list could not be saved.".to_string())?;
    *current = next;
    Ok(())
}

/// A mailbox's app password from the member's key store.
fn password(mailbox: &Mailbox) -> Result<String, String> {
    crate::key::load_inbox_password(&mailbox.id).ok_or_else(|| format!("{}'s app password is not kept - add the mailbox again.", mailbox.name))
}

/// Every mailbox read one by one; a mailbox that fails says so on itself and never stops the others.
fn read_all(app: &AppHandle, sorted: &Sorted) -> Vec<(BoxView, Vec<Mail>)> {
    mailboxes(app)
        .into_iter()
        .map(|mailbox| match password(&mailbox).and_then(|pw| inbox::read_box(&mailbox, &pw)) {
            Ok((mails, unread)) => {
                let shown = mails.iter().map(|m| SortedMail { mail: m.clone(), verdict: sorted.verdicts.get(&m.key).cloned() }).collect();
                (BoxView { mailbox, mails: shown, unread, error: String::new() }, mails)
            }
            Err(error) => (BoxView { mailbox, mails: Vec::new(), unread: 0, error }, Vec::new()),
        })
        .collect()
}

fn listing(boxes: Vec<BoxView>, sorted: &Sorted) -> Listing {
    let mut cleaned = sorted.cleaned.clone();
    cleaned.sort_by(|a, b| b.at.cmp(&a.at));
    Listing { boxes, cleaned }
}

/// The member's mailboxes (never a password).
#[tauri::command]
pub fn inbox_mailboxes(app: AppHandle) -> Vec<Mailbox> {
    mailboxes(&app)
}

/// A mailbox the member adds: its sign-in is tried first, and nothing is kept when it fails. Then the
/// app password goes into the key store and the rest into Settings.
#[tauri::command]
pub async fn inbox_add(app: AppHandle, name: String, address: String, password: String, host: String) -> Result<Mailbox, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Mailbox, String> {
        let address = address.trim().to_lowercase();
        if !inbox::address_ok(&address) {
            return Err("That address does not look right.".into());
        }
        let host = inbox::host_for(&address, &host).ok_or("Give that mailbox's IMAP server (for example imap.yourmail.com).")?;
        let password = password.replace(' ', "");
        if password.is_empty() {
            return Err("Give that mailbox's app password.".into());
        }
        let all = mailboxes(&app);
        if all.iter().any(|m| m.address == address) {
            return Err("That mailbox is already here.".into());
        }
        if all.len() >= inbox::MAILBOXES_MAX {
            return Err(format!("Castle keeps at most {} mailboxes.", inbox::MAILBOXES_MAX));
        }
        let name = name.trim();
        let name = if name.is_empty() { address.split('@').next().unwrap_or("Mail").to_string() } else { name.chars().take(24).collect() };
        let mailbox = Mailbox { id: inbox::new_id(&name, &all), name, address, host, colour: inbox::next_colour(&all) };
        inbox::unread_of(&mailbox, &password)?;
        crate::key::save_inbox_password(&mailbox.id, &password)?;
        let added = mailbox.clone();
        if let Err(why) = save_mailboxes(&app, move |list| {
            if list.iter().any(|m| m.id == added.id || m.address == added.address) {
                return Err("That mailbox is already here.".into());
            }
            list.push(added);
            Ok(())
        }) {
            let _ = crate::key::forget_inbox_password(&mailbox.id);
            return Err(why);
        }
        Ok(mailbox)
    })
    .await
    .map_err(|_| "The mailbox could not be added.".to_string())?
}

/// A mailbox the member removes: its row, its app password and the notes about it all go. Its mail on
/// the server is left as it is.
#[tauri::command]
pub async fn inbox_remove(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        if !crate::key::inbox_id_ok(&id) {
            return Err("That mailbox is not here.".into());
        }
        save_mailboxes(&app, |list| {
            list.retain(|m| m.id != id);
            Ok(())
        })?;
        crate::key::forget_inbox_password(&id)?;
        with_notes(&app, |sorted| sorted.forget(&id))
    })
    .await
    .map_err(|_| "The mailbox could not be removed.".to_string())?
}

/// Every mailbox as it is now, with the verdicts the companion already gave.
#[tauri::command]
pub async fn inbox_list(app: AppHandle) -> Result<Listing, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let sorted = notes(&app);
        let boxes = read_all(&app, &sorted).into_iter().map(|(v, _)| v).collect();
        listing(boxes, &sorted)
    })
    .await
    .map_err(|_| "The mailboxes could not be read.".to_string())
}

/// The sorting folder: the rules for both CLIs, written fresh each time.
fn prepare_folder(store: &SettingsStore) -> Result<std::path::PathBuf, String> {
    let folder = store.folder().join("inbox");
    std::fs::create_dir_all(&folder).map_err(|_| "The inbox folder could not be made.".to_string())?;
    for name in std::iter::once("rules.md").chain(crate::setup::INSTRUCTION_FILES) {
        crate::oneshot::write_if_changed(&folder.join(name), inbox::RULES);
    }
    Ok(folder)
}

/// The companion's sorting: every mail not judged yet, mailbox by mailbox, one turn of the member's own
/// CLI per batch; the code's guard turns any doubtful "clean" back to "unsure". A mailbox that cannot be
/// read or sorted is named on itself and never stops the others. The listing comes back with every verdict.
#[tauri::command]
pub async fn inbox_sort(app: AppHandle) -> Result<Listing, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Listing, String> {
        if SORTING.swap(true, Ordering::SeqCst) {
            return Err("The mail is already being sorted.".into());
        }
        let _sorting = SortingNow;
        let store = app.state::<SettingsStore>();
        let settings = store.get();
        crate::oneshot::runs_in_background(settings.cli)?;
        let folder = prepare_folder(&store)?;
        let before = notes(&app);
        let mut read = read_all(&app, &before);
        for (view, own) in &mut read {
            let fresh: Vec<&Mail> = own.iter().filter(|m| !before.verdicts.contains_key(&m.key)).collect();
            let mut given: Vec<(String, Verdict)> = Vec::new();
            for batch in fresh.chunks(inbox::BATCH) {
                let answer = crate::oneshot::run_seat(&settings, "helpers", &folder, "rules.md", &inbox::sort_prompt(batch), inbox::SORT_LIMIT);
                match answer.and_then(|a| inbox::parse_sorted(&a, batch.len())) {
                    Ok(verdicts) => {
                        for (n, mail) in batch.iter().enumerate() {
                            if let Some(v) = verdicts.get(&(n + 1)) {
                                given.push((mail.key.clone(), inbox::guard(mail, v.clone())));
                            }
                        }
                    }
                    Err(why) => {
                        view.error = format!("Sorting stopped: {why}");
                        break;
                    }
                }
            }
            if !given.is_empty() {
                with_notes(&app, |sorted| {
                    for (key, v) in given {
                        sorted.put(&key, v);
                    }
                })?;
            }
        }
        let after = notes(&app);
        let boxes = read
            .into_iter()
            .map(|(mut view, _)| {
                for m in &mut view.mails {
                    m.verdict = after.verdicts.get(&m.mail.key).cloned();
                }
                view
            })
            .collect();
        Ok(listing(boxes, &after))
    })
    .await
    .map_err(|_| "The mail could not be sorted.".to_string())?
}

/// The member's press: the ticked mails go to each mailbox's Trash (only mail that still carries the
/// Message-ID they saw), and Cleaned remembers them for 30 days for Undo.
#[tauri::command]
pub async fn inbox_clean(app: AppHandle, items: Vec<CleanItem>) -> Result<Done, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Done, String> {
        let mut done = Done::default();
        let mut cleaned: Vec<Cleaned> = Vec::new();
        for mailbox in mailboxes(&app) {
            let mine: Vec<&CleanItem> = items.iter().filter(|i| i.mailbox == mailbox.id && i.key.starts_with(&format!("{}:", mailbox.id))).collect();
            if mine.is_empty() {
                continue;
            }
            let wanted: Vec<(u32, String)> = mine.iter().map(|i| (i.uid, i.message_id.clone())).collect();
            match password(&mailbox).and_then(|pw| inbox::trash(&mailbox, &pw, &wanted)) {
                Ok(moved) => {
                    done.count += moved.len();
                    if moved.len() < mine.len() {
                        done.errors.push(format!("{}: {} mail(s) stayed - changed on the server, or no Message-ID for Undo.", mailbox.name, mine.len() - moved.len()));
                    }
                    let at = now_ms();
                    for i in mine.into_iter().filter(|i| moved.contains(&i.uid)) {
                        cleaned.push(Cleaned { mailbox: i.mailbox.clone(), message_id: i.message_id.clone(), key: i.key.clone(), from: i.from.chars().take(120).collect(), subject: i.subject.chars().take(200).collect(), at });
                    }
                }
                Err(why) => done.errors.push(format!("{}: {why}", mailbox.name)),
            }
        }
        if !cleaned.is_empty() {
            with_notes(&app, |sorted| sorted.cleaned.extend(cleaned))?;
        }
        Ok(done)
    })
    .await
    .map_err(|_| "The mail could not be cleaned.".to_string())?
}

/// Undo: these cleaned mails come back from Trash to the inbox, and are kept from then on.
#[tauri::command]
pub async fn inbox_restore(app: AppHandle, keys: Vec<String>) -> Result<Done, String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<Done, String> {
        let before = notes(&app);
        let mut done = Done::default();
        let mut settled: Vec<String> = Vec::new();
        for mailbox in mailboxes(&app) {
            let mine: Vec<&Cleaned> = before.cleaned.iter().filter(|c| c.mailbox == mailbox.id && keys.contains(&c.key)).collect();
            if mine.is_empty() {
                continue;
            }
            let ids: Vec<String> = mine.iter().map(|c| c.message_id.clone()).collect();
            match password(&mailbox).and_then(|pw| inbox::restore(&mailbox, &pw, &ids)) {
                Ok(back) => {
                    done.count += back;
                    if back < mine.len() {
                        done.errors.push(format!("{}: {} mail(s) were no longer in Trash.", mailbox.name, mine.len() - back));
                    }
                    settled.extend(mine.into_iter().map(|c| c.key.clone()));
                }
                Err(why) => done.errors.push(format!("{}: {why}", mailbox.name)),
            }
        }
        with_notes(&app, |sorted| {
            sorted.cleaned.retain(|c| !settled.contains(&c.key));
            for k in &settled {
                sorted.put(k, Verdict { verdict: "keep".into(), kind: "personal".into(), reason: "you brought it back".into() });
            }
        })?;
        Ok(done)
    })
    .await
    .map_err(|_| "The mail could not be brought back.".to_string())?
}

/// Keep all: these mails are marked keep and leave To clean.
#[tauri::command]
pub async fn inbox_keep(app: AppHandle, keys: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let known: Vec<String> = mailboxes(&app).into_iter().map(|m| format!("{}:", m.id)).collect();
        with_notes(&app, |sorted| {
            for k in keys.iter().filter(|k| known.iter().any(|p| k.starts_with(p.as_str()))) {
                sorted.put(k, Verdict { verdict: "keep".into(), kind: "personal".into(), reason: "you kept it".into() });
            }
        })
    })
    .await
    .map_err(|_| "Your choice could not be kept.".to_string())?
}

/// Unread mail across every mailbox (STATUS only, nothing opened); a mailbox that cannot be read counts nothing.
#[tauri::command]
pub async fn inbox_unread(app: AppHandle) -> Result<u32, String> {
    tauri::async_runtime::spawn_blocking(move || mailboxes(&app).iter().filter_map(|m| password(m).and_then(|pw| inbox::unread_of(m, &pw)).ok()).sum())
        .await
        .map_err(|_| "The mailboxes could not be read.".to_string())
}

/// The web address of one mail in Gmail, by its Message-ID, for the page to open (open_url); only a
/// Gmail mailbox has one. No mail body is ever drawn in Castle.
#[tauri::command]
pub fn inbox_gmail_url(app: AppHandle, mailbox: String, message_id: String) -> Result<String, String> {
    let found = mailboxes(&app).into_iter().find(|m| m.id == mailbox).ok_or("That mailbox is not here.")?;
    inbox::gmail_link(&found, &message_id).ok_or_else(|| "Only a Gmail mailbox opens a mail on the web.".to_string())
}
