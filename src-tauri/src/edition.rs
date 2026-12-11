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
//!  CASTLE_EDITION_DB_HOST  db-mysql-....ondigitalocean.com   an edition with its own database: where its
//!  CASTLE_EDITION_DB_PORT  25060                          people sign in (all three, or none). Only the
//!  CASTLE_EDITION_DB_NAME  edition                        address: no user or password is ever built in
//!  CASTLE_EDITION_DB_CA    -----BEGIN CERTIFICATE-----... the database's own public certificate (optional)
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
    /// An edition with its own database: its people sign in there (docs/editions.md).
    pub db: Option<DbDoor>,
}

/// Where an edition's own database answers. The address only: each person signs in with their own
/// account, so no user or password is ever part of a build.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DbDoor {
    pub host: &'static str,
    /// as built; read through `port()`
    pub port_text: &'static str,
    pub name: &'static str,
    /// the database's own public CA (PEM), when its certificate is not signed by a public one
    pub ca: Option<&'static str>,
    /// false only for a door on this PC (a local demo database); every real door is TLS
    pub tls: bool,
}

impl DbDoor {
    /// The port, or MySQL's own when the built value is not a port.
    pub fn port(&self) -> u16 {
        self.port_text.parse().ok().filter(|p| *p > 0).unwrap_or(3306)
    }
}

/// The public Castle: these values are the ones every installed Castle already uses.
pub const PUBLIC: Edition = Edition {
    slug: "",
    product_name: "MemoryCore Castle",
    identifier: "com.memorycore.castle",
    scheme: "memorycore-castle",
    feed: None,
    colours: None,
    db: None,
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

/// A built "0" (the door file's `tls: false`, allowed only for localhost by edition-tools.mjs).
const fn is_zero(value: Option<&'static str>) -> bool {
    match value {
        Some(v) => v.len() == 1 && v.as_bytes()[0] == b'0',
        None => false,
    }
}

/// The rooms this edition ships (the door file's `rooms`, comma separated), or none for every room.
pub const BUILT_ROOMS: Option<&'static str> = some(option_env!("CASTLE_EDITION_ROOMS"));

/// Whether this build ships a room: every room when the build names none.
pub fn ships_room(id: &str) -> bool {
    BUILT_ROOMS.map_or(true, |list| list.split(',').any(|r| r.trim() == id))
}

/// The database door when all three values were built in, else none (a half door is no door).
const fn door(host: Option<&'static str>, port: Option<&'static str>, name: Option<&'static str>, ca: Option<&'static str>, tls: Option<&'static str>) -> Option<DbDoor> {
    match (some(host), some(port), some(name)) {
        (Some(host), Some(port_text), Some(name)) => Some(DbDoor { host, port_text, name, ca: some(ca), tls: !is_zero(tls) }),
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
    db: door(option_env!("CASTLE_EDITION_DB_HOST"), option_env!("CASTLE_EDITION_DB_PORT"), option_env!("CASTLE_EDITION_DB_NAME"), option_env!("CASTLE_EDITION_DB_CA"), option_env!("CASTLE_EDITION_DB_TLS")),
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

    /// How its people get in: "public" (no gate), "portfolio" (Google through the Portfolio) or
    /// "database" (an edition with its own database: email and password there, Google for its CEO).
    pub fn door(&self) -> &'static str {
        if self.is_public() {
            "public"
        } else if self.db.is_some() {
            "database"
        } else {
            "portfolio"
        }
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
    /// "public", "portfolio" or "database" (Edition::door)
    pub door: String,
}

pub fn info(edition: &Edition) -> EditionInfo {
    EditionInfo {
        slug: edition.slug.into(),
        name: edition.product_name.into(),
        public: edition.is_public(),
        gate: edition.gate(),
        colours: edition.colours.map(str::to_string),
        door: edition.door().into(),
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
            db: None,
        };
        assert!(!izwan.is_public() && izwan.gate());
        assert_eq!(izwan.data_folder(), "MemoryCore Castle Izwan");
        assert_eq!(izwan.sentinel_tasks_path(), "\\memorycore castle izwan sentinel\\");
        assert_eq!(izwan.address_prefix(), "memorycore-castle-izwan://");
        assert_ne!(izwan.address_prefix(), PUBLIC.address_prefix());
        let page = info(&izwan);
        assert_eq!((page.slug.as_str(), page.name.as_str(), page.public, page.gate), ("izwan", "MemoryCore Castle Izwan", false, true));
        assert_eq!(page.colours.as_deref(), Some("#1d2433,#c9a24b"));
        assert_eq!((izwan.door(), page.door.as_str()), ("portfolio", "portfolio"));
    }

    #[test]
    fn an_edition_with_its_own_database_names_its_door_and_only_whole() {
        assert_eq!(PUBLIC.door(), "public");
        assert!(PUBLIC.db.is_none() && current().db.is_none(), "the public build carries no database door");
        let built = door(Some("db.example.com"), Some("25060"), Some("edition"), None, None).expect("all three make a door");
        assert_eq!((built.host, built.port(), built.name, built.ca, built.tls), ("db.example.com", 25060, "edition", None, true));
        assert_eq!(door(Some("h"), Some("1"), Some("n"), Some("PEM"), None).and_then(|d| d.ca), Some("PEM"));
        assert!(!door(Some("localhost"), Some("3306"), Some("n"), None, Some("0")).unwrap().tls, "a built 0 is a door without TLS");
        assert!(door(Some("h"), Some("1"), Some("n"), None, Some("1")).unwrap().tls);
        assert!(door(Some("db.example.com"), None, Some("edition"), None, None).is_none(), "a half door is no door");
        assert!(door(Some(""), Some("25060"), Some("edition"), None, None).is_none());
        assert!(ships_room("dev") || BUILT_ROOMS.is_some(), "the public build ships every room");
        assert_eq!(DbDoor { host: "h", port_text: "nope", name: "n", ca: None, tls: true }.port(), 3306);
        let own = Edition { slug: "own", product_name: "MemoryCore Own", identifier: "com.memorycore.castle.own", scheme: "memorycore-castle-own", feed: None, colours: None, db: Some(built) };
        assert_eq!((own.door(), info(&own).door.as_str()), ("database", "database"));
        assert!(own.gate());
    }
}
