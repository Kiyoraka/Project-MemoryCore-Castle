//! MemoryCore Castle: a full-screen desktop that hosts the member's own AI CLI
//! (Claude Code or Codex) inside their MemoryCore folder.

mod answer;
mod agents;
mod appearance;
mod env_view;
mod appearance_db;
mod library_db;
mod my_tech;
mod spiral;
mod packs;
mod pack_doors;
mod problems;
mod report_github;
mod reports;
mod chatgpt_import;
mod mobile;
mod emulator_grpc;
mod emulator;
mod cmd_phone;
mod phone_run;
mod dev_run;
mod apps;
mod asset_door;
mod shell;
mod thumbs;
mod backup;
mod chat;
mod chatroom;
mod books;
mod brain;
mod brain_store;
mod briefing;
mod clipboard;
mod clock;
mod codex_wall;
mod forge;
mod comfy;
mod commands;
mod credits;
mod db;
mod fetch;
mod node_runtime;
mod command_session;
mod nodes;
mod this_node;
mod node_release;
mod node_setup;
mod node_memory;
mod sweep;
mod worldsmith;
mod scriptorium_host;
mod sweep_dev;
mod dev;
mod dev_files;
mod dev_git;
mod dev_new;
mod dev_tabs;
mod door;
mod door_plan;
mod door_decree;
mod door_trait;
mod door_look;
mod door_library;
mod emotion;
#[cfg(windows)]
mod endtree;
mod env;
mod os;
mod files;
mod git;
mod import;
mod install_check;
mod key;
mod launch;
mod link;
mod memdb;
mod maker_install;
mod maker_signin;
mod memplace;
mod market;
mod markup;
mod sentinel;
mod memory;
mod gpu;
mod seal_keys;
mod ruler_seal;
mod heart;
mod disks;
mod solat;
mod sound;
mod pet;
mod weather;
mod meter_watch;
mod mirror;
mod model_pick;
mod plans;
mod project_room;
mod project_tree;
mod profile;
mod projectdb;
mod projectdb_login;
mod cmd_projectdb;
mod pty;
mod pushed;
mod push_wake;
mod providers;
mod messages;
mod page_reader;
mod page_watch;
mod engine_host;
mod dream_dev;
mod dream_room;
mod oneshot;
mod paint;
mod photo;
mod photo_door;
mod photo_files;
mod music_studio;
mod resume;
mod quota;
mod agy_rules;
mod alerts;
mod bridges;
mod browser;
mod browser_ads;
mod browser_watch;
mod browser_proxy;
mod browser_vpn;
mod torrent_check;
mod tls;
mod torrents;
mod browser_out;
mod browser_session;
mod browser_library;
mod browser_private;
mod browser_read;
mod browser_guard;
mod browser_native;
mod browser_safe;
mod browser_sites;
mod browser_suggest;
mod browser_translate;
mod browser_tabs;
mod browser_welcome;
mod downloads;
mod downloads_cookies;
mod downloads_video;
mod chrome_import;
mod roomalert;
mod roomdraw;
mod roomvoice;
mod roomshelf;
mod mood;
mod door_heart;
mod door_mood;
mod edition;
// A special edition's company features: private, never in this repo (src-tauri/src/company/ is
// copied in only for its build, tries and tests, with --features company).
#[cfg(feature = "company")]
#[macro_use]
mod company;
#[cfg(not(feature = "company"))]
macro_rules! company_commands {
    ($m:ident) => {
        $m!()
    };
}
mod entitlement;
mod roomread;
mod room_window;
mod rooms;
mod recall;
mod meaning;
mod meaning_models;
mod model_seats;
mod memory_weight;
mod dream;
mod memory_rows;
mod skill_sections;
mod roomturn;
mod signin;
mod screen;
mod servers;
mod session;
mod site_rules;
mod sites;
mod settings;
mod setup;
mod startup;
mod store;
mod story;
mod studio;
mod voices;
mod voicestudio;
mod system;
mod takeover;
mod theme;
mod themes;
mod workflows;
mod automations;
mod calendar;
mod castle_skills;
mod finance;
mod fresh_start;
mod decrees;
mod phone_fresh;
mod describe;
mod market_shop;
mod keeper;
mod traits;
mod tree;
mod transcript;
mod tray;
mod unstick;
mod vault;
mod video_models;
mod update;
mod world;
mod worlds;
mod inbox;
mod cmd_brain;
mod cmd_reality;
mod cmd_inbox;

use serde::Serialize;
use settings::{Settings, SettingsStore};
use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// Whether any companion session is running (asked before quitting).
pub fn sessions_running(app: &AppHandle) -> bool {
    session::any_running(app) || dev::any_running(app)
}

/// Whether this launch came from the Windows sign-in entry.
pub struct Launch {
    pub at_sign_in: bool,
}

/// The one automatic start of this run; taken once by the screen.
pub struct AutoWake(pub std::sync::Mutex<bool>);

/// True once, when this run should start the companion's session by itself; false every time after.
#[tauri::command]
fn take_auto_wake(auto_wake: State<AutoWake>) -> bool {
    std::mem::replace(&mut *auto_wake.0.lock().unwrap(), false)
}

/// What the page reads about the settings.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsView {
    settings: Settings,
    companion_label: String,
    cli_label: &'static str,
    warning: Option<String>,
    startup_note: Option<String>,
}

fn view(store: &SettingsStore) -> SettingsView {
    let settings = store.get();
    SettingsView {
        companion_label: settings.companion_label(),
        cli_label: settings.cli.label(),
        warning: store.warning.lock().unwrap().clone(),
        startup_note: store.startup_note.lock().unwrap().clone(),
        settings,
    }
}

#[tauri::command]
fn get_settings(store: State<SettingsStore>) -> SettingsView {
    view(&store)
}

/// The settings a page sends, with everything that is saved only by its own command taken from the settings as they are
/// `now`: a page may hold an older copy, and must never write another part's choice back as it was.
fn from_page(page: Settings, now: &Settings, running: bool) -> Settings {
    let current = now.clone();
    let mut settings = page.normalized();
    if running {
        // Provider changes go through the queued handoff, not stale room/settings snapshots.
        settings.cli = current.cli;
    }
    // the companion's room key is Rust's to keep: a page holding an older copy never writes it back
    settings.automations_paused = current.automations_paused;
    settings.automations_commands = current.automations_commands;
    settings.room_companion_key_id = current.room_companion_key_id;
    settings.room_companion_name = current.room_companion_name;
    // the database's port and kind are set by the engine's own buttons
    settings.db_port = current.db_port;
    settings.db_external = current.db_external;
    // the screen Castle lives on is changed only by its own button
    settings.castle_screen = current.castle_screen;
    // the WORLD room's screens and the music are changed only by their own commands (world_apply,
    // world_music): a Settings page holding an older copy must not bring an old music state back
    settings.world = current.world;
    // the top bar's speaker is changed only by its own command (sound_set)
    settings.sound_silent = current.sound_silent;
    // the DEV tab's projects folder is chosen only by its own command (dev_set_root)
    settings.dev_root = current.dev_root;
    // the DEV tabs and the recent list are kept by the DEV room's own commands, never by the Settings page
    settings.dev_tabs = current.dev_tabs.clone();
    settings.dev_tab_numbers = current.dev_tab_numbers.clone();
    settings.dev_projects = current.dev_projects.clone();
    // a project's run command and the found commands allowed are kept by the Run panel's own commands
    settings.dev_run_commands = current.dev_run_commands.clone();
    settings.dev_run_trusted = current.dev_run_trusted.clone();
    // the gauges' gear is saved only by its own command (meter_watch_save)
    settings.meter_watch = current.meter_watch;
    // the rooms are saved only by rooms_set (their rows lead), the model seats only by model_seat_set
    settings.rooms = current.rooms.clone();
    settings.model_seats = current.model_seats.clone();
    // the graphics-card gauges' switch is saved only by its own command (gpu_gauges_save)
    settings.gpu_gauges = current.gpu_gauges.clone();
    // the weather widget's place and units are saved only by its own command (weather_save)
    settings.weather = current.weather.clone();
    // the Solat card's zone and reminder are saved only by its own command (solat_save)
    settings.solat = current.solat.clone();
    // Sweep's gear is saved only by its own command (sweep_settings_save)
    settings.sweep = current.sweep.clone();
    // the torrents' limits are saved only by their own command (torrent_settings_save)
    settings.torrents = current.torrents.clone();
    // the Sentinel's gear is saved only by its own command (sentinel_settings_save)
    settings.sentinel = current.sentinel.clone();
    // the credit widgets' figures, states and budget are kept by their own commands
    settings.credits = current.credits.clone();
    // the member's ComfyUI is saved only by its own command (comfy_save)
    settings.comfy = current.comfy.clone();
    // the member's mailboxes are saved only by the inbox commands (inbox_add, inbox_remove)
    settings.inbox_mailboxes = current.inbox_mailboxes.clone();
    // who the phone bridges answer is changed only by their own Approve / Make me / Remove /
    // Forget commands: a Settings page holding an older copy never un-approves anyone
    settings.telegram_bridge_chat_id = current.telegram_bridge_chat_id.clone();
    settings.discord_bridge_channel_id = current.discord_bridge_channel_id.clone();
    settings.whatsapp_bridge_chat_id = current.whatsapp_bridge_chat_id.clone();
    settings.whatsapp_bridge_me_name = current.whatsapp_bridge_me_name.clone();
    settings.whatsapp_bridge_me_digits = current.whatsapp_bridge_me_digits.clone();
    settings.whatsapp_guests = current.whatsapp_guests.clone();
    // the downloader's last video quality is kept by its own command (video_add)
    settings.downloads_video_pick = current.downloads_video_pick.clone();
    // a browser tab's own window keeps its last place by itself (browser_out.rs)
    settings.browser_out_place = current.browser_out_place;
    // the rooms in a window of their own, and where each was left (room_window.rs)
    settings.room_places = current.room_places.clone();
    settings.rooms_out = current.rooms_out.clone();
    // where Castle's window was, and its layout (screen.rs)
    settings.window_layout = current.window_layout;
    settings.window_layout_before = current.window_layout_before;
    settings.window_bounds = current.window_bounds;
    // the switches and logins with a command of their own: this computer as a node, a project's database, DEV's commits,
    // Forge's proposals, the version last seen
    settings.this_node = current.this_node;
    settings.project_databases = current.project_databases;
    settings.dev_auto_commit = current.dev_auto_commit;
    settings.forge_proposals = current.forge_proposals;
    settings.last_seen_version = current.last_seen_version;
    // BROWSER's language, translated sites, welcome and VPN server
    settings.browser_language = current.browser_language;
    settings.browser_translate_sites = current.browser_translate_sites;
    settings.browser_welcome = current.browser_welcome;
    settings.browser_site_check = current.browser_site_check;
    settings.browser_vpn_host = current.browser_vpn_host;
    settings.browser_vpn_port = current.browser_vpn_port;
    settings.browser_vpn_hub = current.browser_vpn_hub;
    settings.browser_vpn_user = current.browser_vpn_user;
    settings
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings, store: State<SettingsStore>) -> Result<SettingsView, String> {
    if settings.memory_folder != store.get().memory_folder && (sessions_running(&app) || app.state::<providers::Images>().0.lock().unwrap().iter().any(|j| j.phase == "working")) {
        return Err("End active sessions and image work before changing the MemoryCore folder.".into());
    }
    let running = app.state::<session::MainHost>().0.is_running();
    let (settings, changed_automations) = store.update(|now| {
        let changed_automations = settings.room_on("automations") != now.room_on("automations");
        *now = from_page(settings, now, running);
        (now.clone(), changed_automations)
    }).map_err(|_| "The settings could not be saved.".to_string())?;
    *store.startup_note.lock().unwrap() = startup::sync(&app, settings.start_with_windows);
    browser_ads::apply(settings.browser_block_ads, &settings.browser_ads_block, &settings.browser_ads_allow);
    sound::settings_saved(&app, &settings);
    if changed_automations{automations::health::interrupt(&app);}
    *store.warning.lock().unwrap() = None;
    studio::allow_memory_folder(&app);
    Ok(view(&store))
}

/// Opens the folder picker; None when the member closes it without choosing.
#[tauri::command]
async fn choose_folder(app: AppHandle, title: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(title.unwrap_or_else(|| "Choose your MemoryCore folder".into()))
            .blocking_pick_folder()
            .and_then(|folder| folder.into_path().ok())
            .map(|path| path.display().to_string())
    })
    .await
    .ok()
    .flatten()
}

/// Every key Castle can keep, masked.
#[tauri::command]
fn key_status() -> Vec<key::KeyStatus> {
    key::statuses()
}

#[tauri::command]
fn key_save(name: String, value: String) -> Result<Vec<key::KeyStatus>, String> {
    key::save(&name, &value)?;
    credits::forget_cache();
    Ok(key::statuses())
}

#[tauri::command]
fn key_forget(name: String) -> Result<Vec<key::KeyStatus>, String> {
    key::forget(&name)?;
    credits::forget_cache();
    Ok(key::statuses())
}

/// Tests a kept key against the service's free account check.
#[tauri::command]
async fn key_test(name: String) -> Result<key::KeyTest, String> {
    tauri::async_runtime::spawn_blocking(move || key::test(&name)).await.map_err(|_| "The check stopped.".to_string())
}

/// The whole key, only when the member presses Show in Settings.
#[tauri::command]
fn key_reveal(name: String) -> Option<String> {
    key::load(&name)
}

// Every command the page may call. A special edition built with its company features (private,
// copied in only for its build: scripts/edition-build.mjs --company) adds its own through
// company_commands!; the public Castle adds none.
macro_rules! castle_handlers {
    ($($extra:tt)*) => {
        tauri::generate_handler![
                get_settings,
                nodes::command_nodes,
                command_session::command_session_start,
                command_session::command_session_stop,
                command_session::command_session_state,
                command_session::command_session_snapshot,
                command_session::command_session_wake,
                command_session::command_session_write,
                command_session::command_session_resize,
                command_session::command_session_leave,
                command_session::command_chat_poll,
                command_session::command_chat_rewind,
                nodes::command_node_add,
                nodes::command_node_pair,
                node_setup::command_node_host_key,
                this_node::command_this_node,
                this_node::command_this_node_set,
                this_node::command_this_node_code,
                nodes::command_node_rename,
                nodes::command_node_set_key,
                nodes::command_node_remove,
                nodes::command_node_status,
            nodes::command_node_project_add,
            nodes::command_node_project_remove,
            node_release::command_node_program,
            node_setup::command_node_setup,
            node_setup::command_node_update_tools,
            node_memory::command_node_memory_sync,
            node_memory::command_node_memory_status,
                project_room::project_state,
                project_room::project_shelve,
                project_room::project_task_add,
                project_room::project_task_done,
                project_room::project_task_remove,
                project_room::project_task_order,
                project_room::project_split_proposals,
                project_room::project_split_apply,
                alerts::alert_sources,
                alerts::alert_active_room,
                roomalert::alert_sounds,
                roomalert::alert_sound_preview,
                roomalert::alert_sounds_folder,
                providers::providers_list,
                providers::image_request,
                providers::image_jobs,
                messages::send_message,
                messages::queued_messages,
                messages::queued_message_action,
                messages::chat_prompt_holds,
                providers::image_retry,
                providers::image_dismiss,
                providers::image_cancel,
                dev::dev_state,
                dev::dev_open,
                dev::dev_servers,
                dev::dev_close_tab,
                dev::dev_new_session,
                dev::dev_remove_project,
                dev::dev_wake,
                dev::dev_write,
                mobile::mobile_check,
                mobile::mobile_create_phone,
                cmd_phone::phone_list,
                cmd_phone::phone_start,
                cmd_phone::phone_state,
                cmd_phone::phone_stop,
                cmd_phone::phone_screen,
                cmd_phone::phone_screen_end,
                cmd_phone::phone_touch,
                cmd_phone::phone_key,
                cmd_phone::phone_rotate,
                cmd_phone::phone_run,
                cmd_phone::phone_reload,
                cmd_phone::phone_restart,
                cmd_phone::phone_run_stop,
                cmd_phone::phone_run_info,
                dev_run::dev_run_plan,
                dev_run::dev_run_start,
                dev_run::dev_run_restart,
                dev_run::dev_run_stop,
                dev_run::dev_run_info,
                dev::dev_resize,
                dev::dev_snapshot,
                dev::dev_chat_poll,
                dev::dev_chat_rewind,
                dev::dev_git_dirty,
                dev::dev_plan_items,
                dev::dev_plan_body,
                chat::dev_chat_media,
                chat::dev_chat_media_stream,
                chat::dev_media_open,
                dev_git::dev_git_status,
                dev_git::dev_git_diff,
                dev_git::dev_git_log,
                dev_git::dev_git_show,
                dev_git::dev_git_commit,
                dev_git::dev_git_push,
                dev_git::dev_git_remote,
                dev_git::dev_open_link,
                dev_new::dev_github,
                dev_new::dev_root,
                dev_new::dev_set_root,
                dev_new::dev_kinds,
                dev_new::dev_clone,
                dev_new::dev_create,
                dev_new::dev_connect,
                dev_new::dev_git_init,
                dev_files::dev_tree,
                dev_files::dev_file,
                dev_files::dev_reveal,
                providers::provider_switch,
                fresh_start::fresh_start,
                phone_fresh::fresh_phone_notice,
                browser_welcome::browser_welcome,
                browser_welcome::browser_welcome_answer,
                browser_welcome::browser_welcome_reopen,
                browser_welcome::browser_import_history,
                browser_welcome::browser_import_bookmarks,
                browser_welcome::browser_password_guide,
                browser_welcome::browser_import_passwords,
                browser_library::browser_new_tab,
                browser_library::browser_is_bookmarked,
                browser_library::browser_bookmark_toggle,
                browser_library::bookmarks_remove_many,
                browser_library::browser_logins,
                browser_library::browser_fill,
                browser_library::vault_add,
                browser_read::browser_read,
                browser_read::browser_read_for,
                browser_read::browser_open_home,
                browser_library::bookmarks_all,
                browser_library::bookmarks_bring_chrome,
                browser_library::vault_copy,
                browser_library::vault_import,
                browser_library::vault_list,
                browser_library::vault_forget,
                video_models::video_models,
                providers::provider_switch_status,
                providers::provider_switch_cancel,
                providers::provider_switch_now,
                chat::chat_history,
                save_settings,
                choose_folder,
                key_status,
                key_save,
                key_forget,
                key_reveal,
                key_test,
                voices::voices_list,
                voices::voice_sample,
                session::terminal_state,
                session::terminal_start,
                session::terminal_write,
                session::terminal_resize,
                session::story_close,
                session::worldsmith_close,
                worldsmith::room::worldsmith_prepare,
                scriptorium_host::scriptorium_prepare,
                scriptorium_host::scriptorium_close,
                scriptorium_host::scriptorium_new,
                scriptorium_host::scriptorium_close_doc,
                scriptorium_host::scriptorium_display,
                scriptorium_host::scriptorium_glyphs,
                scriptorium_host::scriptorium_image,
                scriptorium_host::scriptorium_command,
                scriptorium_host::scriptorium_undo,
                scriptorium_host::scriptorium_redo,
                scriptorium_host::scriptorium_history,
                scriptorium_host::scriptorium_door,
                scriptorium_host::scriptorium_hit,
                scriptorium_host::scriptorium_caret,
                scriptorium_host::scriptorium_selection,
                scriptorium_host::scriptorium_state,
                scriptorium_host::scriptorium_copy,
                scriptorium_host::scriptorium_move,
                scriptorium_host::scriptorium_export_pdf,
                scriptorium_host::scriptorium_print,
                scriptorium_host::scriptorium_open_dialog,
                scriptorium_host::scriptorium_save_dialog,
                scriptorium_host::scriptorium_open,
                scriptorium_host::scriptorium_save,
                scriptorium_host::scriptorium_recent,
                commands::system_meters,
                gpu::gpu_meters,
                gpu::gpu_gauges_save,
                disks::disk_drives,
                comfy::comfy_get,
                comfy::comfy_save,
                comfy::comfy_check,
                comfy::comfy_start,
                comfy::power::comfy_free,
                comfy::power::comfy_stop,
                browser_ads::browser_ads_state,
                browser_ads::browser_ads_forget,
                browser::browser_ads_was_ad,
                comfy::comfy_choose_file,
                comfy::comfy_scan,
                comfy::comfy_bind,
                weather::weather_get,
                weather::weather_search,
                weather::weather_save,
                weather::weather_here,
                weather::weather_read,
                solat::solat_read,
                solat::solat_zones,
                solat::solat_save,
                pet::pet_read,
                pet::pet_save,
                sweep::sweep_status,
                sweep::sweep_measure,
                worldsmith::pipe::worldsmith_status,
                worldsmith::pipe::worldsmith_get_helper,
                worldsmith::pipe::worldsmith_start,
                worldsmith::pipe::worldsmith_stop,
                worldsmith::pipe::worldsmith_call,
                worldsmith::page::worldsmith_memory,
                worldsmith::page::worldsmith_game,
                worldsmith::page::worldsmith_recipe,
                worldsmith::page::worldsmith_snap,
                worldsmith::translate::worldsmith_translate,
                worldsmith::translate::worldsmith_overlay_hide,
                worldsmith::translate::worldsmith_mode_set,
                worldsmith::translate::worldsmith_auto_set,
                sweep::sweep_clean,
                sweep::sweep_deep,
                sweep::sweep_settings_save,
                sweep_dev::sweep_dev_scan,
                sweep_dev::sweep_dev_clean,
                credits::credits_read,
                credits::credits_set,
                credits::credits_budget,
                page_reader::credits_sign_in,
                page_reader::credits_read_now,
                page_reader::credits_stop_reading,
                meter_watch::meter_watch_get,
                meter_watch::meter_watch_save,
                meter_watch::meter_trim_now,
                meter_watch::meter_trips,
                meter_watch::meter_close,
                commands::apps_list,
                commands::apps_draw_icons,
                commands::app_open,
                commands::clipboard_paste,
                commands::clipboard_copy,
                commands::user_themes,
                commands::hide_castle,
                commands::media_open,
                commands::memory_features,
                memory::memory_home,
                store::home_reminder_done,
                store::home_reminder_add,
                store::home_notes,
                store::home_note_save,
                store::home_note_delete,
                memory::memory_shelves,
                memory::memory_read,
                theme::theme_create,
                theme::theme_delete,
                theme::theme_folder,
                automations::automation_list,
                automations::health::automation_health,
                automations::automation_save,
                automations::automation_history,
                automations::automation_run,
                automations::companion::automation_describe,
                automations::triggers::automation_message_match,
                automations::automation_archive,
                automations::automation_pause,
                automations::automation_program_pick,
                automations::automation_programs_save,
                automations::hook::automation_hook_reset,
                calendar::calendar_range,
                calendar::calendar_event_get,
                calendar::calendar_event_save,
                calendar::calendar_event_delete,
                calendar::calendar_event_move,
                calendar::calendar_event_skip,
                calendar::calendar_quickadd_preview,
                calendar::exchange::calendar_ics_preview,
                calendar::exchange::calendar_ics_import,
                calendar::exchange::calendar_ics_discard,
                calendar::exchange::calendar_ics_export,
                calendar::calendar_subs,
                calendar::calendar_sub_add,
                calendar::calendar_sub_set,
                calendar::calendar_sub_remove,
                calendar::calendar_sub_refresh,
                calendar::calendar_link_jobs,
                calendar::calendar_proposals,
                calendar::calendar_proposal_decide,
                finance::finance_month,
                finance::finance_decide,
                finance::finance_export,
                finance::finance_drop,
                calendar::calendar_home,
                calendar::calendar_notice_dismiss,
                workflows::workflow_list,
                my_tech::my_tech,
                my_tech::tech_offer,
                my_tech::tech_offers_mine,
                my_tech::tech_offer_switch,
                my_tech::tech_items,
                my_tech::tech_universe,
                my_tech::tech_star,
                my_tech::tech_star_country,
                my_tech::tech_star_arrangement,
                my_tech::tech_research,
                my_tech::tech_install,
                my_tech::tech_report,
                workflows::workflow_check,
                workflows::workflow_save,
                workflows::workflow_duplicate,
                workflows::workflow_delete,
                workflows::workflow_folder,
                workflows::workflow_export,
                workflows::workflow_import,
                workflows::workflow_run,
                workflows::workflow_pick_picture,
                describe::picture_describe,
                market_shop::market_shop_listings,
                market_shop::market_shop_listing,
                market_shop::market_shop_checkout,
                market_shop::market_shop_purchases,
                market_shop::market_shop_install,
                market_shop::market_shop_vote,
                market_shop::market_shop_connect,
                market_shop::market_shop_mine,
                market_shop::market_shop_publish,
                market_shop::market_shop_withdraw,
                market_shop::market_shop_shops,
                market_shop::market_shop_shop,
                market_shop::market_shop_my_shop,
                market_shop::market_shop_my_shop_save,
                keeper::keeper_say,
                studio::studio_library,
                thumbs::studio_thumbs,
                studio::studio_powers,
                studio::picture_way,
                studio::studio_delete,
                paint::paint_way,
                paint::paint_ask,
                paint::paint_list,
                paint::paint_save,
                paint::paint_open,
                paint::paint_export,
                photo::photo_open_dialog,
                photo::photo_read,
                photo::photo_save,
                photo::photo_recent,
                photo::photo_load,
                photo::photo_ask,
                photo::photo_redraw,
                photo::photo_result,
                photo::photo_export,
                photo_files::photo_export_many,
                photo_files::photo_pick_folder,
                photo_files::photo_batch_list,
                photo_files::photo_batch_write,
                photo_files::photo_actions_load,
                photo_files::photo_actions_save,
                photo_files::photo_read_bytes,
                photo_door::photo_open_from_dev,
                photo_door::photo_request_take,
                photo_door::photo_door_done,
                photo_door::photo_save_back,
                music_studio::music_prepare,
                music_studio::music_close,
                music_studio::music_state_write,
                music_studio::music_action_done,
                music_studio::music_seed_copy,
                music_studio::music_albums,
                music_studio::music_approve,
                voicestudio::voicestudio_status,
                bridges::telegram::telegram_bridge_status,
                bridges::telegram::telegram_bridge_approve,
                bridges::telegram::telegram_bridge_forget,
                bridges::discord::discord_bridge_status,
                bridges::discord::discord_bridge_approve,
                bridges::discord::discord_bridge_forget,
                bridges::whatsapp::whatsapp_bridge_status,
                bridges::whatsapp::whatsapp_bridge_approve,
                bridges::whatsapp::whatsapp_bridge_forget,
                bridges::whatsapp::whatsapp_bridge_make_me,
                bridges::whatsapp::whatsapp_bridge_remove_guest,
                bridges::whatsapp::whatsapp_bridge_unpair,
                bridges::reactions::phone_reactions,
                voicestudio::voicestudio_speak,
                appearance::appearance_look,
                appearance::appearance_new,
                appearance::appearance_import,
                appearance::appearance_wear,
                appearance::appearance_save_look,
                appearance::appearance_save_item,
                library_db::library_books,
                library_db::library_read,
                library_db::library_delete,
                spiral::spiral_room,
                spiral::spiral_read,
                spiral::spiral_keep,
                spiral::spiral_kept,
                packs::packs_list,
                packs::pack_install,
                packs::pack_remove,
                packs::pack_dependents,
                packs::packs_carried,
                packs::pack_install_carried,
                packs::packs_shelf,
                packs::pack_research_shelf,
                packs::pack_install_shelf,
                packs::pack_clear_settings,
                packs::pack_verify,
                pack_doors::pack_library_topics,
                pack_doors::pack_companion_search,
                pack_doors::pack_store_get,
                pack_doors::pack_store_set,
                pack_doors::pack_library_read,
                problems::problem_report,
                problems::problems_recent,
                reports::reports_list,
                reports::reports_refresh,
                reports::reports_looked,
                reports::reports_account,
                reports::report_preview,
                reports::report_send,
                reports::report_offer,
                reports::report_problem,
                reports::report_pass,
                reports::report_take_back,
                reports::report_picture,
                chatgpt_import::library_import_chatgpt,
                story::story_prepare,
                story::story_worlds,
                story::story_beat,
                room_window::room_windows,
                room_window::room_window_open,
                room_window::room_window_close,
                room_window::room_window_unsaved,
                room_window::room_windows_restore,
                world::world_screens,
                world::world_apply,
                browser::link_open,
                browser::browser_open,
                browser::browser_state,
                browser::browser_switch,
                browser::browser_close,
                browser::browser_go,
                browser::browser_step,
                browser::browser_outside,
                browser::browser_danger_back,
                browser::browser_danger_open,
                browser::browser_show,
                browser::browser_close_all,
                browser::browser_beside,
                browser::browser_unpane,
                browser::browser_widths,
                browser::browser_phone_view,
                browser_out::browser_pop_out,
                browser_out::browser_pop_in,
                browser_out::browser_out_close,
                browser_out::browser_out_fullscreen,
                browser_out::browser_out_focus,
                browser_out::browser_drag_start,
                browser_out::browser_drag_end,
                browser_out::browser_ghost_thumb,
                browser_suggest::browser_suggest,
                browser_suggest::browser_forget_search,
                browser_translate::browser_translate,
                browser_translate::browser_translate_off,
                browser_translate::browser_translate_pictures,
                browser_translate::browser_translate_settings,
                browser_translate::browser_translate_language,
                browser_translate::browser_translate_site,
                browser::browser_put_in_chat,
                browser::browser_clear,
                downloads::downloads_list,
                downloads::download_add,
                torrents::torrent_add,
                browser_vpn::browser_vpn_state,
                browser_vpn::browser_vpn_server,
                browser_vpn::browser_vpn_setup,
                browser_vpn::browser_vpn_connect,
                browser_vpn::browser_vpn_disconnect,
                torrents::torrent_choose_file,
                torrents::torrents_list,
                torrents::torrent_files,
                torrents::torrent_choose,
                torrents::torrent_settings,
                torrents::torrent_settings_save,
                torrents::torrent_pause,
                torrents::torrent_resume,
                torrents::torrent_remove,
                torrents::torrent_open_folder,
                downloads::download_pause,
                downloads::download_resume,
                downloads::download_cancel,
                downloads::download_remove,
                downloads::download_open,
                downloads::download_show,
                downloads_video::video_tool_state,
                downloads_video::video_tool_get,
                downloads_video::video_formats,
                downloads_video::video_add,
                downloads_video::video_from_page,
                world::castle_move_to_screen,
                world::world_music,
                sound::sound_set,
                world::world_identify,
                session::claude_voice,
                launch::launch_preview,
                launch::launch_check,
                quota::cli_quota,
                quota::cli_usage,
                rooms::room_removal,
                rooms::room_addition,
                rooms::rooms_set,
                recall::memory_recall,
                books::memory_books,
                memory_weight::memory_weights,
                memory_weight::memory_section_wake,
                memory_weight::memory_section_cap,
                dream::dream_changes,
                dream::dream_waiting,
                dream::dream_accept,
                dream::dream_dismiss,
                dream::dream_undo,
                dream::dream_now,
                model_seats::model_tab,
                model_seats::model_seat_set,
                meaning_models::recall_meaning_status,
                meaning_models::recall_meaning_install,
                meaning_models::recall_meaning_rebuild,
                meaning_models::recall_meaning_remove,
                signin::member_sign_in,
                screen::castle_window_layout,
                signin::member_sign_in_cancel,
                signin::member_status,
                signin::member_sign_out,
                signin::member_github_link,
                signin::member_github_unlink,
                signin::member_earnings,
                chatroom::room_companion_in,
                chatroom::room_mine,
                chatroom::room_seen,
                chatroom::room_avatar,
                chatroom::room_face_set,
                chatroom::room_name_set,
                chatroom::room_companion_refresh,
                link::link_view,
                roomread::room_visible,
                roomread::room_backlog,
                roomread::room_reset,
                roomread::room_reconnect,
                roomread::room_rooms,
                roomturn::room_log,
                roomturn::room_turn_again,
                roomdraw::room_pictures_status,
                roomvoice::room_voices_status,
                roomshelf::room_shelf,
                roomshelf::room_shelf_refresh,
                roomshelf::room_shelf_remove,
                mood::mood_today,
                mood::mood_history,
                roomturn::room_card,
                roomturn::room_card_save,
                worlds::worlds_mine,
                worlds::world_new,
                worlds::world_delete,
                worlds::world_prepare,
                chatroom::room_me,
                chatroom::room_lines,
                chatroom::room_presence,
                chatroom::room_post,
                chatroom::room_react,
                chatroom::room_file,
                chatroom::room_picture_save,
                update::update_check,
                update::update_download,
                update::update_install,
                update::version_seen,
                update::releases_page,
                update::diary_stamp,
                page_watch::page_beat,
                cmd_brain::brain_state,
                cmd_brain::brain_busy,
                cmd_brain::brain_make_houses,
                cmd_brain::brain_set,
                cmd_brain::brain_provider_key,
                cmd_brain::brain_models,
                cmd_brain::brain_use,
                cmd_brain::brain_say,
                cmd_brain::brain_talk,
                cmd_brain::brain_clear,
                cmd_brain::brain_compact,
                cmd_brain::brain_diary_write,
                cmd_brain::brain_houses,
                cmd_brain::brain_house_day,
                cmd_brain::brain_dreams,
                cmd_brain::brain_media,
                cmd_reality::reality_set,
                cmd_reality::reality_list,
                cmd_reality::reality_start,
                cmd_reality::reality_stop,
                cmd_reality::reality_changes,
                cmd_reality::reality_decide,
                cmd_reality::reality_save_again,
                dream_room::reality_story_runs,
                dream_room::reality_story_beat,
                dream_room::reality_story_play,
                cmd_brain::brain_engine_info,
                cmd_brain::brain_engine_install,
                commands::choose_picture,
                commands::avatar_set,
                commands::avatar_get,
                commands::avatar_clear,
                setup::setup_inspect,
                setup::setup_create,
                setup::setup_check_cli,
                setup::setup_install_cli,
                maker_signin::setup_sign_in,
                maker_signin::setup_sign_in_cancel,
                setup::setup_apply,
                setup::setup_found_keys,
                setup::setup_import_keys,
                takeover::takeover_found,
                env_view::env_lists,
                env_view::env_value,
                takeover::takeover_bring,
                backup::backup_status,
                backup::backup_create,
                backup::backup_now,
                backup::backup_sign_in,
                commands::open_url,
                take_auto_wake,
                chat::chat_poll,
                chat::chat_media,
                chat::chat_attach,
                chat::chat_plan_file,
                cmd_projectdb::projectdb_connection,
                cmd_projectdb::projectdb_save,
                cmd_projectdb::projectdb_forget,
                cmd_projectdb::projectdb_test,
                cmd_projectdb::projectdb_pick_ca,
                cmd_projectdb::projectdb_databases,
                cmd_projectdb::projectdb_tables,
                cmd_projectdb::projectdb_table_rows,
                cmd_projectdb::projectdb_columns,
                cmd_projectdb::projectdb_look,
                cmd_projectdb::projectdb_change,
                cmd_projectdb::projectdb_finish,
                cmd_projectdb::projectdb_export,
                cmd_projectdb::projectdb_dump,
                cmd_projectdb::projectdb_import,
                cmd_projectdb::projectdb_saved,
                cmd_projectdb::projectdb_saved_set,
                chat::chat_media_stream,
                markup::chat_markup_save,
                db::db_status,
                node_runtime::node_status,
                node_runtime::node_prepare,
                db::db_install,
                db::db_start,
                db::db_stop,
                db::db_use_existing,
                db::db_create,
                db::db_move_preview,
                db::db_move_in,
                db::db_memory,
                db::db_restore,
                db::db_export,
                memplace::db_place,
                memplace::db_place_check,
                memplace::db_place_switch,
                memplace::db_place_back,
                db::db_skills,
                db::db_skill_stub,
                db::db_skill_stub_all,
                forge::db_skill_proposals,
                forge::db_skill_proposal_decide,
                forge::db_forge_switch,
                dev::dev_auto_commit,
                emotion::heart_now,
                edition::edition_info,
                entitlement::entitlement_now,
                ruler_seal::seal_state,
                ruler_seal::seal_make,
                ruler_seal::seal_pack_folder,
                emotion::db_traits,
                emotion::db_trait_save,
                emotion::db_trait_activate,
                emotion::db_trait_retire,
                emotion::db_decrees,
                emotion::db_decree_save,
                emotion::db_decree_status,
                emotion::emotion_propose,
                profile::profile_read,
                profile::profile_month,
                profile::profile_scan,
                db::db_setup_all,
                market::commands::market_state,
                market::commands::market_symbols,
                market::commands::market_candles,
                market::commands::market_candles_before,
                market::commands::market_preview,
                market::commands::market_place,
                market::commands::market_cancel,
                market::commands::market_close,
                market::commands::market_exits,
                market::commands::market_margin,
                market::commands::market_leverage,
                market::commands::market_new_run,
                market::commands::market_close_run,
                market::commands::market_runs,
                market::commands::market_history,
                market::commands::market_fees,
                market::companion::market_turn,
                market::companion::market_auto_get,
                market::companion::market_auto_save,
                market::companion::market_stop,
                market::companion::market_turns,
                market::companion::market_lessons,
                market::companion::market_lesson_delete,
                db::db_move_out,
                sentinel::sentinel_settings_save,
                sentinel::officer::sentinel_patrol_now,
                sentinel::commands::sentinel_status,
                sentinel::commands::sentinel_test,
                install_check::install_copies,
                sentinel::commands::sentinel_findings,
                sentinel::commands::sentinel_click,
                sentinel::commands::sentinel_log,
                sentinel::commands::sentinel_alarms_seen,
                sentinel::commands::sentinel_sites,
                sentinel::commands::sentinel_site_safe,
                sentinel::commands::sentinel_pattern_off,
                sentinel::commands::sentinel_setup,
                cmd_inbox::inbox_mailboxes,
                cmd_inbox::inbox_add,
                cmd_inbox::inbox_remove,
                cmd_inbox::inbox_list,
                cmd_inbox::inbox_sort,
                cmd_inbox::inbox_clean,
                cmd_inbox::inbox_restore,
                cmd_inbox::inbox_keep,
                cmd_inbox::inbox_unread,
                cmd_inbox::inbox_gmail_url,
            $($extra)*
        ]
    };
}

pub fn run() {
    // before any secure connection, in every way this program starts
    tls::choose();
    // `memorycore-castle.exe --memory <verb> ...` is the companion's door to the memory
    // database (castle-memory in the tools folder): it answers and ends, no window.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some(door::FLAG) {
        std::process::exit(door::main(&args[1..]));
    }
    // A clicked notification starts a second Castle with Castle's own address. This new process is the
    // one Windows lets come to the front, so it brings the running Castle forward before handing over
    // (the running Castle alone only gets its taskbar button flashed).
    if roomalert::wanted_room(args.iter().cloned()).is_some() {
        shell::bring_running_castle_forward();
    }
    // `--sentinel-tick [--cause alarm]`: the Sentinel's watch, run by the system's scheduler; it ends, no window
    if args.first().map(String::as_str) == Some(sentinel::watch::TICK_FLAG) {
        std::process::exit(sentinel::watch::tick_cli(&args[1..]));
    }
    // `--pushed`: the session's hook asks whether the member just pushed; it reads git's files and ends, no window
    if args.first().map(String::as_str) == Some(pushed::FLAG) {
        std::process::exit(pushed::main(&args[1..]));
    }
    // `--sweep-deep <result file>`: Sweep's Deep clean, run elevated by Castle itself; it ends, no window
    if args.first().map(String::as_str) == Some(sweep::DEEP_FLAG) {
        std::process::exit(sweep::run_deep_cli(&args[1..]));
    }
    #[cfg(target_os = "macos")]
    env::adopt_login_path();
    // a CLI Castle installed with its own Node lives in that Node's folder: every room finds it there
    if let Some(own) = node_runtime::own_folder_in_use() {
        env::adopt_folder_last(&own);
    }
    maker_install::adopt_folders();
    // before any webview is made: Smooth GPU drawing off starts WebView2 without GPU compositing (#82)
    settings::apply_gpu_choice();
    let builder = tauri::Builder::default();
    // macOS: the menu bar's Window menu carries the window sizes too
    #[cfg(target_os = "macos")]
    let builder = builder.menu(screen::app_menu).on_menu_event(|app, event| screen::on_menu_event(app, event.id().as_ref()));
    // the signed self-updater lives only in official builds (scripts/release.ps1)
    #[cfg(feature = "official")]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        // the sealed address packs are served from (packs.rs): only checked packs' listed files
        .register_uri_scheme_protocol("castlepack", packs::protocol)
        // the member's own files, for Castle's own windows alone: never for a website's (asset_door.rs)
        .register_asynchronous_uri_scheme_protocol("asset", asset_door::protocol)
        // Must come first: a second launch only brings the running Castle forward.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            tray::show_main(app);
            // a project's terminal asking PHOTO to edit a picture (--photo-edit ... --say ... --ask ...)
            photo_door::from_args(app, &args);
            // a clicked notification starts Castle with its own address: show CHAT
            // the tab, and for a CHAT alert the chat room it names (the three rooms)
            roomalert::open_wanted(app, args);
        }))
        .plugin(page_watch::plugin())
        .plugin(sound::plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![startup::SIGN_IN_ARG]),
        ))
        .manage(browser::Browser::default())
        .manage(command_session::CommandLinks::default())
        .manage(command_session::CommandChats::default())
        .manage(automations::Running::default())
        .manage(emulator::Phones::default())
        .manage(cmd_phone::Screens::default())
        .manage(phone_run::PhoneRuns::default())
        .manage(dev_run::DevRuns::default())
        .manage(automations::health::Health::default())
        .manage(alerts::ActiveRoom::default())
        .manage(session::MainHost::default())
        .manage(providers::Control::default())
        .manage(providers::Images::default())
        .manage(comfy::Launcher::default())
        .manage(messages::Pending::default())
        .manage(bridges::telegram::TelegramState::default())
        .manage(bridges::discord::DiscordState::default())
        .manage(bridges::whatsapp::WhatsAppState::default())
        .manage(session::StoryHost::default())
        .manage(worldsmith::pipe::Serve::default())
        .manage(worldsmith::translate::Translate::default())
        .manage(dev::DevHosts::default())
        .manage(dev::DevChats::default())
        .manage(system::SystemMeters::default())
        .manage(gpu::GpuCache::default())
        .manage(meter_watch::Watch::default())
        .manage(chat::MainChat::default())
        .manage(chat::StoryChat::default())
        .manage(chat::WorldsmithChat::default())
        .manage(session::WorldsmithHost::default())
        .manage(chat::ScriptoriumChat::default())
        .manage(session::ScriptoriumHost::default())
        .manage(chat::MusicChat::default())
        .manage(session::MusicHost::default())
        .manage(scriptorium_host::ScriptoriumState::default())
        .manage(chat::MemberPictures::default())
        .manage(projectdb::Held::default())
        .manage(markup::MarkedCopies::default())
        .manage(roomread::RoomReader::default())
        .manage(market::board::Board::default())
        .manage(market::engine::Viewing::default())
        .invoke_handler(company_commands!(castle_handlers))
        .setup(|app| {
            let config = match settings::test_override(settings::TEST_CONFIG_VAR) {
                Some(folder) => folder,
                None => app.path().app_config_dir()?,
            };
            roomalert::register_address();
            cmd_projectdb::start_sweeper(app.handle().clone());
            alerts::start(app.handle());
            let store = SettingsStore::open(&config);
            session::forget_boot_file(&store);
            let current = store.get();
            // a Castle left silent starts silent, before any room can play
            sound::start(app.handle(), &current);
            // the problems this Castle meets are kept here; a client edition sends them (problems.rs)
            reports::start(app.handle(), store.folder());
            problems::start(&store.folder(), problems::sends(edition::current(), current.problem_reports));
            // a tried edition's packs (scripts/edition-try.mjs --pack), in a developer build only
            packs::install_try_packs(app.handle());
            *store.startup_note.lock().unwrap() = startup::sync(app.handle(), current.start_with_windows);
            // an installed Castle keeps the Start menu's shortcut pointing at itself (a leftover copy
            // in another app's private folder never does), on its own thread
            if !cfg!(debug_assertions) {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    let Some(note) = std::env::current_exe().ok().and_then(|exe| install_check::repair_start_menu(&exe)) else { return };
                    let store = handle.state::<SettingsStore>();
                    let mut slot = store.startup_note.lock().unwrap();
                    *slot = Some(match slot.take() {
                        Some(first) => format!("{first} {note}"),
                        None => note,
                    });
                });
            }
            app.manage(store);
            // BROWSER's tabs as the member left them wait for the browser to come up (S-1126-4)
            browser_session::start(app.handle());
            // the browser's downloads list, from the settings folder
            downloads::start(app.handle(), config.clone());
            downloads_video::start(app.handle());
            torrents::start(app.handle(), config.clone());
            // BROWSER's road: its local proxy is up before the first page, so the VPN switch never rebuilds a tab (Windows)
            #[cfg(windows)]
            browser_proxy::start();
            let at_sign_in = startup::is_sign_in_launch(std::env::args());
            app.manage(Launch { at_sign_in });
            app.manage(AutoWake(std::sync::Mutex::new(startup::should_auto_wake(
                at_sign_in,
                current.start_session_on_launch,
            ))));

            // Pasted pictures are only needed for a while; yesterday's go.
            clipboard::clear_old(&clipboard::paste_folder(), clipboard::PASTES_KEPT_FOR);

            tray::install(app.handle())?;
            app.manage(page_watch::PageWatch::default());
            page_watch::start(app.handle().clone());
            solat::start(app.handle().clone());
            backup::start_diary_watcher(app.handle());
            studio::start_notice_watcher(app.handle());
            studio::allow_memory_folder(app.handle());
            // MUSIC STUDIO follows its actions file from now on: an older line is never run
            music_studio::start(app.handle());

            let toggle = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyM);
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(move |app, shortcut, event| {
                        if shortcut == &toggle && event.state() == ShortcutState::Pressed {
                            tray::toggle_main(app);
                        }
                    })
                    .build(),
            )?;
            // Another app may already hold the keys; the tray still brings Castle back.
            if let Err(error) = app.global_shortcut().register(toggle) {
                eprintln!("MemoryCore Castle: the hotkey could not be registered: {error}");
            }

            if let Some(window) = app.get_window("main") {
                if !world::place_saved(app.handle(), &window) {
                    screen::fill_desktop(&window)?;
                }
                window.show()?;
            }
            screen::watch_desktop(app.handle());
            providers::start(app.handle());
            // warms the ChatGPT sign-in cache in the background, so STUDIO's or APPEARANCE's
            // first visit is not the one waiting on it (a signed-in Codex draws for any companion;
            // without Codex installed the check returns at once)
            std::thread::spawn(providers::codex_chatgpt_cached);
            providers::start_images(app.handle());
            messages::start(app.handle());
            // the rulers' seal keys Kiyo approved, read now and daily (seal_keys.rs)
            seal_keys::start();
            world::restore(app.handle());
            world::watch_covered(app.handle());
            roomread::start(app.handle());
            bridges::telegram::start(app.handle());
            bridges::discord::start(app.handle());
            bridges::whatsapp::start(app.handle());
            link::start(app.handle());
            unstick::start(app.handle().clone());
            this_node::start_with_castle(app.handle());
            push_wake::start(app.handle().clone());
            meter_watch::start(app.handle());
            page_reader::start(app.handle());
            market::engine::start(app.handle());
            market::companion::start(app.handle());
            sentinel::start(app.handle());
            sentinel::network::listen(app.handle());
            automations::start(app.handle());
            db::start_with_castle(app.handle());
            // a first launch carrying --photo-edit is PHOTO's door too, not only a second instance: the
            // ask is answered and waits for PHOTO's page; the page is not listening yet, so the room is
            // asked for again once the window has had time to come up
            let launch: Vec<String> = std::env::args().collect();
            if photo_door::door_word(&launch).is_some() {
                photo_door::from_args(app.handle(), &launch);
                if rooms::need(&app.state::<SettingsStore>(), photo::ROOM).is_ok() {
                    let handle = app.handle().clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(4));
                        roomalert::open_room(&handle, photo::ROOM);
                    });
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the main window hides Castle to the tray; Quit in the tray ends it.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                    tray::went_hidden(window.app_handle());
                }
            }
            // Castle minimised to the taskbar comes back with a click there: the WORLD on the other
            // screens, hidden when it went, comes back with it.
            if let WindowEvent::Focused(true) = event {
                if window.label() == "main" && window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false) {
                    world::set_visible(window.app_handle(), true);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("MemoryCore Castle could not start")
        .run(|app, event| {
            // macOS: the Dock icon (or opening Castle again from the Finder) brings the hidden window back
            #[cfg(target_os = "macos")]
            if let RunEvent::Reopen { .. } = event {
                tray::show_main(app);
            }
            // macOS: ⌘Q and the Dock's Quit ask first, as the tray's Quit does, when a session would end
            #[cfg(target_os = "macos")]
            if let RunEvent::ExitRequested { code: None, api, .. } = &event {
                api.prevent_exit();
                tray::quit(app);
            }
            // Castle is really leaving: the windows closing on the way out never change the tabs that
            // come back (a code None on macOS was turned into the question above, not an exit)
            if let RunEvent::ExitRequested { code: Some(_), .. } = &event {
                browser_session::leave();
            }
            // The companion's sessions belong to Castle: when Castle ends, so do they.
            if let RunEvent::Exit = event {
                browser_session::leave();
                downloads_video::leave(app);
                // the game let go and every frozen value stopped before the helper ends (Translate's
                // Auto and its overlay go with it)
                worldsmith::pipe::stop(app);
                session::end_all(app);
                dev::end_all(app);
                this_node::stop_now();
                codex_wall::stop_with_castle();
                bridges::whatsapp::stop_with_castle(app);
                db::stop_with_castle(app);
                comfy::stop_with_castle(app);
                // a phone has no window of its own: one left behind would run unseen
                for run in app.state::<phone_run::PhoneRuns>().hosts.iter() {
                    run.kill();
                }
                // a project's dev server Castle started ends with Castle (only the trees it started)
                for slot in 0..dev_tabs::SLOTS {
                    dev_run::end(&app.state::<dev_run::DevRuns>(), slot);
                }
                emulator::stop_all(&app.state::<emulator::Phones>());
            }
        });
}

#[cfg(test)]
mod page_tests {
    use super::*;

    #[test]
    fn a_page_with_an_older_copy_changes_only_what_is_its_own() {
        let older = Settings { db_offer_seen: true, ..Settings::default() };
        let now = Settings {
            window_bounds: Some([1, 2, 900, 600]),
            window_layout: "free".into(),
            this_node: true,
            dev_auto_commit: vec!["d:/shop".into()],
            forge_proposals: false,
            last_seen_version: Some("9.9.9".into()),
            browser_language: "ms".into(),
            browser_translate_sites: vec!["example.com".into()],
            browser_welcome: [("history".to_string(), "yes".to_string())].into(),
            browser_vpn_host: "vpn.example.com".into(),
            browser_vpn_port: 5555,
            sound_silent: true,
            telegram_bridge_chat_id: Some("42".into()),
            ..Settings::default()
        };
        let kept = from_page(older, &now, false);
        assert_eq!(kept.db_offer_seen, true, "the page's own change is taken");
        // all else is as it is now: putting the page's one change into `now` gives the same settings
        let mut want = now.clone().normalized();
        want.db_offer_seen = true;
        assert_eq!(serde_json::to_value(&kept).unwrap(), serde_json::to_value(&want).unwrap());
    }
}
