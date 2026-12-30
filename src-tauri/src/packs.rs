//! Packs: a part of Castle that comes as its own sealed bundle (Knowledge as Currency, the loader -
//! his own packs only for now). A pack is a small web bundle with `pack.json`: who made it, the room
//! it opens, the few things it may ask Castle for, and the sha256 of every file in it.
//!
//! - Installed into Castle's own data folder (`packs/<id>/<version>/`), its fingerprint (the sha256
//!   of `pack.json`) recorded at install.
//! - Checked before EVERY start: `pack.json` against the recorded fingerprint, every file against
//!   `pack.json`, nothing unlisted, every permission known, a new enough Castle. A pack that fails
//!   says why in plain words and what puts it right without changing it.
//! - Its words are data: nothing a pack says is ever handed to the companion as an instruction.
//! - It runs only in a sealed frame (see `PackRoom.vue`), asking through a bridge for what its
//!   permissions name - never the internet, a terminal or CLI, keys, Settings, other rooms' data,
//!   or files outside itself.

use crate::answer::{self, Within};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

/// The permissions any pack may ask for (the second tier: the strict rules). Each opens a fixed, small
/// set of Castle's doors (`src/packs/permissions.js` holds the same list for the bridge).
pub const KNOWN_PERMISSIONS: [&str; 3] = ["finance", "media.open", "files.drop"];

/// The permissions only HIS sealed packs may ask for (the first tier, his rule of Nov 28): each opens
/// exactly the doors its room uses in Castle today, named one by one in the catalogue. A pack that asks
/// for one of these without his seal is refused whole.
/// `library.topics` and `companion.search` (his word, Dec 5 2026: a sealed private pack): the titles and
/// shelves of the member's books, and one run of the member's own CLI with web search alone
/// (pack_doors.rs) - never the internet or the companion for any other pack.
/// `library.book` (his word, Dec 5 2026: "analysis should have book analysis also"): one book the member
/// picks, read only after Castle's own confirm each time (PackRoom.vue).
pub const SEALED_PERMISSIONS: [&str; 6] = ["calendar", "library", "appearance", "library.topics", "companion.search", "library.book"];

/// The public half of his seal (Ed25519, base64). Harmless to publish; it only CHECKS a seal. Made by
/// him on Nov 28 2026 (`node "Castle Packs/seal.mjs" make-key`). The private half never leaves his PC:
/// it is locked to his Windows login.
pub const SEAL_PUBLIC_KEY: Option<&str> = Some("JhNsrRWMschdlGrfzexcY8SLDvfD0y1nvJm/eJR0HBs=");

const MANIFEST: &str = "pack.json";
const RECORD: &str = "installed.json";
/// His seal on a pack: the base64 Ed25519 signature over the pack's fingerprint (its text, lowercase hex).
const SEAL: &str = "pack.sig";
/// A ruler's seal names its key here (one line, the key's id, seal_keys.rs); his seal has none.
pub const KEY_FILE: &str = "pack.key";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PackRoom {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub icon: String,
    /// the launcher group the pack suggests (companion, work, create...); the member's own groups win
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PackManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub maker: String,
    pub room: PackRoom,
    pub entry: String,
    #[serde(default)]
    pub permissions: Vec<String>,
    /// path inside the pack -> sha256 (lowercase hex)
    pub files: BTreeMap<String, String>,
    /// the oldest Castle this pack works with ("0.9.0"), if it says
    #[serde(default)]
    pub min_castle: Option<String>,
    /// what it needs to start, shown before research (his rule, Nov 28): a member's own key for a named
    /// service, another technology, a Castle version
    #[serde(default)]
    pub needs: Vec<PackNeed>,
    /// technologies it works better with but starts without (his word, Nov 28: "story ... will fallback
    /// to the text without art"): removing one only warns
    #[serde(default)]
    pub uses: Vec<String>,
    /// round buttons the pack places along the bottom of HOME (his word, Dec 5 2026: "just like me
    /// button below bottom"), each opening the pack's room over HOME; only a pack with his seal shows them
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<PackHome>,
}

/// What a pack places on HOME.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct PackHome {
    pub orbs: Vec<PackOrb>,
}

/// One HOME orb: its id (the pack's room hears it when the orb opens the room) and its label.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct PackOrb {
    pub id: String,
    pub label: String,
}

/// The most orbs one pack may place on HOME, and the longest label.
pub const MOST_ORBS: usize = 4;
pub const ORB_LABEL: usize = 16;

/// The permissions that reach the member's own records: a pack holding any of them, with records kept,
/// is locked - it has no Remove (his word, Nov 28: "locked", while it holds your data).
pub const DATA_PERMISSIONS: [&str; 3] = ["finance", "calendar", "library"];

/// One thing a pack needs. Exactly one field is set.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct PackNeed {
    /// a service key the member keeps in their own Settings (one of SERVICE_KEYS)
    pub key: Option<String>,
    /// another technology (a pack id) that must be installed
    pub technology: Option<String>,
    /// a Castle version
    pub castle: Option<String>,
}

/// The service keys a pack may say it needs: the member's OWN keys, kept in their Credential Manager
/// (key.rs). A pack never reads one: Castle only asks whether it is there, and uses it itself.
pub const SERVICE_KEYS: [(&str, &str); 5] = [("openai", "ChatGPT (OpenAI)"), ("seedance", "Seedance"), ("suno", "Suno"), ("elevenlabs", "ElevenLabs"), ("google-safe-browsing", "Google Safe Browsing")];

/// What Castle recorded when it installed a pack.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct InstallRecord {
    version: String,
    fingerprint: String,
    /// installed from a folder on this computer (the maker's own test): only such a pack may carry no seal
    #[serde(default)]
    local: bool,
}

/// Why a pack will not start, with what puts it right without changing the pack.
#[derive(Debug, Clone, PartialEq)]
pub enum PackProblem {
    NotInstalled,
    Changed,
    NeedsNewerCastle(String),
    UnknownPermission(String),
    /// asks for what only his sealed packs may have, without his seal
    NeedsSeal(String),
    /// carries a seal that is not his, or not for this pack
    BadSeal,
    /// carries no seal, and did not come from its maker's own folder
    NoSeal,
    /// sealed with a ruler's key Kiyo has not approved, or took back
    SealNotApproved,
    /// sealed with an approved key that belongs to another ruler than the pack's maker
    WrongMaker,
    /// needs the member's own key for a service (its label)
    NeedsKey(String),
    /// needs another technology installed first (its id)
    NeedsTechnology(String),
    Broken(String),
}

impl PackProblem {
    /// The plain words a member reads.
    pub fn words(&self) -> String {
        match self {
            PackProblem::NotInstalled => "This pack is not installed.".into(),
            PackProblem::Changed => "This pack was changed since it was installed, so it will not open. Download it again.".into(),
            PackProblem::NeedsNewerCastle(v) => format!("This pack needs Castle {v} or newer. Update Castle."),
            PackProblem::UnknownPermission(p) => format!("This pack asks for \"{p}\", which Castle does not give to packs. Ask its maker for a new version."),
            PackProblem::NeedsSeal(p) => format!("This pack asks for \"{p}\", which only Kiyo's own sealed packs may have, and it carries no seal of his. It will not open."),
            PackProblem::BadSeal => "This pack's seal does not match, so it will not open. Download it again.".into(),
            PackProblem::NoSeal => "This pack carries no seal. Only its maker can try it, from its folder.".into(),
            PackProblem::SealNotApproved => "Kiyo took back this maker's seal, or has not approved it yet. It waits for a new version or for the seal to be approved again.".into(),
            PackProblem::WrongMaker => "This pack is sealed with another ruler's key than its maker's, so it will not open.".into(),
            PackProblem::NeedsKey(label) => format!("This room needs your own {label} key. Add it in Settings \u{203a} Keys."),
            PackProblem::NeedsTechnology(id) => format!("This needs the technology \"{id}\" first. Research it first."),
            PackProblem::Broken(why) => format!("This pack could not be read ({why}). Download it again."),
        }
    }
    /// The one fix Castle can offer (none means a report to the maker).
    pub fn fix(&self) -> Option<&'static str> {
        match self {
            PackProblem::NotInstalled | PackProblem::Changed | PackProblem::Broken(_) | PackProblem::BadSeal => Some("download-again"),
            PackProblem::NeedsNewerCastle(_) => Some("update-castle"),
            PackProblem::NeedsKey(_) => Some("open-keys"),
            PackProblem::NeedsTechnology(_) => Some("research-first"),
            PackProblem::UnknownPermission(_) | PackProblem::NeedsSeal(_) | PackProblem::NoSeal | PackProblem::SealNotApproved | PackProblem::WrongMaker => None,
        }
    }
}

/// A pack that passed its check, ready to start.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VerifiedPack {
    pub manifest: PackManifest,
    pub fingerprint: String,
    /// sealed by him: the first tier
    pub sealed: bool,
    /// whose seal it carries: "kiyo", a ruler's login, or None (unsealed, its maker's own test)
    pub sealed_by: Option<String>,
    #[serde(skip)]
    pub dir: PathBuf,
}

/// One installed pack as Settings and the rooms list show it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PackInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub maker: String,
    pub room: Option<PackRoom>,
    pub permissions: Vec<String>,
    /// sealed by him (the first tier)
    pub sealed: bool,
    /// whose seal it carries: "kiyo", a ruler's login, or None
    pub sealed_by: Option<String>,
    pub ok: bool,
    pub problem: Option<String>,
    pub fix: Option<String>,
    /// bytes on disk of the installed version
    pub size: u64,
    pub needs: Vec<PackNeed>,
    pub uses: Vec<String>,
    /// its records are kept (asked of Castle's own stores by the command; false in the pure list)
    pub holds_data: bool,
    /// the orbs it places on HOME - only a pack that starts and carries his seal
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home: Option<PackHome>,
}

impl PackInfo {
    /// The data permissions it holds.
    pub fn data_permissions(&self) -> Vec<String> {
        self.permissions.iter().filter(|p| DATA_PERMISSIONS.contains(&p.as_str())).cloned().collect()
    }
}

/// Who leans on a pack: the installed packs that need it (they stop opening without it) and those that
/// only use it (they work with less). Pure.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Dependents {
    pub need: Vec<String>,
    pub uses: Vec<String>,
}

pub fn dependents(packs: &[PackInfo], id: &str) -> Dependents {
    let mut d = Dependents::default();
    for p in packs.iter().filter(|p| p.id != id) {
        if p.needs.iter().any(|n| n.technology.as_deref() == Some(id)) {
            d.need.push(p.name.clone());
        } else if p.uses.iter().any(|u| u == id) {
            d.uses.push(p.name.clone());
        }
    }
    d
}

/// Bytes on disk under a folder.
fn size_of(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => size_of(&e.path()),
            Ok(_) => e.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        })
        .sum()
}

/// The installed version's manifest, read without the checks (for a pack whose check failed, so the
/// library can still say what it is and what it needs).
fn installed_manifest(base: &Path, id: &str) -> Option<(PackManifest, PathBuf)> {
    let home = packs_dir(base).join(id);
    let record: InstallRecord = serde_json::from_slice(&std::fs::read(home.join(RECORD)).ok()?).ok()?;
    if !safe_name(&record.version) {
        return None;
    }
    let dir = home.join(&record.version);
    let manifest = serde_json::from_slice(&std::fs::read(dir.join(MANIFEST)).ok()?).ok()?;
    Some((manifest, dir))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn safe_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) && !s.starts_with('.')
}

/// A path inside a pack: relative, forward slashes, no `..`, no root, no drive. Pure.
pub fn safe_path(p: &str) -> bool {
    if p.is_empty() || p.contains('\\') || p.starts_with('/') || p.contains(':') {
        return false;
    }
    Path::new(p).components().all(|c| matches!(c, Component::Normal(_)))
}

fn version_parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split(['.', '-']).take(3).map(|x| x.parse().unwrap_or(0)).collect()
}

/// Is `castle` at least `needed` ("0.9.0" against "0.8.3")? Pure.
pub fn new_enough(castle: &str, needed: &str) -> bool {
    let (a, b) = (version_parts(castle), version_parts(needed));
    for i in 0..3 {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    true
}

/// Checks a manifest's own words (names, paths, permissions, entry), before any file is read.
pub fn check_manifest(m: &PackManifest) -> Result<(), PackProblem> {
    if !safe_name(&m.id) || !safe_name(&m.version) {
        return Err(PackProblem::Broken("its name or version has characters a pack may not use".into()));
    }
    if m.room.key.trim().is_empty() || m.room.label.trim().is_empty() {
        return Err(PackProblem::Broken("it names no room".into()));
    }
    if let Some(p) = m.permissions.iter().find(|p| !KNOWN_PERMISSIONS.contains(&p.as_str()) && !SEALED_PERMISSIONS.contains(&p.as_str())) {
        return Err(PackProblem::UnknownPermission(p.clone()));
    }
    if let Some(home) = &m.home {
        if home.orbs.len() > MOST_ORBS {
            return Err(PackProblem::Broken(format!("it places more than {MOST_ORBS} orbs on HOME")));
        }
        if home.orbs.iter().any(|o| !safe_name(&o.id) || o.label.trim().is_empty() || o.label.chars().count() > ORB_LABEL || o.label.contains(['<', '>'])) {
            return Err(PackProblem::Broken("one of its HOME orbs has a name or label a pack may not use".into()));
        }
    }
    if m.files.is_empty() || !m.files.contains_key(&m.entry) {
        return Err(PackProblem::Broken("its first page is not among its files".into()));
    }
    if let Some(bad) = m.files.keys().find(|p| !safe_path(p) || p.as_str() == MANIFEST) {
        return Err(PackProblem::Broken(format!("a file path is not allowed: {bad}")));
    }
    for need in &m.needs {
        let set = [need.key.is_some(), need.technology.is_some(), need.castle.is_some()].iter().filter(|x| **x).count();
        if set != 1 {
            return Err(PackProblem::Broken("one of its needs says nothing, or more than one thing".into()));
        }
        if let Some(k) = &need.key {
            if !SERVICE_KEYS.iter().any(|(id, _)| id == k) {
                return Err(PackProblem::Broken(format!("it needs a key Castle does not keep: {k}")));
            }
        }
        if let Some(t) = &need.technology {
            if !safe_name(t) {
                return Err(PackProblem::Broken("it needs a technology with a name a pack may not use".into()));
            }
        }
    }
    if m.uses.iter().any(|u| !safe_name(u) || *u == m.id) {
        return Err(PackProblem::Broken("it uses a technology with a name a pack may not use".into()));
    }
    Ok(())
}

/// What a pack needs before it may start: each key present among the member's own (asked by name,
/// never read for a pack), each technology installed, the Castle new enough. Pure but for the two asks.
pub fn check_needs(m: &PackManifest, castle_version: &str, has_key: impl Fn(&str) -> bool, installed: impl Fn(&str) -> bool) -> Result<(), PackProblem> {
    for need in &m.needs {
        if let Some(k) = &need.key {
            if !has_key(k) {
                let label = SERVICE_KEYS.iter().find(|(id, _)| id == k).map(|(_, l)| *l).unwrap_or(k);
                return Err(PackProblem::NeedsKey(label.to_string()));
            }
        }
        if let Some(t) = &need.technology {
            if !installed(t) {
                return Err(PackProblem::NeedsTechnology(t.clone()));
            }
        }
        if let Some(v) = &need.castle {
            if !new_enough(castle_version, v) {
                return Err(PackProblem::NeedsNewerCastle(v.clone()));
            }
        }
    }
    Ok(())
}

/// Is the member's own key for `account` kept (key.rs)? Only whether it is there; the value is dropped at once.
fn member_has_key(account: &str) -> bool {
    crate::key::load(account).is_some()
}

fn every_file(dir: &Path, base: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            every_file(&path, base, out)?;
        } else if let Ok(rel) = path.strip_prefix(base) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// Is `seal` (base64) his signature over `fingerprint`, by `public_key` (base64)? Pure.
pub fn seal_matches(fingerprint: &str, seal: &str, public_key: &str) -> bool {
    use base64::Engine;
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};
    let b64 = base64::engine::general_purpose::STANDARD;
    let (Ok(key), Ok(sig)) = (b64.decode(public_key.trim()), b64.decode(seal.trim())) else { return false };
    let (Ok(key), Ok(sig)) = (<[u8; 32]>::try_from(key.as_slice()), <[u8; 64]>::try_from(sig.as_slice())) else { return false };
    let Ok(key) = VerifyingKey::from_bytes(&key) else { return false };
    key.verify(fingerprint.as_bytes(), &Signature::from_bytes(&sig)).is_ok()
}

/// Whose seal a checked pack carries.
#[derive(Debug, Clone, PartialEq)]
pub enum Tier {
    /// his seal: the first tier
    His,
    /// a ruler's seal on a key he approved (the ruler's login): the strict tier
    Ruler(String),
    /// no seal: only its maker's own test, installed from its folder
    Unsealed,
}

impl Tier {
    pub fn is_his(&self) -> bool {
        matches!(self, Tier::His)
    }
    /// "kiyo", the ruler's login, or None.
    pub fn sealed_by(&self) -> Option<String> {
        match self {
            Tier::His => Some("kiyo".into()),
            Tier::Ruler(login) => Some(login.clone()),
            Tier::Unsealed => None,
        }
    }
}

/// The tier of a checked pack, told apart only by the seal and the approved keys, never by a name or
/// a field the pack writes about itself (his rule, Nov 28; a ruler's seal, Dec 4):
/// - `pack.sig` alone: his seal, checked with `public_key`; anything else is refused whole.
/// - `pack.sig` and `pack.key`: a ruler's seal - the key must be one he approved (`keys`), the seal
///   must match it, and the pack's maker must be that key's ruler.
/// - neither: allowed only for a pack installed from its own folder (`local`), its maker's test.
/// Only his seal may ask for the first-tier permissions. Pure but for reading the two files.
pub fn tier_with(dir: &Path, manifest: &PackManifest, fingerprint: &str, public_key: Option<&str>, keys: &[crate::seal_keys::SealKey], local: bool) -> Result<Tier, PackProblem> {
    let seal = std::fs::read_to_string(dir.join(SEAL)).ok();
    let key_id = std::fs::read_to_string(dir.join(KEY_FILE)).ok().map(|k| k.trim().to_string());
    let tier = match (seal, key_id) {
        (Some(seal), None) => match public_key {
            Some(key) if seal_matches(fingerprint, &seal, key) => Tier::His,
            _ => return Err(PackProblem::BadSeal),
        },
        (Some(seal), Some(id)) => {
            let key = crate::seal_keys::find(keys, &id).ok_or(PackProblem::SealNotApproved)?;
            if !seal_matches(fingerprint, &seal, &key.public_key) {
                return Err(PackProblem::BadSeal);
            }
            if !key.login.eq_ignore_ascii_case(manifest.maker.trim()) {
                return Err(PackProblem::WrongMaker);
            }
            Tier::Ruler(key.login.clone())
        }
        (None, Some(_)) => return Err(PackProblem::BadSeal),
        (None, None) if local => Tier::Unsealed,
        (None, None) => return Err(PackProblem::NoSeal),
    };
    if !tier.is_his() {
        if let Some(p) = manifest.permissions.iter().find(|p| SEALED_PERMISSIONS.contains(&p.as_str())) {
            return Err(PackProblem::NeedsSeal(p.clone()));
        }
    }
    Ok(tier)
}

/// The tier against the approved keys kept now (seal_keys.rs).
pub fn tier_of(dir: &Path, manifest: &PackManifest, fingerprint: &str, public_key: Option<&str>, local: bool) -> Result<Tier, PackProblem> {
    tier_with(dir, manifest, fingerprint, public_key, &crate::seal_keys::approved(), local)
}

/// Checks a pack folder whole: its manifest, every listed file's sha256, nothing unlisted, the
/// Castle version. Answers the manifest and the fingerprint (the sha256 of `pack.json`).
pub fn check_folder(dir: &Path, castle_version: &str) -> Result<(PackManifest, String), PackProblem> {
    let bytes = std::fs::read(dir.join(MANIFEST)).map_err(|_| PackProblem::Broken("it has no pack.json".into()))?;
    let manifest: PackManifest = serde_json::from_slice(&bytes).map_err(|_| PackProblem::Broken("its pack.json is not readable".into()))?;
    check_manifest(&manifest)?;
    if let Some(needed) = &manifest.min_castle {
        if !new_enough(castle_version, needed) {
            return Err(PackProblem::NeedsNewerCastle(needed.clone()));
        }
    }
    for (path, want) in &manifest.files {
        let got = std::fs::read(dir.join(path)).map_err(|_| PackProblem::Changed)?;
        if sha256_hex(&got) != want.to_lowercase() {
            return Err(PackProblem::Changed);
        }
    }
    let mut present = Vec::new();
    every_file(dir, dir, &mut present).map_err(|_| PackProblem::Broken("its folder could not be read".into()))?;
    if present.iter().any(|p| p != MANIFEST && p != RECORD && p != SEAL && p != KEY_FILE && !manifest.files.contains_key(p)) {
        return Err(PackProblem::Changed);
    }
    Ok((manifest, sha256_hex(&bytes)))
}

/// Unpacks a `.castlepack` (a zip with `pack.json` at its top) into `into`, refusing any path that
/// would leave it.
pub fn unzip_pack(bytes: &[u8], into: &Path) -> Result<(), PackProblem> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| PackProblem::Broken("the file is not a pack".into()))?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|_| PackProblem::Broken("the pack could not be read".into()))?;
        let Some(inside) = file.enclosed_name() else { return Err(PackProblem::Broken("a path in the pack leaves it".into())) };
        let out = into.join(inside);
        if file.is_dir() {
            std::fs::create_dir_all(&out).map_err(|_| PackProblem::Broken("a folder could not be made".into()))?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|_| PackProblem::Broken("a folder could not be made".into()))?;
        }
        let mut writer = std::fs::File::create(&out).map_err(|_| PackProblem::Broken("a file could not be written".into()))?;
        std::io::copy(&mut file, &mut writer).map_err(|_| PackProblem::Broken("a file could not be written".into()))?;
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn packs_dir(base: &Path) -> PathBuf {
    base.join("packs")
}

/// Installs a pack from a folder or a `.castlepack` into `base/packs/<id>/<version>/`, after a whole
/// check, and records its fingerprint. A newer install replaces the older version.
pub fn install(source: &Path, base: &Path, castle_version: &str) -> Result<PackManifest, PackProblem> {
    install_with(source, base, castle_version, SEAL_PUBLIC_KEY)
}

pub fn install_with(source: &Path, base: &Path, castle_version: &str, public_key: Option<&str>) -> Result<PackManifest, PackProblem> {
    // a folder on this computer is its maker's own test; a .castlepack file is something shared
    install_from(source, base, castle_version, public_key, source.is_dir())
}

fn install_from(source: &Path, base: &Path, castle_version: &str, public_key: Option<&str>, local: bool) -> Result<PackManifest, PackProblem> {
    let staging = packs_dir(base).join(".staging");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|_| PackProblem::Broken("Castle's packs folder could not be made".into()))?;
    let result = (|| {
        if source.is_dir() {
            copy_tree(source, &staging).map_err(|_| PackProblem::Broken("the pack folder could not be copied".into()))?;
        } else {
            let bytes = std::fs::read(source).map_err(|_| PackProblem::Broken("the pack file could not be read".into()))?;
            unzip_pack(&bytes, &staging)?;
        }
        let (manifest, fingerprint) = check_folder(&staging, castle_version)?;
        tier_of(&staging, &manifest, &fingerprint, public_key, local)?;
        let home = packs_dir(base).join(&manifest.id);
        let target = home.join(&manifest.version);
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).map_err(|_| PackProblem::Broken("the pack's folder could not be made".into()))?;
        std::fs::rename(&staging, &target).or_else(|_| copy_tree(&staging, &target)).map_err(|_| PackProblem::Broken("the pack could not be put in place".into()))?;
        let record = InstallRecord { version: manifest.version.clone(), fingerprint, local };
        std::fs::write(home.join(RECORD), serde_json::to_vec_pretty(&record).unwrap_or_default()).map_err(|_| PackProblem::Broken("the install could not be recorded".into()))?;
        Ok(manifest)
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// The check before every start: the recorded fingerprint, then the whole folder.
pub fn verify(base: &Path, id: &str, castle_version: &str) -> Result<VerifiedPack, PackProblem> {
    verify_with(base, id, castle_version, SEAL_PUBLIC_KEY)
}

pub fn verify_with(base: &Path, id: &str, castle_version: &str, public_key: Option<&str>) -> Result<VerifiedPack, PackProblem> {
    if !safe_name(id) {
        return Err(PackProblem::NotInstalled);
    }
    let home = packs_dir(base).join(id);
    let record: InstallRecord = std::fs::read(home.join(RECORD)).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or(PackProblem::NotInstalled)?;
    if !safe_name(&record.version) {
        return Err(PackProblem::Changed);
    }
    let dir = home.join(&record.version);
    let (manifest, fingerprint) = check_folder(&dir, castle_version)?;
    if fingerprint != record.fingerprint || manifest.id != id || manifest.version != record.version {
        return Err(PackProblem::Changed);
    }
    let tier = tier_of(&dir, &manifest, &fingerprint, public_key, record.local)?;
    let packs = packs_dir(base);
    check_needs(&manifest, castle_version, member_has_key, |t| safe_name(t) && packs.join(t).join(RECORD).exists())?;
    Ok(VerifiedPack { manifest, fingerprint, sealed: tier.is_his(), sealed_by: tier.sealed_by(), dir })
}

/// Every installed pack, each checked as it would be before a start.
pub fn list(base: &Path, castle_version: &str) -> Vec<PackInfo> {
    let Ok(entries) = std::fs::read_dir(packs_dir(base)) else { return Vec::new() };
    let mut out: Vec<PackInfo> = entries
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|id| safe_name(id))
        .map(|id| match verify(base, &id, castle_version) {
            Ok(v) => PackInfo {
                size: size_of(&v.dir),
                id,
                name: v.manifest.name,
                version: v.manifest.version,
                maker: v.manifest.maker,
                room: Some(v.manifest.room),
                permissions: v.manifest.permissions,
                sealed: v.sealed,
                sealed_by: v.sealed_by,
                ok: true,
                problem: None,
                fix: None,
                needs: v.manifest.needs,
                uses: v.manifest.uses,
                holds_data: false,
                home: if v.sealed { v.manifest.home } else { None },
            },
            Err(p) => {
                // what it is and what it needs, as far as its own words can be read
                let read = installed_manifest(base, &id);
                let size = read.as_ref().map(|(_, dir)| size_of(dir)).unwrap_or(0);
                let m = read.map(|(m, _)| m);
                PackInfo {
                    name: m.as_ref().map(|m| m.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone()),
                    version: m.as_ref().map(|m| m.version.clone()).unwrap_or_default(),
                    maker: m.as_ref().map(|m| m.maker.clone()).unwrap_or_default(),
                    room: m.as_ref().map(|m| m.room.clone()),
                    permissions: m.as_ref().map(|m| m.permissions.clone()).unwrap_or_default(),
                    needs: m.as_ref().map(|m| m.needs.clone()).unwrap_or_default(),
                    uses: m.as_ref().map(|m| m.uses.clone()).unwrap_or_default(),
                    id,
                    sealed: false,
                    sealed_by: None,
                    ok: false,
                    problem: Some(p.words()),
                    fix: p.fix().map(str::to_string),
                    size,
                    holds_data: false,
                    home: None,
                }
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Removes an installed pack and its own saved settings.
/// Removes a pack's files; its own saved settings go too only when the member chose "Remove its data
/// too" (kept, an install again finds them).
/// A pack taken out because a room it needs was removed: its data kept, its check forgotten.
pub(crate) fn remove_with_room(base: &Path, id: &str) -> Result<(), String> {
    verified().remove(id);
    remove(base, id, false)
}

pub fn remove(base: &Path, id: &str, remove_data: bool) -> Result<(), String> {
    if !safe_name(id) {
        return Err("That is not a pack.".into());
    }
    let _ = std::fs::remove_dir_all(packs_dir(base).join(id));
    if remove_data {
        clear_settings(base, id)?;
    }
    Ok(())
}

/// Clears a pack's own saved settings (its folder under `pack-data/`), nothing else.
pub fn clear_settings(base: &Path, id: &str) -> Result<(), String> {
    if !safe_name(id) {
        return Err("That is not a pack.".into());
    }
    match std::fs::remove_dir_all(base.join("pack-data").join(id)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("The pack's settings could not be cleared.".into()),
    }
}

pub(crate) const CASTLE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The packs that passed their check at this start: only these are served at the sealed address.
static VERIFIED: std::sync::OnceLock<std::sync::Mutex<BTreeMap<String, VerifiedPack>>> = std::sync::OnceLock::new();

/// The checked pack the page is serving now, if it is one (pack_doors.rs asks before each door).
pub fn verified_pack(id: &str) -> Option<VerifiedPack> {
    verified().get(id).cloned()
}

fn verified() -> std::sync::MutexGuard<'static, BTreeMap<String, VerifiedPack>> {
    VERIFIED.get_or_init(|| std::sync::Mutex::new(BTreeMap::new())).lock().unwrap_or_else(|e| e.into_inner())
}

/// The sealed address's own rules for every file of a pack: scripts and styles only from the pack
/// itself, pictures from the pack or Castle's own picture door, no network at all, and only Castle
/// may hold it in a frame.
pub const PACK_CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: asset: http://asset.localhost; font-src 'self' data:; media-src 'self' data: blob:; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-ancestors tauri://localhost http://tauri.localhost http://localhost:*";

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or_default().to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// One file of a verified pack, by its path in the address (`/<id>/<file>`): only a listed file, and
/// only when its bytes still match `pack.json`. Answers the bytes and their type, or the HTTP
/// status to answer (404 not listed or not verified, 409 changed since the check). Pure but for
/// reading the file.
pub fn serve(packs: &BTreeMap<String, VerifiedPack>, url_path: &str) -> Result<(Vec<u8>, &'static str), u16> {
    let trimmed = url_path.trim_start_matches('/');
    let (id, rest) = trimmed.split_once('/').unwrap_or((trimmed, ""));
    let pack = packs.get(id).ok_or(404u16)?;
    let file = if rest.is_empty() { pack.manifest.entry.as_str() } else { rest.split(['?', '#']).next().unwrap_or_default() };
    if !safe_path(file) {
        return Err(404);
    }
    let want = pack.manifest.files.get(file).ok_or(404u16)?;
    let bytes = std::fs::read(pack.dir.join(file)).map_err(|_| 404u16)?;
    if sha256_hex(&bytes) != want.to_lowercase() {
        return Err(409);
    }
    Ok((bytes, content_type(file)))
}

/// The `castlepack` address (on Windows `http://castlepack.localhost/<id>/<file>`).
pub fn protocol<R: tauri::Runtime>(ctx: tauri::UriSchemeContext<'_, R>, request: tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    let path = request.uri().path().to_string();
    // a website in BROWSER is told nothing of the packs that are open
    let answer = if crate::asset_door::is_own_window(ctx.webview_label()) { serve(&verified(), &path) } else { Err(404) };
    // a sealed frame has no origin of its own ("null"), and its module scripts load in CORS mode:
    // the pack's own files may be read by it (they are not secret; the pack still reaches no network)
    let builder = tauri::http::Response::builder()
        .header("Content-Security-Policy", PACK_CSP)
        .header("Access-Control-Allow-Origin", "*")
        .header("X-Content-Type-Options", "nosniff")
        .header("Cache-Control", "no-store");
    match answer {
        Ok((bytes, kind)) => builder.status(200).header("Content-Type", kind).body(bytes),
        Err(status) => builder.status(status).header("Content-Type", "text/plain; charset=utf-8").body(if status == 409 { b"This pack was changed since it was checked.".to_vec() } else { b"Not found.".to_vec() }),
    }
    .unwrap_or_else(|_| tauri::http::Response::new(Vec::new()))
}

/// Packs a tried edition installs at start (scripts/edition-try.mjs --pack; his word, Dec 5 2026: "for
/// dev show it"): the folders in `CASTLE_TRY_PACKS`, split by `;`, in a developer build only. Pure.
pub const TRY_PACKS_VAR: &str = "CASTLE_TRY_PACKS";
pub fn try_packs(debug: bool, value: Option<&str>) -> Vec<PathBuf> {
    if !debug {
        return Vec::new();
    }
    value.unwrap_or("").split(';').map(str::trim).filter(|p| !p.is_empty()).map(PathBuf::from).collect()
}

/// Installs a try's packs, each with the full check (every file, the fingerprint, the seal); one that
/// fails is kept as a problem and the start goes on.
pub fn install_try_packs(app: &tauri::AppHandle) {
    let folders = try_packs(cfg!(debug_assertions), std::env::var(TRY_PACKS_VAR).ok().as_deref());
    if folders.is_empty() {
        return;
    }
    let Ok(base) = base_of(app) else { return };
    for folder in folders {
        match install(&folder, &base, CASTLE_VERSION) {
            Ok(m) => eprintln!("MemoryCore Castle: the try installed {} {}", m.id, m.version),
            Err(p) => {
                eprintln!("MemoryCore Castle: the try could not install {}: {}", folder.display(), p.words());
                crate::problems::record("pack", &p.words(), "try");
            }
        }
    }
}

pub(crate) fn base_of(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    app.path().app_data_dir().map_err(|_| "Castle's data folder could not be found.".to_string())
}

/// A pack Castle carries (a folder with its pack.json) that can be installed from the library: what
/// it is, and the version installed now if any.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Carried {
    pub id: String,
    pub name: String,
    pub version: String,
    pub maker: String,
    pub room: PackRoom,
    pub permissions: Vec<String>,
    pub sealed: bool,
    /// whose seal it carries: "kiyo", a ruler's login, or None
    pub sealed_by: Option<String>,
    pub needs: Vec<PackNeed>,
    pub uses: Vec<String>,
    pub size: u64,
    /// the version installed now; None when it is not installed
    pub installed: Option<String>,
}

impl Carried {
    /// A newer version than the one installed.
    pub fn is_update(&self) -> bool {
        self.installed.as_deref().is_some_and(|v| v != self.version && new_enough(&self.version, v))
    }
}

/// The packs in the carried folders, each checked whole like an install (a broken one is left out),
/// with the version installed now. Pure but for reading the folders.
pub fn carried(places: &[PathBuf], base: &Path, castle_version: &str, public_key: Option<&str>) -> Vec<Carried> {
    let mut out: Vec<Carried> = Vec::new();
    for dir in places {
        let Ok((manifest, fingerprint)) = check_folder(dir, castle_version) else { continue };
        let Ok(tier) = tier_of(dir, &manifest, &fingerprint, public_key, true) else { continue };
        if out.iter().any(|c| c.id == manifest.id) {
            continue;
        }
        let installed = installed_manifest(base, &manifest.id).map(|(m, _)| m.version);
        out.push(Carried {
            id: manifest.id.clone(),
            name: manifest.name,
            version: manifest.version,
            maker: manifest.maker,
            room: manifest.room,
            permissions: manifest.permissions,
            sealed: tier.is_his(),
            sealed_by: tier.sealed_by(),
            needs: manifest.needs,
            uses: manifest.uses,
            size: size_of(dir),
            installed,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Where Castle's carried packs are: the app's own `packs` folder, and in a developer build his
/// `Castle Packs/<pack>/dist` beside the repo (never inside it: packs are not part of the open repo).
fn carried_places(app: &tauri::AppHandle) -> Vec<PathBuf> {
    use tauri::Manager;
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(res) = app.path().resource_dir() {
        if let Ok(entries) = std::fs::read_dir(res.join("packs")) {
            roots.extend(entries.flatten().map(|e| e.path()).filter(|p| p.join(MANIFEST).is_file()));
        }
    }
    if cfg!(debug_assertions) {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("Castle Packs");
        if let Ok(entries) = std::fs::read_dir(packs) {
            roots.extend(entries.flatten().map(|e| e.path().join("dist")).filter(|p| p.join(MANIFEST).is_file()));
        }
    }
    roots
}

#[tauri::command]
pub async fn packs_carried(app: tauri::AppHandle) -> Result<Vec<Carried>, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || carried(&carried_places(&app), &base, CASTLE_VERSION, SEAL_PUBLIC_KEY)).await.map_err(|_| "The packs could not be read.".to_string())
}

/// Installs (or updates) a pack Castle carries, by its id: his own packs, checked whole first.
#[tauri::command]
pub async fn pack_install_carried(app: tauri::AppHandle, id: String) -> Result<Vec<PackInfo>, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let places = carried_places(&app);
        let dir = places
            .iter()
            .find(|d| check_folder(d, CASTLE_VERSION).is_ok_and(|(m, _)| m.id == id))
            .ok_or_else(|| "That room is not among the rooms Castle carries.".to_string())?;
        verified().remove(&id);
        install(dir, &base, CASTLE_VERSION).map_err(|p| p.words())?;
        Ok(listed(&app, &base))
    })
    .await
    .map_err(|_| "The install stopped.".to_string())?
}

// ---------- the Portfolio's technology shelf (E.149, S-1128-8): his packs, downloaded byte for byte ----------

/// A pack's price on the shelf: free, points or money (money waits for Stage 4).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ShelfPrice {
    pub kind: String,
    pub points: Option<i64>,
    pub usd: Option<serde_json::Value>,
}

/// One pack the shelf offers this card (GET /api/member/tech/packs), with the version installed here.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShelfPack {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub maker: String,
    pub room: PackRoom,
    #[serde(default)]
    pub size_bytes: u64,
    #[serde(default)]
    pub needs: Vec<PackNeed>,
    #[serde(default)]
    pub uses: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub sealed: bool,
    #[serde(default)]
    pub fingerprint: String,
    #[serde(default)]
    pub price: ShelfPrice,
    #[serde(default)]
    pub owned: bool,
    /// owned | free | available | locked
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub waiting_for: Vec<String>,
    /// the version installed here; None when it is not installed
    #[serde(default)]
    pub installed: Option<String>,
}

const SHELF_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

fn shelf_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .timeout(SHELF_TIMEOUT)
        .user_agent("MemoryCoreCastle")
        .build()
        .map_err(|_| "The shelf could not be reached.".to_string())
}

/// The shelf's own words for a refusal ({"error": "..."}), or plain words for the status.
pub fn shelf_words(status: u16, body: &str) -> String {
    if let Some(e) = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string)).filter(|e| !e.trim().is_empty()) {
        return e;
    }
    match status {
        401 => "Sign in with your Library card again to see the shelf.".into(),
        404 => "The shelf does not offer that to your card.".into(),
        503 => "The shelf cannot read that file right now. Try again later.".into(),
        _ => "The shelf could not be reached. Try again later.".into(),
    }
}

/// Every pack the shelf offers the card.
pub fn shelf_list(base: &str, token: &str) -> Result<Vec<ShelfPack>, String> {
    let r = shelf_client()?.get(format!("{base}/api/member/tech/packs")).bearer_auth(token).send().map_err(|_| "The shelf could not be reached.".to_string())?;
    let status = r.status().as_u16();
    let body = r.text_within(answer::LIST, SHELF_TIMEOUT).unwrap_or_default();
    if status != 200 {
        return Err(shelf_words(status, &body));
    }
    serde_json::from_str(&body).map_err(|_| "The shelf answered in a way Castle does not read.".to_string())
}

/// Research a pack on the shelf (points spent there, once, by the server alone).
pub fn shelf_research(base: &str, token: &str, id: &str) -> Result<serde_json::Value, String> {
    if !safe_name(id) {
        return Err("That is not a pack.".into());
    }
    let r = shelf_client()?.post(format!("{base}/api/member/tech/packs/{id}/research")).bearer_auth(token).send().map_err(|_| "The shelf could not be reached.".to_string())?;
    let status = r.status().as_u16();
    let body = r.text_within(answer::LIST, SHELF_TIMEOUT).unwrap_or_default();
    if status != 200 {
        return Err(shelf_words(status, &body));
    }
    serde_json::from_str(&body).map_err(|_| "The shelf answered in a way Castle does not read.".to_string())
}

/// Downloads a pack's latest version byte for byte: (the bytes, the fingerprint the shelf says).
pub fn shelf_download(base: &str, token: &str, id: &str) -> Result<(Vec<u8>, String), String> {
    if !safe_name(id) {
        return Err("That is not a pack.".into());
    }
    let r = shelf_client()?.get(format!("{base}/api/member/tech/packs/{id}/download")).bearer_auth(token).send().map_err(|_| "The shelf could not be reached.".to_string())?;
    let status = r.status().as_u16();
    let said = r.headers().get("X-Pack-Fingerprint").and_then(|h| h.to_str().ok()).unwrap_or("").to_lowercase();
    let bytes = r.bytes_within(answer::DOWNLOAD, SHELF_TIMEOUT).map_err(|_| "The download stopped.".to_string())?;
    if status != 200 {
        return Err(shelf_words(status, &String::from_utf8_lossy(&bytes)));
    }
    Ok((bytes, said))
}

/// Installs a downloaded pack: its pack.json must have the fingerprint the shelf said, then the whole
/// install check runs (every file, nothing unlisted, his seal). The shelf is trusted for nothing.
pub fn install_download(bytes: &[u8], said_fingerprint: &str, base: &Path, castle_version: &str, public_key: Option<&str>) -> Result<PackManifest, PackProblem> {
    let staging = packs_dir(base).join(".download");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|_| PackProblem::Broken("Castle's packs folder could not be made".into()))?;
    let result = (|| {
        unzip_pack(bytes, &staging)?;
        let fingerprint = sha256_hex(&std::fs::read(staging.join(MANIFEST)).map_err(|_| PackProblem::Broken("it has no pack.json".into()))?);
        if said_fingerprint.is_empty() || fingerprint != said_fingerprint {
            return Err(PackProblem::Changed);
        }
        // a download is never its maker's own test: it must carry a seal
        install_from(&staging, base, castle_version, public_key, false)
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// The member's own card token (kept in their Credential Manager), or plain words to sign in.
fn card_token() -> Result<String, String> {
    crate::key::load("member").ok_or_else(|| "Sign in with your Library card to see the shelf.".to_string())
}

#[tauri::command]
pub async fn packs_shelf(app: tauri::AppHandle) -> Result<Vec<ShelfPack>, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut packs = shelf_list(&crate::signin::portfolio(), &card_token()?)?;
        for p in packs.iter_mut() {
            p.installed = installed_manifest(&base, &p.id).map(|(m, _)| m.version);
        }
        Ok(packs)
    })
    .await
    .map_err(|_| "The shelf could not be read.".to_string())?
}

/// Researches a pack on the shelf (points, when it has a price in points), then installs it.
#[tauri::command]
pub async fn pack_research_shelf(app: tauri::AppHandle, id: String) -> Result<Vec<PackInfo>, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (portfolio, token) = (crate::signin::portfolio(), card_token()?);
        shelf_research(&portfolio, &token, &id)?;
        let (bytes, said) = shelf_download(&portfolio, &token, &id)?;
        verified().remove(&id);
        install_download(&bytes, &said, &base, CASTLE_VERSION, SEAL_PUBLIC_KEY).map_err(|p| p.words())?;
        Ok(listed(&app, &base))
    })
    .await
    .map_err(|_| "The install stopped.".to_string())?
}

/// Installs (or updates) a pack the card owns or that is free, from the shelf.
#[tauri::command]
pub async fn pack_install_shelf(app: tauri::AppHandle, id: String) -> Result<Vec<PackInfo>, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (bytes, said) = shelf_download(&crate::signin::portfolio(), &card_token()?, &id)?;
        verified().remove(&id);
        install_download(&bytes, &said, &base, CASTLE_VERSION, SEAL_PUBLIC_KEY).map_err(|p| p.words())?;
        Ok(listed(&app, &base))
    })
    .await
    .map_err(|_| "The install stopped.".to_string())?
}

/// Whether the member's records behind a data permission are kept. FINANCE asks its table; a store
/// Castle cannot ask (not reachable, or not built yet) counts as holding data, so nothing is lost.
fn data_held(app: &tauri::AppHandle, permission: &str) -> bool {
    use mysql::prelude::Queryable;
    use tauri::Manager;
    match permission {
        "finance" => {
            let settings = app.state::<crate::settings::SettingsStore>();
            let Ok(mut c) = crate::automations::room_connection(&settings) else { return true };
            c.query_first::<u8, _>("SELECT 1 FROM finance_receipts LIMIT 1").map(|row| row.is_some()).unwrap_or(true)
        }
        _ => true,
    }
}

/// Every installed pack, with whether it holds the member's records (then it is locked).
fn listed(app: &tauri::AppHandle, base: &Path) -> Vec<PackInfo> {
    let mut packs = list(base, CASTLE_VERSION);
    for p in packs.iter_mut() {
        p.holds_data = p.data_permissions().iter().any(|perm| data_held(app, perm));
    }
    packs
}

#[tauri::command]
pub async fn packs_list(app: tauri::AppHandle) -> Result<Vec<PackInfo>, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || listed(&app, &base)).await.map_err(|_| "The packs could not be read.".to_string())
}

/// Who leans on a pack, asked before its Remove is offered.
#[tauri::command]
pub async fn pack_dependents(app: tauri::AppHandle, id: String) -> Result<Dependents, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || dependents(&list(&base, CASTLE_VERSION), &id)).await.map_err(|_| "The packs could not be read.".to_string())
}

/// Installs a pack from a file or folder the member chose. His own packs only for now: a dev
/// build alone may install (a member build gets packs from the Portfolio in a later stage).
#[tauri::command]
pub async fn pack_install(app: tauri::AppHandle, path: String) -> Result<PackInfo, String> {
    if !cfg!(debug_assertions) {
        return Err("Packs can be installed from a file only in a developer build for now.".into());
    }
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let manifest = install(Path::new(&path), &base, CASTLE_VERSION).map_err(|p| p.words())?;
        list(&base, CASTLE_VERSION).into_iter().find(|p| p.id == manifest.id).ok_or_else(|| "The pack was installed but could not be read back.".to_string())
    })
    .await
    .map_err(|_| "The install stopped.".to_string())?
}

/// Removes a pack, never one that holds the member's records (asked again here, whatever the page showed).
#[tauri::command]
pub async fn pack_remove(app: tauri::AppHandle, id: String, remove_data: bool) -> Result<Vec<PackInfo>, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        if listed(&app, &base).iter().any(|p| p.id == id && p.holds_data) {
            return Err("This room holds your data, so it stays. Its records are kept safe.".to_string());
        }
        verified().remove(&id);
        remove(&base, &id, remove_data)?;
        Ok(listed(&app, &base))
    })
    .await
    .map_err(|_| "Removing the pack stopped.".to_string())?
}

#[tauri::command]
pub async fn pack_clear_settings(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || clear_settings(&base, &id)).await.map_err(|_| "Clearing the settings stopped.".to_string())?
}

/// The check before a start: the pack's manifest when it passes; its plain reason when not.
#[tauri::command]
pub async fn pack_verify(app: tauri::AppHandle, id: String) -> Result<PackManifest, String> {
    let base = base_of(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        // a pack that fails is no longer served; one that passes is served until the next check
        verified().remove(&id);
        let v = verify(&base, &id, CASTLE_VERSION).map_err(|p| p.words())?;
        let manifest = v.manifest.clone();
        verified().insert(id, v);
        Ok(manifest)
    })
    .await
    .map_err(|_| "The pack could not be checked.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("castle-packs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A small good pack in a folder: index.html and assets/app.js, listed with their hashes.
    fn make_pack(dir: &Path, permissions: &[&str], min_castle: Option<&str>) {
        std::fs::create_dir_all(dir.join("assets")).unwrap();
        std::fs::write(dir.join("index.html"), b"<!doctype html><script src=assets/app.js></script>").unwrap();
        std::fs::write(dir.join("assets/app.js"), b"console.log('finance')").unwrap();
        let mut files = BTreeMap::new();
        files.insert("index.html".to_string(), sha256_hex(&std::fs::read(dir.join("index.html")).unwrap()));
        files.insert("assets/app.js".to_string(), sha256_hex(&std::fs::read(dir.join("assets/app.js")).unwrap()));
        let manifest = PackManifest {
            id: "finance".into(),
            name: "Finance".into(),
            version: "1.0.0".into(),
            maker: "kiyoraka".into(),
            room: PackRoom { key: "pack-finance".into(), label: "Finance".into(), icon: "coin".into(), group: Some("companion".into()) },
            entry: "index.html".into(),
            permissions: permissions.iter().map(|s| s.to_string()).collect(),
            files,
            min_castle: min_castle.map(str::to_string),
            needs: Vec::new(),
            uses: Vec::new(),
            home: None,
        };
        std::fs::write(dir.join("pack.json"), serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
    }

    #[test]
    fn a_try_installs_its_packs_only_in_a_developer_build() {
        assert_eq!(try_packs(true, Some(" C:/a/dist ; ;D:/b ")), vec![PathBuf::from("C:/a/dist"), PathBuf::from("D:/b")]);
        assert!(try_packs(false, Some("C:/a/dist")).is_empty(), "a release build ignores it");
        assert!(try_packs(true, None).is_empty() && try_packs(true, Some("")).is_empty());
    }

    #[test]
    fn rider_and_caster_permissions_are_his_seal_alone_and_orbs_are_checked() {
        for p in ["library.topics", "companion.search", "library.book"] {
            assert!(SEALED_PERMISSIONS.contains(&p) && !KNOWN_PERMISSIONS.contains(&p), "{p} is first tier");
        }
        let dir = temp("orbs");
        make_pack(&dir, &["companion.search"], None);
        let mut m: PackManifest = serde_json::from_slice(&std::fs::read(dir.join("pack.json")).unwrap()).unwrap();
        assert!(check_manifest(&m).is_ok());
        // unsealed, from its own folder: refused, it asks for what only his seal opens
        assert_eq!(tier_with(&dir, &m, "x", None, &[], true).unwrap_err(), PackProblem::NeedsSeal("companion.search".into()));
        let orb = |id: &str, label: &str| PackOrb { id: id.into(), label: label.into() };
        m.home = Some(PackHome { orbs: vec![orb("rider", "RIDER"), orb("caster", "CASTER")] });
        assert!(check_manifest(&m).is_ok());
        m.home = Some(PackHome { orbs: vec![orb("rider", "<b>RIDER</b>")] });
        assert!(check_manifest(&m).is_err(), "no markup in a label");
        m.home = Some(PackHome { orbs: vec![orb("../x", "X")] });
        assert!(check_manifest(&m).is_err(), "a plain id");
        m.home = Some(PackHome { orbs: (0..5).map(|i| orb(&format!("o{i}"), "O")).collect() });
        assert!(check_manifest(&m).is_err(), "at most four");
    }

    #[test]
    fn a_good_pack_installs_and_passes_its_check_before_every_start() {
        let (src, base) = (temp("good-src"), temp("good-base"));
        make_pack(&src, &["finance", "media.open"], Some("0.1.0"));
        let m = install(&src, &base, "0.8.3").unwrap();
        assert_eq!((m.id.as_str(), m.version.as_str()), ("finance", "1.0.0"));
        let v = verify(&base, "finance", "0.8.3").unwrap();
        assert_eq!(v.manifest.room.key, "pack-finance");
        assert_eq!(v.fingerprint, sha256_hex(&std::fs::read(base.join("packs/finance/1.0.0/pack.json")).unwrap()));
        let listed = list(&base, "0.8.3");
        assert_eq!(listed.len(), 1);
        assert!(listed[0].ok && listed[0].problem.is_none());
    }

    #[test]
    fn one_changed_byte_and_the_pack_will_not_open() {
        let (src, base) = (temp("tamper-src"), temp("tamper-base"));
        make_pack(&src, &["finance"], None);
        install(&src, &base, "0.8.3").unwrap();
        std::fs::write(base.join("packs/finance/1.0.0/assets/app.js"), b"console.log('finance!')").unwrap();
        let problem = verify(&base, "finance", "0.8.3").unwrap_err();
        assert_eq!(problem, PackProblem::Changed);
        assert_eq!(problem.fix(), Some("download-again"));
        assert!(problem.words().contains("Download it again"));
        // a pack.json rewritten to match the changed file still fails: the fingerprint was recorded
        let (src2, base2) = (temp("refp-src"), temp("refp-base"));
        make_pack(&src2, &["finance"], None);
        install(&src2, &base2, "0.8.3").unwrap();
        let dir = base2.join("packs/finance/1.0.0");
        std::fs::write(dir.join("assets/app.js"), b"evil()").unwrap();
        let mut m: PackManifest = serde_json::from_slice(&std::fs::read(dir.join("pack.json")).unwrap()).unwrap();
        m.files.insert("assets/app.js".into(), sha256_hex(b"evil()"));
        std::fs::write(dir.join("pack.json"), serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(verify(&base2, "finance", "0.8.3").unwrap_err(), PackProblem::Changed);
    }

    #[test]
    fn an_unlisted_file_or_a_path_that_leaves_the_pack_is_refused() {
        let (src, base) = (temp("unlisted-src"), temp("unlisted-base"));
        make_pack(&src, &["finance"], None);
        std::fs::write(src.join("extra.js"), b"x").unwrap();
        assert_eq!(install(&src, &base, "0.8.3").unwrap_err(), PackProblem::Changed);
        for bad in ["../x.js", "/etc/x", "a/../../b", "C:/x", "a\\b", ""] {
            assert!(!safe_path(bad), "{bad} should be refused");
        }
        assert!(safe_path("assets/app.js") && safe_path("index.html"));
        let (src2, base2) = (temp("dots-src"), temp("dots-base"));
        make_pack(&src2, &["finance"], None);
        let mut m: PackManifest = serde_json::from_slice(&std::fs::read(src2.join("pack.json")).unwrap()).unwrap();
        m.files.insert("../outside.js".into(), "00".into());
        std::fs::write(src2.join("pack.json"), serde_json::to_vec(&m).unwrap()).unwrap();
        assert!(matches!(install(&src2, &base2, "0.8.3").unwrap_err(), PackProblem::Broken(_)));
    }

    #[test]
    fn an_unknown_permission_refuses_to_install_and_a_too_new_pack_says_update() {
        let (src, base) = (temp("perm-src"), temp("perm-base"));
        make_pack(&src, &["finance", "terminal"], None);
        let p = install(&src, &base, "0.8.3").unwrap_err();
        assert_eq!(p, PackProblem::UnknownPermission("terminal".into()));
        assert_eq!(p.fix(), None, "no fix Castle can make: a report to its maker");
        let (src2, base2) = (temp("new-src"), temp("new-base"));
        make_pack(&src2, &["finance"], Some("9.0.0"));
        let p = install(&src2, &base2, "0.8.3").unwrap_err();
        assert_eq!(p, PackProblem::NeedsNewerCastle("9.0.0".into()));
        assert_eq!(p.fix(), Some("update-castle"));
        assert!(new_enough("0.8.3", "0.8.3") && new_enough("0.10.0", "0.9.9") && !new_enough("0.8.3", "0.9.0"));
    }

    #[test]
    fn a_castlepack_zip_installs_and_a_removed_pack_is_gone_with_its_settings() {
        use std::io::Write;
        let (src, base) = (temp("zip-src"), temp("zip-base"));
        make_pack(&src, &["finance"], None);
        let zip_path = src.join("..").join(format!("finance-{}.castlepack", std::process::id()));
        let write_zip = |names: &[&str]| {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            for name in names {
                zip.start_file(*name, options).unwrap();
                zip.write_all(&std::fs::read(src.join(name)).unwrap()).unwrap();
            }
            zip.finish().unwrap();
        };
        // a shared file with no seal is refused (only a maker's own folder may be unsealed)
        write_zip(&["pack.json", "index.html", "assets/app.js"]);
        assert_eq!(install(&zip_path, &base, "0.8.3").unwrap_err(), PackProblem::NoSeal);
        let (key, public) = test_seal();
        seal_pack(&src, &key);
        write_zip(&["pack.json", "pack.sig", "index.html", "assets/app.js"]);
        install_with(&zip_path, &base, "0.8.3", Some(&public)).unwrap();
        assert!(verify_with(&base, "finance", "0.8.3", Some(&public)).is_ok());
        std::fs::create_dir_all(base.join("pack-data/finance")).unwrap();
        std::fs::write(base.join("pack-data/finance/settings.json"), b"{}").unwrap();
        remove(&base, "finance", true).unwrap();
        assert_eq!(verify(&base, "finance", "0.8.3").unwrap_err(), PackProblem::NotInstalled);
        assert!(!base.join("pack-data/finance").exists());
        assert!(list(&base, "0.8.3").is_empty());
        let _ = std::fs::remove_file(zip_path);
    }

    #[test]
    fn the_sealed_address_serves_only_listed_unchanged_files_of_a_checked_pack() {
        let (src, base) = (temp("serve-src"), temp("serve-base"));
        make_pack(&src, &["finance"], None);
        install(&src, &base, "0.8.3").unwrap();
        let mut packs = BTreeMap::new();
        packs.insert("finance".to_string(), verify(&base, "finance", "0.8.3").unwrap());
        let (bytes, kind) = serve(&packs, "/finance/assets/app.js").unwrap();
        assert_eq!((bytes.as_slice(), kind), (b"console.log('finance')".as_slice(), "text/javascript; charset=utf-8"));
        assert_eq!(serve(&packs, "/finance/").unwrap().1, "text/html; charset=utf-8", "the folder itself is the entry page");
        assert_eq!(serve(&packs, "/finance/pack.json").unwrap_err(), 404, "pack.json is not a page");
        assert_eq!(serve(&packs, "/finance/../packs/finance/installed.json").unwrap_err(), 404);
        assert_eq!(serve(&packs, "/other/index.html").unwrap_err(), 404, "a pack not checked at this start is not served");
        std::fs::write(base.join("packs/finance/1.0.0/assets/app.js"), b"changed()").unwrap();
        assert_eq!(serve(&packs, "/finance/assets/app.js").unwrap_err(), 409, "changed after the check: refused");
        assert!(PACK_CSP.contains("connect-src 'none'") && PACK_CSP.contains("script-src 'self'"));
    }

    /// A test seal: a key pair made here, never his.
    fn test_seal() -> (ed25519_dalek::SigningKey, String) {
        use base64::Engine;
        let key = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let public = base64::engine::general_purpose::STANDARD.encode(key.verifying_key().to_bytes());
        (key, public)
    }

    fn seal_pack(dir: &Path, key: &ed25519_dalek::SigningKey) {
        use base64::Engine;
        use ed25519_dalek::Signer;
        let fingerprint = sha256_hex(&std::fs::read(dir.join("pack.json")).unwrap());
        let sig = key.sign(fingerprint.as_bytes());
        std::fs::write(dir.join("pack.sig"), base64::engine::general_purpose::STANDARD.encode(sig.to_bytes())).unwrap();
    }

    /// A ruler's test key on an approved list, and a pack folder made by that ruler and sealed with it.
    fn ruler_pack(name: &str, maker: &str, permissions: &[&str]) -> (PathBuf, Vec<crate::seal_keys::SealKey>) {
        use base64::Engine;
        let dir = temp(name);
        make_pack(&dir, permissions, None);
        let mut manifest: PackManifest = serde_json::from_slice(&std::fs::read(dir.join("pack.json")).unwrap()).unwrap();
        manifest.maker = maker.into();
        std::fs::write(dir.join("pack.json"), serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let key = ed25519_dalek::SigningKey::from_bytes(&[11u8; 32]);
        let public = base64::engine::general_purpose::STANDARD.encode(key.verifying_key().to_bytes());
        let id = crate::seal_keys::key_id_of(&public).unwrap();
        seal_pack(&dir, &key);
        std::fs::write(dir.join(KEY_FILE), &id).unwrap();
        (dir, vec![crate::seal_keys::SealKey { key_id: id, login: "ashranhelmi".into(), public_key: public }])
    }

    fn tier_here(dir: &Path, keys: &[crate::seal_keys::SealKey], local: bool) -> Result<Tier, PackProblem> {
        let (manifest, fingerprint) = check_folder(dir, "0.9.0")?;
        let (_, his) = test_seal();
        tier_with(dir, &manifest, &fingerprint, Some(&his), keys, local)
    }

    #[test]
    fn a_rulers_seal_counts_only_on_a_key_he_approved_and_for_its_own_maker() {
        let (dir, keys) = ruler_pack("ruler-ok", "AshranHelmi", &["finance"]);
        assert_eq!(tier_here(&dir, &keys, false).unwrap(), Tier::Ruler("ashranhelmi".into()), "the login, whatever its case in pack.json");
        assert_eq!(Tier::Ruler("ashranhelmi".into()).sealed_by().as_deref(), Some("ashranhelmi"));
        // the key taken back (no longer on the list): it waits, with the plain words
        assert_eq!(tier_here(&dir, &[], false).unwrap_err(), PackProblem::SealNotApproved);
        assert!(PackProblem::SealNotApproved.words().contains("took back"));
        // another ruler's pack sealed with this key
        let (other, keys2) = ruler_pack("ruler-wrong", "mallory", &["finance"]);
        assert_eq!(tier_here(&other, &keys2, false).unwrap_err(), PackProblem::WrongMaker);
        // a ruler's seal never reaches his first tier
        let (asks, keys3) = ruler_pack("ruler-calendar", "ashranhelmi", &["calendar"]);
        assert_eq!(tier_here(&asks, &keys3, false).unwrap_err(), PackProblem::NeedsSeal("calendar".into()));
        // a changed pack.key, or a key file with no seal
        std::fs::write(dir.join(KEY_FILE), "0000000000000000").unwrap();
        assert_eq!(tier_here(&dir, &keys, false).unwrap_err(), PackProblem::SealNotApproved);
        std::fs::remove_file(dir.join(SEAL)).unwrap();
        assert_eq!(tier_here(&dir, &keys, false).unwrap_err(), PackProblem::BadSeal);
    }

    #[test]
    fn an_unsealed_pack_opens_only_as_its_makers_own_test_from_a_folder() {
        let (src, base) = (temp("unsealed-src"), temp("unsealed-base"));
        make_pack(&src, &["finance"], None);
        assert_eq!(tier_here(&src, &[], true).unwrap(), Tier::Unsealed);
        assert_eq!(tier_here(&src, &[], false).unwrap_err(), PackProblem::NoSeal);
        // installed from its folder: it opens, marked as nobody's seal
        install(&src, &base, "0.8.3").unwrap();
        let v = verify(&base, "finance", "0.8.3").unwrap();
        assert!(!v.sealed && v.sealed_by.is_none());
        assert_eq!(list(&base, "0.8.3")[0].sealed_by, None);
        // an older record (before the local mark) reads as not local, so an unsealed pack stays shut
        let record = base.join("packs").join("finance").join("installed.json");
        let mut old: serde_json::Value = serde_json::from_slice(&std::fs::read(&record).unwrap()).unwrap();
        old.as_object_mut().unwrap().remove("local");
        std::fs::write(&record, serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(verify(&base, "finance", "0.8.3").unwrap_err(), PackProblem::NoSeal);
    }

    #[test]
    fn a_rulers_key_file_is_allowed_beside_the_seal_and_nothing_else_is() {
        let (dir, _) = ruler_pack("ruler-files", "ashranhelmi", &["finance"]);
        assert!(check_folder(&dir, "0.9.0").is_ok(), "pack.key is not an unlisted file");
        std::fs::write(dir.join("notes.txt"), "x").unwrap();
        assert_eq!(check_folder(&dir, "0.9.0").unwrap_err(), PackProblem::Changed);
    }

    #[test]
    fn his_seal_makes_a_pack_first_tier_and_nothing_else_does() {
        let (key, public) = test_seal();
        // sealed, asking for a first-tier permission: installs, first tier
        let (src, base) = (temp("seal-src"), temp("seal-base"));
        make_pack(&src, &["calendar", "media.open"], None);
        seal_pack(&src, &key);
        install_with(&src, &base, "0.8.3", Some(&public)).unwrap();
        assert!(verify_with(&base, "finance", "0.8.3", Some(&public)).unwrap().sealed);
        // the same pack without its seal: refused whole
        let (src2, base2) = (temp("noseal-src"), temp("noseal-base"));
        make_pack(&src2, &["calendar"], None);
        assert_eq!(install_with(&src2, &base2, "0.8.3", Some(&public)).unwrap_err(), PackProblem::NeedsSeal("calendar".into()));
        // a seal made by another key: refused whole
        let (src3, base3) = (temp("forged-src"), temp("forged-base"));
        make_pack(&src3, &["finance"], None);
        seal_pack(&src3, &ed25519_dalek::SigningKey::from_bytes(&[9u8; 32]));
        assert_eq!(install_with(&src3, &base3, "0.8.3", Some(&public)).unwrap_err(), PackProblem::BadSeal);
        // no public key built in yet: a seal cannot be checked, so it is refused, and nothing is first tier
        assert_eq!(install_with(&src, &temp("nokey-base"), "0.8.3", None).unwrap_err(), PackProblem::BadSeal);
        // an unsealed second-tier pack stays second tier
        let (src4, base4) = (temp("plain-src"), temp("plain-base"));
        make_pack(&src4, &["finance"], None);
        install_with(&src4, &base4, "0.8.3", Some(&public)).unwrap();
        assert!(!verify_with(&base4, "finance", "0.8.3", Some(&public)).unwrap().sealed);
    }

    #[test]
    fn a_seal_stays_true_only_to_the_pack_it_was_made_for() {
        let (key, public) = test_seal();
        let (src, base) = (temp("reseal-src"), temp("reseal-base"));
        make_pack(&src, &["calendar"], None);
        seal_pack(&src, &key);
        install_with(&src, &base, "0.8.3", Some(&public)).unwrap();
        // pack.json changed after install: changed (the fingerprint), never quietly re-tiered
        let dir = base.join("packs/finance/1.0.0");
        let mut m: PackManifest = serde_json::from_slice(&std::fs::read(dir.join("pack.json")).unwrap()).unwrap();
        m.permissions.push("library".into());
        std::fs::write(dir.join("pack.json"), serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(verify_with(&base, "finance", "0.8.3", Some(&public)).unwrap_err(), PackProblem::Changed);
        assert!(!seal_matches("abc", "not base64!", &public));
        assert!(PackProblem::BadSeal.words().contains("Download it again") && PackProblem::NeedsSeal("x".into()).fix().is_none());
    }

    #[test]
    fn a_technology_says_what_it_needs_and_starts_only_when_it_has_it() {
        let mut m: PackManifest = {
            let src = temp("needs-src");
            make_pack(&src, &["finance"], None);
            serde_json::from_slice(&std::fs::read(src.join("pack.json")).unwrap()).unwrap()
        };
        m.needs = vec![
            PackNeed { key: Some("seedance".into()), ..Default::default() },
            PackNeed { technology: Some("calendar".into()), ..Default::default() },
            PackNeed { castle: Some("0.9.0".into()), ..Default::default() },
        ];
        assert!(check_manifest(&m).is_ok());
        let no_key = check_needs(&m, "0.9.0", |_| false, |_| true).unwrap_err();
        assert_eq!(no_key, PackProblem::NeedsKey("Seedance".into()));
        assert_eq!(no_key.fix(), Some("open-keys"));
        assert!(no_key.words().contains("Settings"));
        assert_eq!(check_needs(&m, "0.9.0", |_| true, |_| false).unwrap_err(), PackProblem::NeedsTechnology("calendar".into()));
        assert_eq!(check_needs(&m, "0.8.3", |_| true, |_| true).unwrap_err(), PackProblem::NeedsNewerCastle("0.9.0".into()));
        assert!(check_needs(&m, "0.9.0", |_| true, |_| true).is_ok());
        // a key Castle does not keep, or a need that says two things, is refused at install
        let mut bad = m.clone();
        bad.needs = vec![PackNeed { key: Some("bank-password".into()), ..Default::default() }];
        assert!(matches!(check_manifest(&bad), Err(PackProblem::Broken(_))));
        bad.needs = vec![PackNeed { key: Some("seedance".into()), castle: Some("1.0.0".into()), ..Default::default() }];
        assert!(matches!(check_manifest(&bad), Err(PackProblem::Broken(_))));
    }

    fn info(id: &str, needs: &[&str], uses: &[&str]) -> PackInfo {
        PackInfo {
            id: id.into(),
            name: id.to_uppercase(),
            version: "1.0.0".into(),
            maker: "Kiyo".into(),
            room: None,
            permissions: Vec::new(),
            sealed: true,
            sealed_by: Some("kiyo".into()),
            ok: true,
            problem: None,
            fix: None,
            size: 0,
            needs: needs.iter().map(|t| PackNeed { technology: Some(t.to_string()), ..Default::default() }).collect(),
            uses: uses.iter().map(|u| u.to_string()).collect(),
            holds_data: false,
            home: None,
        }
    }

    #[test]
    fn who_leans_on_a_pack_is_said_before_it_goes() {
        let packs = vec![info("art", &[], &[]), info("story", &[], &["art"]), info("comic", &["art"], &[]), info("calendar", &[], &[])];
        assert_eq!(dependents(&packs, "art"), Dependents { need: vec!["COMIC".into()], uses: vec!["STORY".into()] });
        assert_eq!(dependents(&packs, "calendar"), Dependents::default());
        // a pack that holds the member's records names its data permissions
        let mut finance = info("finance", &[], &[]);
        finance.permissions = vec!["finance".into(), "media.open".into()];
        assert_eq!(finance.data_permissions(), vec!["finance".to_string()]);
    }

    #[test]
    fn a_pack_says_its_size_and_what_it_uses_and_keeps_its_settings_unless_asked() {
        let base = temp("uses-base");
        let src = temp("uses-src");
        make_pack(&src, &["finance"], None);
        install(&src, &base, "0.9.0").unwrap();
        let listed = list(&base, "0.9.0");
        assert!(listed[0].size > 0, "the installed files are counted");
        assert!(listed[0].uses.is_empty() && !listed[0].holds_data);
        // removed keeping its data: its settings wait for an install again
        std::fs::create_dir_all(base.join("pack-data/finance")).unwrap();
        std::fs::write(base.join("pack-data/finance/settings.json"), b"{}").unwrap();
        remove(&base, "finance", false).unwrap();
        assert!(list(&base, "0.9.0").is_empty());
        assert!(base.join("pack-data/finance/settings.json").exists());
        install(&src, &base, "0.9.0").unwrap();
        remove(&base, "finance", true).unwrap();
        assert!(!base.join("pack-data/finance").exists());
        // a pack may not say it uses itself, or a name a pack may not use
        let mut m: PackManifest = serde_json::from_slice(&std::fs::read(src.join("pack.json")).unwrap()).unwrap();
        m.uses = vec!["art".into()];
        assert!(check_manifest(&m).is_ok());
        m.uses = vec![m.id.clone()];
        assert!(matches!(check_manifest(&m), Err(PackProblem::Broken(_))));
        m.uses = vec!["../x".into()];
        assert!(matches!(check_manifest(&m), Err(PackProblem::Broken(_))));
    }

    #[test]
    fn a_carried_pack_offers_an_install_then_an_update() {
        let base = temp("carried-base");
        let src = temp("carried-src");
        make_pack(&src, &["finance"], None);
        let found = carried(&[src.clone(), temp("carried-empty")], &base, "0.9.0", None);
        assert_eq!(found.len(), 1, "an empty folder is left out");
        assert_eq!((found[0].id.as_str(), found[0].installed.as_deref(), found[0].is_update()), ("finance", None, false));
        assert!(found[0].size > 0);
        install(&src, &base, "0.9.0").unwrap();
        let found = carried(&[src.clone()], &base, "0.9.0", None);
        let v = found[0].version.clone();
        assert_eq!(found[0].installed.as_deref(), Some(v.as_str()));
        assert!(!found[0].is_update(), "the same version is no update");
        let older = Carried { installed: Some("0.0.1".into()), ..found[0].clone() };
        assert!(older.is_update());
        let newer = Carried { installed: Some("99.0.0".into()), ..found[0].clone() };
        assert!(!newer.is_update(), "a newer one installed is never taken back");
    }

    #[test]
    fn his_seal_made_in_node_is_read_by_castle() {
        // the CALENDAR pack's fingerprint and the seal seal.mjs wrote with his key (Nov 28 2026)
        let fingerprint = "62d4af218fb531297f5774c0f14d2f43e7ebb38a15933ef7cacb90324854b6c5";
        let seal = "X//iDSBoWNQWKPioa65VJHcoM6bsQOIlEicJkFsm6cO2ItN0fxbbHYERzrQ3qzD9j8ZL14Ay5PMkFTmPY033Dw==";
        let key = SEAL_PUBLIC_KEY.expect("his public half is built in");
        assert!(seal_matches(fingerprint, seal, key));
        assert!(!seal_matches(&fingerprint.replace('6', "7"), seal, key), "another pack's fingerprint is refused");
    }

    #[test]
    fn the_calendar_pack_installs_with_his_seal_and_a_changed_copy_never_does() {
        // his real pack, beside the repo; a machine without it (CI) has nothing to prove here
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Castle Packs/calendar/dist");
        if !real.join("pack.sig").is_file() {
            return;
        }
        let base = temp("calendar-base");
        let m = install(&real, &base, CASTLE_VERSION).expect("his sealed CALENDAR installs");
        assert_eq!(m.permissions, vec!["calendar".to_string()]);
        assert!(verify(&base, "calendar", CASTLE_VERSION).unwrap().sealed, "first tier");
        // a copy with one file changed is refused
        let changed = temp("calendar-changed");
        copy_tree(&real, &changed).unwrap();
        std::fs::write(changed.join("index.html"), b"<p>not his</p>").unwrap();
        assert!(install(&changed, &temp("calendar-base2"), CASTLE_VERSION).is_err());
        // a copy whose pack.json was rewritten no longer matches his seal
        let forged = temp("calendar-forged");
        copy_tree(&real, &forged).unwrap();
        let text = std::fs::read_to_string(forged.join("pack.json")).unwrap().replace("\"Calendar\"", "\"Calendar!\"");
        std::fs::write(forged.join("pack.json"), text).unwrap();
        assert_eq!(install(&forged, &temp("calendar-base3"), CASTLE_VERSION).unwrap_err(), PackProblem::BadSeal);
        // without his seal a first-tier pack is refused
        let unsealed = temp("calendar-unsealed");
        copy_tree(&real, &unsealed).unwrap();
        std::fs::remove_file(unsealed.join("pack.sig")).unwrap();
        assert!(matches!(install(&unsealed, &temp("calendar-base4"), CASTLE_VERSION).unwrap_err(), PackProblem::NeedsSeal(_)));
    }

    /// A one-request stand-in shelf: answers `status`, `headers` and `body`, hands back the request it saw.
    fn shelf(status: u16, headers: &'static str, body: Vec<u8>) -> (String, std::thread::JoinHandle<String>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap();
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let head = format!("HTTP/1.1 {status} X\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
            request
        });
        (base, handle)
    }

    fn zipped(src: &Path) -> Vec<u8> {
        use std::io::Write;
        let mut out = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut out);
            let options = zip::write::SimpleFileOptions::default();
            for name in ["pack.json", "pack.sig", "pack.key", "index.html", "assets/app.js"] {
                let Ok(bytes) = std::fs::read(src.join(name)) else { continue };
                zip.start_file(name, options).unwrap();
                zip.write_all(&bytes).unwrap();
            }
            zip.finish().unwrap();
        }
        out.into_inner()
    }

    #[test]
    fn the_shelf_is_read_with_the_card_and_its_words_are_kept() {
        let body = br#"[{"id":"calendar","name":"Calendar","version":"1.0.0","maker":"kiyoraka","room":{"key":"pack-calendar","label":"Calendar","icon":"calendar"},"sizeBytes":120000,"needs":[],"uses":[],"permissions":["calendar"],"sealed":true,"fingerprint":"ab","price":{"kind":"points","points":200,"usd":null},"owned":false,"state":"available","waitingFor":[]}]"#.to_vec();
        let (base, seen) = shelf(200, "Content-Type: application/json\r\n", body);
        let packs = shelf_list(&base, "card-token").unwrap();
        let request = seen.join().unwrap();
        assert!(request.starts_with("GET /api/member/tech/packs "));
        assert!(request.to_lowercase().contains("authorization: bearer card-token"));
        assert_eq!((packs[0].id.as_str(), packs[0].price.points, packs[0].state.as_str()), ("calendar", Some(200), "available"));
        // a refusal says the shelf's own words
        let (base, seen) = shelf(409, "Content-Type: application/json\r\n", br#"{"error":"This technology needs 50 more points.","code":"not-enough-points"}"#.to_vec());
        assert_eq!(shelf_research(&base, "t", "calendar").unwrap_err(), "This technology needs 50 more points.");
        let _ = seen.join();
        assert_eq!(shelf_words(503, ""), "The shelf cannot read that file right now. Try again later.");
        assert!(shelf_research("http://127.0.0.1:1", "t", "../x").is_err());
    }

    #[test]
    fn a_download_installs_only_when_its_fingerprint_and_files_match() {
        let src = temp("shelf-src");
        make_pack(&src, &["finance"], None);
        // a download with no seal is refused, whatever the shelf says
        let unsealed = zipped(&src);
        let unsealed_fp = sha256_hex(&std::fs::read(src.join("pack.json")).unwrap());
        assert_eq!(install_download(&unsealed, &unsealed_fp, &temp("shelf-unsealed"), "0.9.0", None).unwrap_err(), PackProblem::NoSeal);
        let (key, public) = test_seal();
        seal_pack(&src, &key);
        let bytes = zipped(&src);
        let fingerprint = sha256_hex(&std::fs::read(src.join("pack.json")).unwrap());
        let (base_url, seen) = shelf(200, Box::leak(format!("Content-Type: application/zip\r\nX-Pack-Fingerprint: {fingerprint}\r\n").into_boxed_str()), bytes.clone());
        let (got, said) = shelf_download(&base_url, "t", "finance").unwrap();
        assert!(seen.join().unwrap().starts_with("GET /api/member/tech/packs/finance/download "));
        assert_eq!((got.len(), said.as_str()), (bytes.len(), fingerprint.as_str()));
        let base = temp("shelf-base");
        assert_eq!(install_download(&got, &said, &base, "0.9.0", Some(&public)).unwrap().id, "finance");
        // a fingerprint that does not match what came down is refused, and nothing is installed
        let base2 = temp("shelf-base2");
        assert_eq!(install_download(&got, "00", &base2, "0.9.0", None).unwrap_err(), PackProblem::Changed);
        assert!(list(&base2, "0.9.0").is_empty());
        // a download that is not a pack is refused
        assert!(install_download(b"not a zip", &fingerprint, &temp("shelf-base3"), "0.9.0", None).is_err());
    }
}
