//! HOME's PET card: which pet the member chose and the ones they made, in pets.json beside the settings. The page draws
//! them (pet.js); here they are only kept, whole, and checked before they are written.

use crate::settings::SettingsStore;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::{AppHandle, Manager};

const FILE: &str = "pets.json";
/// The most pets a member keeps, and the longest a picture may be as text (the page makes it 256 px first).
const OWN_MAX: usize = 12;
const PICTURE_MAX: usize = 700_000;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OwnPet {
    pub id: String,
    pub name: String,
    pub shape: String,
    pub pattern: String,
    pub tails: u8,
    pub coat: String,
    pub pale: String,
    pub marks: String,
    pub eye: String,
    pub glow: bool,
    /// A picture of the member's own instead of a drawn pet: a data URL, or empty.
    pub picture: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Pets {
    /// One of Castle's pets (pet.js PETS) or the id of one of `own`.
    pub kind: String,
    pub own: Vec<OwnPet>,
}

impl Default for Pets {
    fn default() -> Self {
        Self { kind: "black".into(), own: Vec::new() }
    }
}

/// What may be kept: short plain words, colours as #rrggbb, one to nine tails, a small still picture. The page draws a
/// missing or strange value as its own default, so those are emptied, not refused.
fn checked(mut pets: Pets) -> Result<Pets, String> {
    if pets.own.len() > OWN_MAX {
        return Err(format!("You have {OWN_MAX} pets of your own already. Remove one first."));
    }
    let word = |s: &str| s.len() <= 32 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ' ');
    let mut ids = std::collections::HashSet::new();
    for pet in &mut pets.own {
        if pet.id.is_empty() || !word(&pet.id) || !ids.insert(pet.id.clone()) {
            return Err("That pet could not be kept.".into());
        }
        let picture = pet.picture.as_str();
        let still = ["data:image/webp;base64,", "data:image/png;base64,"].iter().find_map(|kind| picture.strip_prefix(kind));
        if !picture.is_empty() && !still.is_some_and(|b| b.bytes().all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c))) {
            return Err("That picture could not be kept.".into());
        }
        if picture.len() > PICTURE_MAX {
            return Err("That picture is too large to keep.".into());
        }
        pet.name = pet.name.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(24).collect::<String>().trim_end().into();
        pet.tails = pet.tails.clamp(1, 9);
        for colour in [&mut pet.coat, &mut pet.pale, &mut pet.marks, &mut pet.eye] {
            if colour.len() != 7 || !colour.starts_with('#') || !colour[1..].bytes().all(|c| c.is_ascii_hexdigit()) {
                colour.clear();
            }
        }
        for text in [&mut pet.shape, &mut pet.pattern] {
            if !word(text) {
                text.clear();
            }
        }
    }
    if !word(&pets.kind) {
        pets.kind = Pets::default().kind;
    }
    Ok(pets)
}

/// None kept yet is the black cat. A file that cannot be read now is an error, so the page never writes over it; a damaged
/// one, or one Castle would not have written, is put aside (never over an older one) and the member starts again.
fn read(folder: &Path) -> Result<Pets, String> {
    let file = folder.join(FILE);
    let text = match std::fs::read(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Pets::default()),
        Err(e) => return Err(format!("Your pets could not be read: {e}")),
    };
    match serde_json::from_slice(&text).ok().and_then(|pets| checked(pets).ok()) {
        Some(pets) => Ok(pets),
        None => {
            let aside = (1..).map(|n| folder.join(format!("pets.damaged-{n}.json"))).find(|p| !p.exists()).unwrap_or_default();
            std::fs::rename(&file, aside).map_err(|e| format!("Your pets could not be read: {e}"))?;
            Ok(Pets::default())
        }
    }
}

/// Written whole beside it first, so a half-written file is never read.
fn write(folder: &Path, pets: Pets) -> Result<Pets, String> {
    let pets = checked(pets)?;
    let part = folder.join("pets.part");
    let cannot = |e: std::io::Error| format!("Your pets could not be saved: {e}");
    std::fs::write(&part, serde_json::to_vec(&pets).map_err(|e| e.to_string())?).map_err(cannot)?;
    std::fs::rename(&part, folder.join(FILE)).map_err(cannot)?;
    Ok(pets)
}

#[tauri::command]
pub async fn pet_read(app: AppHandle) -> Result<Pets, String> {
    let folder = app.state::<SettingsStore>().folder();
    tauri::async_runtime::spawn_blocking(move || read(&folder)).await.map_err(|_| "Your pets could not be read.".to_string())?
}

#[tauri::command]
pub async fn pet_save(app: AppHandle, pets: Pets) -> Result<Pets, String> {
    let folder = app.state::<SettingsStore>().folder();
    tauri::async_runtime::spawn_blocking(move || write(&folder, pets)).await.map_err(|_| "Your pets could not be saved.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("castle-pet-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }
    fn yuki() -> OwnPet {
        OwnPet { id: "own-1".into(), name: "Yuki".into(), shape: "fox".into(), pattern: "shrine marks".into(), tails: 5, coat: "#9fc9ff".into(), pale: "#ffffff".into(), marks: "#5b3fa8".into(), eye: "#ffc44d".into(), glow: true, picture: String::new() }
    }
    fn with(pet: OwnPet) -> Pets {
        Pets { kind: "own-1".into(), own: vec![pet] }
    }

    #[test]
    fn the_first_pet_is_the_black_cat_and_a_made_one_comes_back_whole() {
        let folder = temp("keep");
        assert_eq!(read(&folder).unwrap(), Pets::default());
        assert_eq!(write(&folder, with(yuki())).unwrap(), with(yuki()));
        assert_eq!(read(&folder).unwrap(), with(yuki()));
        assert!(!folder.join("pets.part").exists());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_damaged_file_is_put_aside_and_one_that_cannot_be_read_is_an_error() {
        let folder = temp("damaged");
        std::fs::write(folder.join(FILE), "{ half").unwrap();
        assert_eq!(read(&folder).unwrap(), Pets::default());
        std::fs::write(folder.join(FILE), r#"{"kind":"black","own":[{"id":"a","picture":"https://example.com/a.png"}]}"#).unwrap();
        assert_eq!(read(&folder).unwrap(), Pets::default(), "a picture from elsewhere is never shown");
        assert_eq!(std::fs::read_to_string(folder.join("pets.damaged-1.json")).unwrap(), "{ half");
        assert!(folder.join("pets.damaged-2.json").exists());
        std::fs::create_dir(folder.join(FILE)).unwrap();
        assert!(read(&folder).is_err());
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn strange_values_are_emptied_and_only_small_still_pictures_are_kept() {
        let odd = checked(with(OwnPet { name: "  Kuro\n the very long name of a cat  ".into(), tails: 40, coat: "red;}".into(), eye: "#12é45".into(), shape: "<b>".into(), ..yuki() })).unwrap();
        let pet = &odd.own[0];
        assert_eq!((pet.name.as_str(), pet.tails, pet.coat.as_str(), pet.eye.as_str(), pet.shape.as_str()), ("Kuro the very long name", 9, "", "", ""));
        let picture = |p: String| checked(with(OwnPet { picture: p, ..yuki() }));
        assert!(picture("data:image/webp;base64,AAAA+/==".into()).is_ok());
        for bad in ["https://example.com/a.png", "data:image/svg+xml;base64,AAAA", "data:image/png;base64,\"onload"] {
            assert!(picture(bad.into()).is_err(), "{bad}");
        }
        assert!(picture(format!("data:image/png;base64,{}", "A".repeat(PICTURE_MAX))).is_err());
    }

    #[test]
    fn twelve_of_their_own_at_most_each_with_its_own_id() {
        let many = |n: usize| Pets { kind: "black".into(), own: (0..n).map(|i| OwnPet { id: format!("own-{i}"), ..yuki() }).collect() };
        assert!(checked(many(OWN_MAX)).is_ok());
        assert!(checked(many(OWN_MAX + 1)).is_err());
        assert!(checked(Pets { own: vec![yuki(), yuki()], ..Pets::default() }).is_err());
        assert_eq!(checked(Pets { kind: "../x".into(), own: vec![] }).unwrap().kind, "black");
    }
}
