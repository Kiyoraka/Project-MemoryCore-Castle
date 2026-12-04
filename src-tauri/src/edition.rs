//! Which Castle this build is. The public Castle is the default; a client edition ("MemoryCore
//! Castle <Name>") is the same code built with its own values, given at build time and never kept
//! in this repo (the repo is public): the edition's definition lives in the Portfolio, and its
//! private build passes it in as `CASTLE_EDITION_*` (scripts/edition-build.mjs).
//!
//! ```text
//!  CASTLE_EDITION_SLUG     izwan                         (empty or unset: the public Castle)
//!  CASTLE_EDITION_NAME     MemoryCore Castle Izwan       window title, data folders, start-up and uninstall names
//!  CASTLE_EDITION_ID       com.memorycore.castle.izwan   settings folder, keyring service (key.rs)
//!  CASTLE_EDITION_SCHEME   memorycore-castle-izwan       the notification address
//!  CASTLE_EDITION_FEED     https://.../latest.json       its own update feed (the overlay carries it too)
//!  CASTLE_EDITION_COLOURS  #1d2433,#c9a24b               for the sign-in gate
//! ```
//!
//! Every name two Castles on one computer would otherwise share comes from here, so an edition
//! installs beside the public Castle and never reads its settings, keys or data.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edition {
    /// empty for the public Castle
    pub slug: &'static str,
    pub product_name: &'static str,
    pub identifier: &'static str,
    pub scheme: &'static str,
    pub feed: Option<&'static str>,
    pub colours: Option<&'static str>,
}

/// The public Castle: these values are the ones every installed Castle already uses.
pub const PUBLIC: Edition = Edition {
    slug: "",
    product_name: "MemoryCore Castle",
    identifier: "com.memorycore.castle",
    scheme: "memorycore-castle",
    feed: None,
    colours: None,
};

/// A build value, or the public one when it is missing or empty.
const fn pick(value: Option<&'static str>, public: &'static str) -> &'static str {
    match value {
        Some(v) if !v.is_empty() => v,
        _ => public,
    }
}

const fn some(value: Option<&'static str>) -> Option<&'static str> {
    match value {
        Some(v) if !v.is_empty() => Some(v),
        _ => None,
    }
}

/// This build's edition.
pub const CURRENT: Edition = Edition {
    slug: pick(option_env!("CASTLE_EDITION_SLUG"), PUBLIC.slug),
    product_name: pick(option_env!("CASTLE_EDITION_NAME"), PUBLIC.product_name),
    identifier: pick(option_env!("CASTLE_EDITION_ID"), PUBLIC.identifier),
    scheme: pick(option_env!("CASTLE_EDITION_SCHEME"), PUBLIC.scheme),
    feed: some(option_env!("CASTLE_EDITION_FEED")),
    colours: some(option_env!("CASTLE_EDITION_COLOURS")),
};

pub fn current() -> &'static Edition {
    &CURRENT
}

impl Edition {
    pub fn is_public(&self) -> bool {
        self.slug.is_empty()
    }

    /// An edition opens to its sign-in gate; the public Castle never does.
    pub fn gate(&self) -> bool {
        !self.is_public()
    }

    /// The folder name under AppData / LocalAppData for its own data (the database, Node, models).
    pub fn data_folder(&self) -> &'static str {
        self.product_name
    }

    /// The main window's title (the running Castle is found by it).
    pub fn window_title(&self) -> &'static str {
        self.product_name
    }

    /// A second window's title: "MemoryCore Castle - World".
    pub fn window_title_of(&self, what: &str) -> String {
        format!("{} - {what}", self.product_name)
    }

    /// The Sentinel's scheduled-task folder: "MemoryCore Castle Sentinel".
    pub fn sentinel_tasks(&self) -> String {
        format!("{} Sentinel", self.product_name)
    }

    /// The same folder as Windows lists it, lower-case between backslashes: "\memorycore castle sentinel\".
    pub fn sentinel_tasks_path(&self) -> String {
        format!("\\{}\\", self.sentinel_tasks().to_lowercase())
    }

    /// "memorycore-castle://"
    pub fn address_prefix(&self) -> String {
        format!("{}://", self.scheme)
    }
}

/// What the page needs to know of the edition.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EditionInfo {
    pub slug: String,
    pub name: String,
    pub public: bool,
    pub gate: bool,
    pub colours: Option<String>,
}

pub fn info(edition: &Edition) -> EditionInfo {
    EditionInfo {
        slug: edition.slug.into(),
        name: edition.product_name.into(),
        public: edition.is_public(),
        gate: edition.gate(),
        colours: edition.colours.map(str::to_string),
    }
}

/// This build's edition, for the page (the title bar, About, the sign-in gate).
#[tauri::command]
pub fn edition_info() -> EditionInfo {
    info(current())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_public_castle_keeps_every_name_it_already_has() {
        assert_eq!(PUBLIC.product_name, "MemoryCore Castle");
        assert_eq!(PUBLIC.identifier, "com.memorycore.castle");
        assert_eq!(crate::key::SERVICE, "com.memorycore.castle", "the keyring service is the identifier");
        assert_eq!(PUBLIC.scheme, "memorycore-castle");
        assert_eq!(PUBLIC.address_prefix(), "memorycore-castle://");
        assert_eq!(PUBLIC.data_folder(), "MemoryCore Castle");
        assert_eq!(PUBLIC.window_title(), "MemoryCore Castle");
        assert_eq!(PUBLIC.window_title_of("World"), "MemoryCore Castle - World");
        assert_eq!(PUBLIC.sentinel_tasks(), "MemoryCore Castle Sentinel");
        assert_eq!(PUBLIC.sentinel_tasks_path(), "\\memorycore castle sentinel\\");
        assert!(PUBLIC.is_public() && !PUBLIC.gate());
    }

    #[test]
    fn a_test_build_is_the_public_castle_and_matches_tauri_conf() {
        // the suite runs without CASTLE_EDITION_*: every value is the public one
        assert_eq!(*current(), PUBLIC);
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["identifier"].as_str(), Some(PUBLIC.identifier));
        assert_eq!(conf["productName"].as_str(), Some(PUBLIC.product_name));
        assert_eq!(conf["app"]["windows"][0]["title"].as_str(), Some(PUBLIC.window_title()));
    }

    #[test]
    fn an_edition_has_its_own_names_everywhere() {
        let izwan = Edition {
            slug: "izwan",
            product_name: "MemoryCore Castle Izwan",
            identifier: "com.memorycore.castle.izwan",
            scheme: "memorycore-castle-izwan",
            feed: Some("https://example.test/izwan/latest.json"),
            colours: Some("#1d2433,#c9a24b"),
        };
        assert!(!izwan.is_public() && izwan.gate());
        assert_eq!(izwan.data_folder(), "MemoryCore Castle Izwan");
        assert_eq!(izwan.sentinel_tasks_path(), "\\memorycore castle izwan sentinel\\");
        assert_eq!(izwan.address_prefix(), "memorycore-castle-izwan://");
        assert_ne!(izwan.address_prefix(), PUBLIC.address_prefix());
        let page = info(&izwan);
        assert_eq!((page.slug.as_str(), page.name.as_str(), page.public, page.gate), ("izwan", "MemoryCore Castle Izwan", false, true));
        assert_eq!(page.colours.as_deref(), Some("#1d2433,#c9a24b"));
    }
}
