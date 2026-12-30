// The only file that talks to Castle's Rust core.
import { Channel, convertFileSrc, invoke } from '@tauri-apps/api/core'
import { emit, listen } from '@tauri-apps/api/event'
import { typeLine } from '../components/typeline.js'
import { devSlotOf, pasted } from '../views/dev/devtabs.js'
import { nodeRoomOf } from '../views/command/command.js'

export const hideCastle = () => invoke('hide_castle')

// Settings. -> { settings, companionLabel, cliLabel, warning, startupNote }
export const getSettings = () => invoke('get_settings')
// The chat alert sounds: the list (Windows', Castle's pack, then the member's own .wav files), a preview
// and the folder where their own go. -> [{ id, label, builtIn }] / bool / the folder's path
// Every kind of alert (CHAT, HOME replies, MARKET rounds, pictures...) with the rule now in force, the
// room it opens, and which room is on screen (so an alert stays quiet while its room is showing).
export const alertSources = () => invoke('alert_sources')
export const alertActiveRoom = (room) => invoke('alert_active_room', { room })
export const alertSounds = () => invoke('alert_sounds')
export const alertSoundPreview = (name) => invoke('alert_sound_preview', { name })
export const alertSoundsFolder = () => invoke('alert_sounds_folder')
export const castleWindowLayout = (layout) => invoke('castle_window_layout', { layout })
// the Mac's Window menu (or its full screen) changed the window size
export const onWindowLayoutChanged = (handler) => listen('window-layout-changed', () => handler())
export const saveSettings = (settings) => invoke('save_settings', { settings })
export const chooseFolder = (title) => invoke('choose_folder', { title })

// First-run setup. -> FolderState { exists, isMemorycore, needsNames, entryFile, companionName }
export const setupInspect = (folder) => invoke('setup_inspect', { folder })
export const setupCreate = (folder) => invoke('setup_create', { folder })
// -> { cli, label, installed, version, signedIn, installCommand, signInHint, canInstall, installPage }
// At most CHECK_LIMIT_MS: Settings and the first setup never sit on "Checking…" for good; Castle's
// log keeps the check's start and end lines (setup.rs) for what happened.
export const CHECK_LIMIT_MS = 20_000
export const withinLimit = (work, ms, words) => {
  let timer
  const late = new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(words)), ms) })
  return Promise.race([work, late]).finally(() => clearTimeout(timer))
}
export const setupCheckCli = (cli) => withinLimit(invoke('setup_check_cli', { cli }), CHECK_LIMIT_MS, "The check took too long. Castle's log has the details.")
// one click installs Claude Code or Codex with npm -> the fresh check; each npm line comes on the event
export const setupInstallCli = (cli) => invoke('setup_install_cli', { cli })
// Gemini and Grok: their own sign-in in the member's browser, no terminal -> the fresh check
export const setupSignIn = (cli) => invoke('setup_sign_in', { cli })
export const setupSignInCancel = () => invoke('setup_sign_in_cancel')
export const SETUP_INSTALL_EVENT = 'setup-install-progress'
export const setupApply = (folder, companion, member, style) => invoke('setup_apply', { folder, companion, member, style })
// Keys the member already keeps in the memory folder's .env (masked), and keeping them in Castle.
export const setupFoundKeys = (folder) => invoke('setup_found_keys', { folder })
export const setupImportKeys = (folder, names) => invoke('setup_import_keys', { folder, names })
// A client edition's setup offers to bring the public Castle across (takeover.rs).
// -> { found, memoryFolder, theme, hasDatabase, keyCount, stillInstalled, machineWide }
export const takeoverFound = () => invoke('takeover_found')
// -> { copiedFiles, keys, movedFolders, notes }
export const takeoverBring = () => invoke('takeover_bring')
export const choosePicture = (title) => invoke('choose_picture', { title })
// The companion's picture (a data URL), or null for the default crystal.
export const avatarSet = (path) => invoke('avatar_set', { path })
export const avatarGet = () => invoke('avatar_get')
export const avatarClear = () => invoke('avatar_clear')

// The private GitHub backup. -> BackupStatus { gitInstalled, ghInstalled, ghSignedIn, ghUser, isRepo, remoteUrl,
//   remoteIsTemplate, remoteOwned, visibility, changed, ahead, lastBackup, ready, nextStep }
export const backupStatus = () => invoke('backup_status')
export const backupCreate = (name) => invoke('backup_create', { name })
export const backupNow = () => invoke('backup_now')
export const backupSignIn = () => invoke('backup_sign_in')
export const openUrl = (url) => invoke('open_url', { url })
export const onBackupDone = (handler) => listen('backup-done', (event) => handler(event.payload))

// Keys, kept encrypted by Windows. -> [{ name, label, set, masked }]
export const keyStatus = () => invoke('key_status')
export const keySave = (name, value) => invoke('key_save', { name, value })
export const keyForget = (name) => invoke('key_forget', { name })
// The Seedance versions the member's BytePlus key can see. -> [{ id, retiring }]
export const videoModels = () => invoke('video_models')
// The whole key, only when the member presses Show.
export const keyReveal = (name) => invoke('key_reveal', { name })
// Settings > Environment: the computer's variables, names only -> { supported, user, system, userSource, systemSource }
export const envLists = () => invoke('env_lists')
// One variable's value as written ("user" or "system"), only when the member presses Show.
export const envValue = (scope, name) => invoke('env_value', { scope, name })
// Checks a key with the service's free account endpoint. -> { ok, message }
export const keyTest = (name) => invoke('key_test', { name })
// The voices on the member's ElevenLabs account. -> [{ id, name, about, sample }]
export const voicesList = () => invoke('voices_list')
// One listed voice's ready-made sample, as a data: address an <audio> plays.
export const voiceSample = (id) => invoke('voice_sample', { id })

// The companion's sessions. room: undefined for the main session, 'story' for the STORY room's.
// -> { running, status: { ready, message, fix }, snapshot }
export const terminalState = (room) => invoke('terminal_state', { room })
// The member's Claude Code voice (/voice), for Chat's mic. -> { enabled, mode: 'hold' | 'tap' }
export const claudeVoice = () => invoke('claude_voice')
// Settings > Companion > Your own startup: what a new Claude Code session will be started with.
export const launchPreview = () => invoke('launch_preview')
// What the core would keep of a draft, and why it would leave the rest out. -> { arguments, variables, refused }
export const launchCheck = (args, variables) => invoke('launch_check', { arguments: args, variables })
export const providersList = () => invoke('providers_list')
export const imageJobs = () => invoke('image_jobs')
export const imageRetry = (id) => invoke('image_retry', { id })
// Takes finished requests off the list: the one with this id, or all of them with no id.
export const imageDismiss = (id = null) => invoke('image_dismiss', { id })
export const imageCancel = (id) => invoke('image_cancel', { id })
// `label`: what the picture is for, shown in the Image requests list ("Try-on: Winter coat + Twin tails").
// `look` names an APPEARANCE drawing by its parts (kind, outfit, hair, changes, quality); castle-look.mjs writes its prompt
export const imageRequest = (brief, output = null, references = [], room = 'studio', label = null, look = null) => invoke('image_request', { brief, output, references, room, label, look })
export const providerSwitch = (target) => invoke('provider_switch', { target })
// The home chat starts fresh: the talk kept in Chat and carried word for word, never compacted
export const freshStart = () => invoke('fresh_start')
// The card just asked: with Remote Control in HOME on, the companion is told, so the phone hears it
export const freshPhoneNotice = (percent) => invoke('fresh_phone_notice', { percent })
export const providerSwitchStatus = () => invoke('provider_switch_status')
export const providerSwitchCancel = () => invoke('provider_switch_cancel')
// the member does not wait for the reply being written
export const providerSwitchNow = () => invoke('provider_switch_now')
export const onProviderChanged = (handler) => listen('provider-changed', handler)
// A DEV tab's chat uses the room `dev:<slot>` (devRoom): its history, reads, sends and media are routed
// to the dev_* commands below; every other room goes to the core exactly as before.
// A DEV tab's Chat starts empty and asks the core to read its record again from the beginning: the
// core keeps one reading place per tab, and a Chat drawn again (its room moved window, or a reload)
// would otherwise get only what came after the Chat it replaces had read.
export const chatHistory = (room) => {
  const onNode = nodeRoomOf(room)
  if (onNode) return invoke('command_chat_rewind', onNode).then(() => [])
  const slot = devSlotOf(room)
  if (slot === null) return invoke('chat_history', { room })
  return invoke('dev_chat_rewind', { slot }).then(() => [])
}
export const sendMessage = (text, room) => {
  const onNode = nodeRoomOf(room)
  if (onNode) return typeLine((data) => commandSessionWrite(onNode.node, onNode.session, data), pasted(text)).then(() => ({ queued: false }))
  // a DEV tab (`dev:<slot>`) goes the same way as every room: the core pastes the words and presses Enter,
  // and refuses while the session asks something, for the Enter would answer it
  return invoke('send_message', { text, room })
}
// words that were typed but got no Enter after all -> { room, text }
export const onMessageNotSent = (handler) => listen('message-not-sent', (event) => handler(event.payload))
export const queuedMessages = () => invoke('queued_messages')
export const queuedMessageAction = (id, retry = false) => invoke('queued_message_action', { id, retry })
// whether the room's Claude Code session still holds the sent words in its input box (messages.rs)
export const chatPromptHolds = (room, text) => (nodeRoomOf(room) ? Promise.resolve(false) : invoke('chat_prompt_holds', { room, text }))
// `greet`: only the Wake button asks for it - Castle then opens the conversation so the companion greets.
// `fresh`: the member pressed "Start fresh" - a new talk whatever the start setting says
export const terminalStart = (cols, rows, room, greet = false, fresh = false) => invoke('terminal_start', { cols, rows, room, greet, fresh })
export const terminalWrite = (data, room) => invoke('terminal_write', { data, room })
export const terminalResize = (cols, rows, room) => invoke('terminal_resize', { cols, rows, room })
export const storyClose = () => invoke('story_close')
// WORLDSMITH: its session, the memory helper (fetched on the member's press) and each game's memory.
export const worldsmithPrepare = () => invoke('worldsmith_prepare')
export const worldsmithClose = () => invoke('worldsmith_close')
export const worldsmithStatus = () => invoke('worldsmith_status')
export const worldsmithGetHelper = () => invoke('worldsmith_get_helper')
export const worldsmithStart = () => invoke('worldsmith_start')
export const worldsmithStop = () => invoke('worldsmith_stop')
export const worldsmithCall = (verb, args = []) => invoke('worldsmith_call', { verb, args: args.map(String) })
export const worldsmithMemory = (game) => invoke('worldsmith_memory', { game: game ?? null })
export const worldsmithGame = (exe, title, stamp) => invoke('worldsmith_game', { exe, title, stamp })
export const worldsmithRecipe = (id, keep) => invoke('worldsmith_recipe', { id, keep })
export const worldsmithSnap = () => invoke('worldsmith_snap')
export const onWorldsmithShot = (handler) => listen('worldsmith-shot', (event) => handler(event.payload))
export const onWorldsmithInstall = (handler) => listen('castle://worldsmith-install', (event) => handler(event.payload))
// The Forge's Lens, Translate: read the game's words and draw them over it in the member's language.
// -> { lines: [{ x, y, w, h, text, translated }], width, height, rect: { x, y, w, h }, via }
export const worldsmithTranslate = () => invoke('worldsmith_translate')
export const worldsmithOverlayHide = () => invoke('worldsmith_overlay_hide')
// 'values' | 'translate': which Tool the room has open (the F10 key and the overlay follow it)
export const worldsmithModeSet = (mode) => invoke('worldsmith_mode_set', { mode })
export const worldsmithAutoSet = (on) => invoke('worldsmith_auto_set', { on: Boolean(on) })
// a Translation, { hidden: true } or { error } - heard by the room and the overlay window
export const onWorldsmithLines = (handler) => listen('worldsmith-lines', (event) => handler(event.payload))
// SCRIPTORIUM, our own office suite: its session, its open documents (the Rust command bus) and the door's
// inbox. Display, glyphs, image, command, undo, redo, history and door answer JSON text.
export const scriptoriumPrepare = () => invoke('scriptorium_prepare')
export const scriptoriumClose = () => invoke('scriptorium_close')
// kind: 'scroll' | 'ledger' | 'stage' | 'folio' -> the new document's id
export const scriptoriumNew = (kind) => invoke('scriptorium_new', { kind })
// the page let a document go (another took its editor's place)
export const scriptoriumCloseDoc = (doc) => invoke('scriptorium_close_doc', { doc })
export const scriptoriumDisplay = (doc, page = 0) => invoke('scriptorium_display', { doc, page })
export const scriptoriumGlyphs = (doc, font, gids) => invoke('scriptorium_glyphs', { doc, font, gids: Array.from(gids ?? []) })
export const scriptoriumImage = (doc, id) => invoke('scriptorium_image', { doc, id })
export const scriptoriumCommand = (doc, name, args = {}) => invoke('scriptorium_command', { doc, name, argsJson: typeof args === 'string' ? args : JSON.stringify(args ?? {}) })
export const scriptoriumUndo = (doc) => invoke('scriptorium_undo', { doc })
export const scriptoriumRedo = (doc) => invoke('scriptorium_redo', { doc })
export const scriptoriumHistory = (doc) => invoke('scriptorium_history', { doc })
export const scriptoriumDoor = (doc, verb, args = {}) => invoke('scriptorium_door', { doc, verb, argsJson: typeof args === 'string' ? args : JSON.stringify(args ?? {}) })
// the editing ground (JSON text back): a pos is the editor's own place, a selection { anchor, focus }
// hit -> pos | null; caret -> { page, x, y, height } | null; selection -> [{ page, x, y, w, h }]; state -> {..};
// copy -> { text, rich }; move (left, right, up, down, word_left, word_right, line_start, line_end, doc_start, doc_end) -> pos | null
const asJson = (v) => (typeof v === 'string' ? v : JSON.stringify(v ?? null))
export const scriptoriumHit = (doc, page, x, y) => invoke('scriptorium_hit', { doc, page, x, y })
export const scriptoriumCaret = (doc, pos) => invoke('scriptorium_caret', { doc, posJson: asJson(pos) })
export const scriptoriumSelection = (doc, sel) => invoke('scriptorium_selection', { doc, selJson: asJson(sel) })
export const scriptoriumState = (doc, sel) => invoke('scriptorium_state', { doc, selJson: asJson(sel) })
export const scriptoriumCopy = (doc, sel) => invoke('scriptorium_copy', { doc, selJson: asJson(sel) })
export const scriptoriumMove = (doc, pos, motion) => invoke('scriptorium_move', { doc, posJson: asJson(pos), motion })
// the save picker, then every page as our own PDF -> the path written, or null when the picker was closed
export const scriptoriumExportPdf = (doc) => invoke('scriptorium_export_pdf', { doc })
// a temp PDF handed to the system's print -> what happened, in words
export const scriptoriumPrint = (doc) => invoke('scriptorium_print', { doc })
// -> a path, or null when the picker was closed
export const scriptoriumOpenDialog = () => invoke('scriptorium_open_dialog')
export const scriptoriumSaveDialog = (name) => invoke('scriptorium_save_dialog', { name: name ?? null })
// .docx/.docm, .xlsx/.xlsm (.csv/.txt as one sheet), .pptx/.pptm, .pdf -> { doc, editor, pages, title, path }
// (opened off the window's thread); `password` opens a locked PDF, used once and never kept
export const scriptoriumOpen = (path, password = null) => invoke('scriptorium_open', { path, password: password ?? null })
// path null: back to the file it came from -> the path it was saved to
export const scriptoriumSave = (doc, path = null) => invoke('scriptorium_save', { doc, path: path ?? null })
// -> [{ path, name, editor, openedAt }], newest first
export const scriptoriumRecent = () => invoke('scriptorium_recent')
// { doc }: the companion changed a document through the door
export const onScriptoriumChanged = (handler) => listen('scriptorium-changed', (event) => handler(event.payload))
// PHOTO (photo.rs): the picker (png, jpg, webp, psd) -> the picked path, or null when cancelled
export const photoOpenDialog = () => invoke('photo_open_dialog')
// a picture by its path -> { png: dataURL, width, height, name }
export const photoRead = (path) => invoke('photo_read', { path })
// save { name, doc (without the picture layers' pixels), layers: [{ id, png: base64 }] } in media-generation/photo/<name>/ -> { name }
export const photoSave = (save) => invoke('photo_save', { save })
// -> [{ name, savedAt, thumb }], newest first
export const photoRecent = () => invoke('photo_recent')
// -> { doc, layers: [{ id, png: dataURL }] }
export const photoLoad = (name) => invoke('photo_load', { name })
// one chat line: ask { flat: base64 PNG, doc (without pixels), message, history? } -> { say, ops }
export const photoAsk = (ask) => invoke('photo_ask', { ask })
// drawing something new into the photo on the image queue -> { id, size }; photoResult(id) -> the finished picture's data URL
export const photoRedraw = (kind, { prompt = null, picture, width, height }) => invoke('photo_redraw', { kind, prompt, picture, width, height })
export const photoResult = (id) => invoke('photo_result', { id })
// Export: out { image: base64 encoded in the page, format: png | jpeg | webp } saved where the member picks -> the path, or null
export const photoExport = (out) => invoke('photo_export', { out })
// PHOTO's files (photo_files.rs): Export As into one picked folder, a batch into a folder's PHOTO out, the actions, a file's raw bytes (psd)
export const photoExportMany = (out) => invoke('photo_export_many', { out })
export const photoPickFolder = () => invoke('photo_pick_folder')
export const photoBatchList = (folder) => invoke('photo_batch_list', { folder })
export const photoBatchWrite = (item) => invoke('photo_batch_write', { item })
export const photoActionsLoad = () => invoke('photo_actions_load')
export const photoActionsSave = (actions) => invoke('photo_actions_save', { actions })
export const photoReadBytes = (path) => invoke('photo_read_bytes', { path })
// PHOTO and DEV (photo_door.rs): "→photo" on a picture in DEV's FILES, the waiting request, a door edit's answer, Save back (.bak kept once)
export const photoOpenFromDev = (path) => invoke('photo_open_from_dev', { path })
export const photoRequestTake = () => invoke('photo_request_take')
export const onPhotoRequest = (handler) => listen('photo-request', (event) => handler(event.payload))
export const photoDoorDone = (done) => invoke('photo_door_done', done)
export const photoSaveBack = (path, image) => invoke('photo_save_back', { path, image })
// True once, when Windows started Castle and the start-session switch is on.
export const takeAutoWake = () => invoke('take_auto_wake')

// Chat: new entries from the session's own record. -> { entries: [{ id, role, text, at, path, pictures, state }], reset, status }
// A DEV tab's chat is read only while that tab shows (devChatShown); a hidden one answers nothing yet.
export const chatPoll = (room) => {
  const onNode = nodeRoomOf(room)
  if (onNode) return invoke('command_chat_poll', onNode)
  const slot = devSlotOf(room)
  if (slot === null) return invoke('chat_poll', { room })
  return devShownSlots.has(slot) ? devChatPoll(slot) : Promise.reject(new Error('not shown'))
}
// A picture or voice Chat showed this session, as a data URL. A DEV tab's chat asks its own door
// (only what that tab's reader showed, or a picture the member dropped), and remembers which tab
// showed the file so the picture viewer's Open goes to the same door.
const devMediaSlots = new Map()
// A conversation on a node names files on that computer: none is opened here.
const onAnotherComputer = () => Promise.reject(new Error('That file is on the other computer.'))
export const chatMedia = (path, room) => {
  if (nodeRoomOf(room)) return onAnotherComputer()
  const slot = devSlotOf(room)
  if (slot === null) return invoke('chat_media', { path, room })
  devMediaSlots.set(path, slot)
  return invoke('dev_chat_media', { slot, path })
}
// A film or a long sound Chat showed, allowed on the asset protocol so the screen can stream it
// (convertFileSrc) instead of reading it whole. A DEV tab asks its own door.
export const chatMediaStream = (path, room) => {
  if (nodeRoomOf(room)) return onAnotherComputer()
  const slot = devSlotOf(room)
  if (slot === null) return invoke('chat_media_stream', { path, room })
  devMediaSlots.set(path, slot)
  return invoke('dev_chat_media_stream', { slot, path })
}
// The plan Claude Code is asking about, read from its plan file (a plain .md in the user's own
// plans folder) while the session record has not carried it yet.
export const chatPlanFile = (path) => invoke('chat_plan_file', { path })
// Pictures the member dropped or pasted; returns the ones Chat may show.
export const chatAttach = (paths) => invoke('chat_attach', { paths })
// The markup sheet's finished PNG (a data address) saved beside `original` as its marked copy;
// `previous` is the copy shown for it now, written over when Castle made it. -> the copy's path
export const chatMarkupSave = (original, picture, previous = null) => invoke('chat_markup_save', { original, picture, previous })

// Which MemoryCore features the member's folder holds. -> { diary, projects, library, saveMemory, ... }
export const memoryFeatures = () => invoke('memory_features')
// Everything HOME shows. today = the member's local date (YYYY-MM-DD). -> { features, reminders, projects, diary, growth } or null
export const memoryHome = (today) => invoke('memory_home', { today })
// HOME's TODAY card: tick a reminder (done = true) or Undo it (done = false). Database memories only.
export const homeReminderDone = (id, done) => invoke('home_reminder_done', { id, done })
export const homeReminderAdd = (title, due = null) => invoke('home_reminder_add', { title, due })
// HOME's Notes card: [{ id, body, updated }], newest first; save and delete answer the notes again
export const homeNotes = () => invoke('home_notes')
export const homeNoteSave = (id, body) => invoke('home_note_save', { id, body })
export const homeNoteDelete = (id) => invoke('home_note_delete', { id })
// A room's shelves (room: diary | projects | library) -> [{ name, pages: [{ title, file, date }] }]
export const memoryShelves = (room) => invoke('memory_shelves', { room })
// LIBRARY: the member's own books (memory database) and the Spiral Library (the Portfolio, read-only)
export const libraryBooks = () => invoke('library_books')
// LIBRARY > My books > Import from ChatGPT (chatgpt_import.rs): Castle's own dialog, read on this PC
export const libraryImportChatgpt = () => invoke('library_import_chatgpt')
export const libraryRead = (id) => invoke('library_read', { id })
export const libraryDelete = (id) => invoke('library_delete', { id })
export const spiralRoom = () => invoke('spiral_room')
export const spiralRead = (reference) => invoke('spiral_read', { reference })
// Keep a Spiral book read whole in My books (again = update) -> My books; and ref -> edition kept
export const spiralKeep = (reference) => invoke('spiral_keep', { reference })
export const spiralKept = () => invoke('spiral_kept')
// One memory page's markdown (only .md inside the memory folder).
export const memoryRead = (file) => invoke('memory_read', { file })
// DIARY > Find a memory (recall.rs): { found: [{ date, title, file, by, snippet, answers, score }], how }
export const memoryRecall = (question) => invoke('memory_recall', { question })
// DIARY > Decisions, Lessons and Topics: one of the companion's books (decision | lesson | topic)
export const memoryBooks = (book) => invoke('memory_books', { book })

// The desktop.
// the graphics-card gauges ({ gauges, on, found }) and their switch
export const gpuMeters = () => invoke('gpu_meters')
export const gpuGaugesSave = (on) => invoke('gpu_gauges_save', { on })
export const weatherGet = () => invoke('weather_get')
export const weatherSearch = (query) => invoke('weather_search', { query })
export const weatherSave = (place, units) => invoke('weather_save', { place, units })
export const weatherHere = (lat, lon) => invoke('weather_here', { lat, lon })

// The member's own ComfyUI (Settings > ComfyUI). The choices are { on, address, start, model, workflow, limitMinutes };
// saved only by comfySave, which checks them (and the workflow file) and says why in plain words when it cannot.
export const comfyGet = () => invoke('comfy_get')
export const comfySave = (on, address, start, model, workflow, limitMinutes) => invoke('comfy_save', { on, address, start, model, workflow, limitMinutes })
// -> { up, address, checkpoints, startedByCastle, message, workflowProblem }. comfyCheck only asks; comfyStart
// runs the start file first when nothing answers and waits for ComfyUI to come up.
export const comfyCheck = () => invoke('comfy_check')
export const comfyStart = () => invoke('comfy_start')
// comfyFree asks ComfyUI to unload its models (it keeps running); comfyStop ends only a ComfyUI Castle started. Both -> the same status.
export const comfyFree = () => invoke('comfy_free')
export const comfyStop = () => invoke('comfy_stop')
// the browser's ad blocking -> { on, learned, watched, blocked }; Forget clears what Castle learned
export const browserAdsState = () => invoke('browser_ads_state')
export const browserAdsForget = () => invoke('browser_ads_forget')
// The member's This was an ad on a tab another site opened: Block ads learns every site it passed through.
export const browserAdsWasAd = (id) => invoke('browser_ads_was_ad', { id })
// A file picker: kind 'workflow' (a .json) or 'start' (.bat, .cmd, .sh); null when the member closes it.
export const comfyChooseFile = (kind) => invoke('comfy_choose_file', { kind })
// Reads the saved workflow and lists what Castle's words could go into (the Import list):
// -> { file, prompt, width, height, seed, steps: [{ node, input, classType, title, preview, role, suggested }],
//      placeholders: { prompt, width, height, seed, steps }, bindings }. Changes nothing.
export const comfyScan = () => invoke('comfy_scan')
// Keeps the inputs the member ticked: { prompt, width, height, seed, steps }, each a list of { node, input }.
export const comfyBind = (bindings) => invoke('comfy_bind', { bindings })
export const weatherRead = (force = false) => invoke('weather_read', { force })
// SOLAT: the prayer times of the zone chosen, from JAKIM. solatRead -> { zone, state, places, changed, remindMinutes, today,
// day, tomorrow, message } or null until a zone is chosen; a zone is { code, state, places }.
export const solatRead = (force = false) => invoke('solat_read', { force })
export const solatZones = () => invoke('solat_zones')
export const solatSave = (zone, remindMinutes) => invoke('solat_save', { zone, remindMinutes })
// PET: { kind, own: [{ id, name, shape, pattern, tails, coat, pale, marks, eye, glow, picture }] }, kept in pets.json (pet.rs).
export const petRead = () => invoke('pet_read')
export const petSave = (pets) => invoke('pet_save', { pets })

// DISKS, HOME's drive-space card. diskDrives -> [{ mount, label, total, free (bytes), removable, media }]; read only.
export const diskDrives = () => invoke('disk_drives')
// SWEEP, HOME's cleaner. sweepStatus -> { settings: { look, recycleBin }, lastSwept (unix s or null), deep (Deep clean offered) };
// sweepMeasure -> [{ id, label, bytes, files, note }] (nothing deleted; the groups offered on this computer);
// sweepClean(groups) -> [{ id, freed, files, skipped }]; sweepDeep -> { id, freed, files, skipped } or null when refused.
export const sweepStatus = () => invoke('sweep_status')
export const sweepMeasure = () => invoke('sweep_measure')
export const sweepClean = (groups) => invoke('sweep_clean', { groups })
export const sweepDeep = () => invoke('sweep_deep')
export const sweepSettingsSave = (look, recycleBin) => invoke('sweep_settings_save', { look, recycleBin })
// Sweep's Developer section (the DEV projects and their worktrees). sweepDevScan -> { items: [{ id, group,
// kind, name, detail, path, bytes, bytesKnown, wholeBytes, on, choices, blocked, dirty, repo, branch, mergedInto,
// pushed, lastCommit }], scanned, projects, worktrees }; sweepDevClean([{ id, how }]) -> [{ id, name, path, how,
// freed, ok, note }] (every check runs again first).
export const sweepDevScan = () => invoke('sweep_dev_scan')
export const sweepDevClean = (picks) => invoke('sweep_dev_clean', { picks })

// The Sentinel: the member's companion keeps watch over this computer.
// -> { supported, on, installed, current, setupLine, patrol: { status, line, minutesAgo } | null,
//      patrolling, unread, open: { alarm, look, note }, watchMinutes, problem }
export const sentinelStatus = () => invoke('sentinel_status')
// Two copies of Castle on this PC: { this, installed, leftover, two } (install_check.rs)
export const installCopies = () => invoke('install_copies')
// Test my guard: the three checks, on the member's press (it takes up to three minutes).
export const sentinelTest = () => invoke('sentinel_test')
export const sentinelPatrolNow = () => invoke('sentinel_patrol_now')
export const sentinelSettingsSave = (on, model, patrolMinutes, network = null) => invoke('sentinel_settings_save', { on, model, patrolMinutes, network })
export const onSentinelChanged = (handler) => listen('sentinel-changed', () => handler())
// -> [{ id, kind, hint, title, detail, fixMove, fixArg, state, stateWhy, firstSeen, lastSeen, undoable }]
export const sentinelFindings = (states) => invoke('sentinel_findings', { states })
// The member's own click on one finding: word is fix, accept or undo. -> the line to show
export const sentinelClick = (id, word) => invoke('sentinel_click', { id, word })
export const sentinelLog = () => invoke('sentinel_log')
export const sentinelAlarmsSeen = () => invoke('sentinel_alarms_seen')
// -> { marks: [{ host, verdict, reason, by, at }], patterns: [{ id, kind, value, verdict, why, learnedFrom, active }] }
export const sentinelSites = () => invoke('sentinel_sites')
export const sentinelSiteSafe = (host) => invoke('sentinel_site_safe', { host })
export const sentinelPatternOff = (id) => invoke('sentinel_pattern_off', { id })
// -> { supported, installLine, uninstallLine, installed: { installed, current, line }, recommended, cliLabel }
export const sentinelSetup = () => invoke('sentinel_setup')
// while a sweep runs: { group, freed } (bytes freed so far in all)
export const onSweepProgress = (handler) => listen('castle://sweep', (event) => handler(event.payload))
// while the Developer section cleans: { index, freed } (the item at work, bytes freed so far in all)
export const onSweepDevProgress = (handler) => listen('castle://sweep-dev', (event) => handler(event.payload))
export const systemMeters = () => invoke('system_meters')
// The gauges' gear: watch CPU and RAM, tidy RAM, the last trips, close an ordinary app.
export const meterWatchGet = () => invoke('meter_watch_get')
export const meterWatchSave = (on, cpu, memory) => invoke('meter_watch_save', { on, cpu, memory })
export const meterTrimNow = () => invoke('meter_trim_now')
export const meterTrips = () => invoke('meter_trips')
export const meterClose = (pid, name) => invoke('meter_close', { pid, name })
export const onMeterTrip = (handler) => listen('castle://meter-trip', (event) => handler(event.payload))
// HOME's credit widgets: OpenAI, Seedance, Suno and ElevenLabs.
export const creditsRead = (month, monthStart) => invoke('credits_read', { month, monthStart })
export const creditsSet = (vendor, usd, month) => invoke('credits_set', { vendor, usd, month })
export const creditsBudget = (usd) => invoke('credits_budget', { usd })
export const creditsSignIn = (vendor) => invoke('credits_sign_in', { vendor })
export const creditsReadNow = (vendor) => invoke('credits_read_now', { vendor })
export const creditsStopReading = (vendor) => invoke('credits_stop_reading', { vendor })
export const onCreditsChanged = (handler) => listen('castle://credits-changed', () => handler())
export const appsList = () => invoke('apps_list')
export const appsDrawIcons = () => invoke('apps_draw_icons')
export const appOpen = (path) => invoke('app_open', { path })
export const clipboardPaste = () => invoke('clipboard_paste')
export const clipboardCopy = (text) => invoke('clipboard_copy', { text })
export const userThemes = () => invoke('user_themes')
// Create theme: a draft from a picture (or a gradient) -> the new theme's id.
export const themeCreate = (name, mood, picture) => invoke('theme_create', { name, mood, picture })
export const themeDelete = (id) => invoke('theme_delete', { id })
export const themeFolder = (id) => invoke('theme_folder', { id })
// STUDIO's workflows: Castle's own (read-only) and the member's, each { id, source, listing, workflow, error }.
export const workflowList = () => invoke('workflow_list')
// -> [{ block, message }] (empty when the workflow is fine)
export const workflowCheck = (workflow) => invoke('workflow_check', { workflow })
// replace: one of the member's own ids to overwrite (Edit); null makes a new one. -> the id, or rejects with problems
export const workflowSave = (workflow, replace = null) => invoke('workflow_save', { workflow, replace })
export const workflowDuplicate = (id) => invoke('workflow_duplicate', { id })
export const workflowDelete = (id) => invoke('workflow_delete', { id })
export const workflowFolder = () => invoke('workflow_folder')
// both open Windows' own dialog; null when it is closed
export const workflowExport = (id) => invoke('workflow_export', { id })
export const workflowImport = () => invoke('workflow_import')
// values: { <block id>: { text, name, picture } } -> the image job (it shows in Image requests like every STUDIO picture)
export const workflowRun = (id, values) => invoke('workflow_run', { id, values })
// "Write prompt from picture": the picture's prompt in words (the key or Codex, as pictures are drawn)
export const pictureDescribe = (path) => invoke('picture_describe', { path })
// a workflow's upload tile: the picker, then the picture kept inside the memory (shown and followed from there); null when closed
export const workflowPickPicture = (title) => invoke('workflow_pick_picture', { title })
// STUDIO's Marketplace (the Portfolio's doors, through the core with the member's sign-in; shown only
// when memberStatus().marketplace.live)
export const shopListings = (query = '', page = 0) => invoke('market_shop_listings', { query, page })
export const shopListing = (id) => invoke('market_shop_listing', { id })
export const shopCheckout = (id) => invoke('market_shop_checkout', { id })
export const shopPurchases = () => invoke('market_shop_purchases')
export const shopInstall = (purchase, listing) => invoke('market_shop_install', { purchase, listing })
// up: true (thumbs up), false (down), null (take the vote back)
export const shopVote = (listing, up) => invoke('market_shop_vote', { listing, up })
export const shopConnect = () => invoke('market_shop_connect')
export const shopMine = () => invoke('market_shop_mine')
// listing: null for a new listing, or the listing to send a new version of
export const shopPublish = (workflow, listing, samples, priceUsd, description) => invoke('market_shop_publish', { workflow, listing, samples, priceUsd, description })
export const shopWithdraw = (listing) => invoke('market_shop_withdraw', { listing })
// the town's shops ({ items, missing: true } until the Portfolio's shops door answers), one shop by its slug
export const townShops = (query = '', page = 0) => invoke('market_shop_shops', { query, page })
export const townShop = (slug) => invoke('market_shop_shop', { slugName: slug })
// the member's own shop (null when none yet); save takes { name, keeperName, greeting, keeperCard, open } and optional picture paths
export const myShop = () => invoke('market_shop_my_shop')
// the shopkeeper speaks (one short run of the member's own CLI, public facts only): explain the item, or
// answer the visitor's question. shop { name, keeperName, keeperCard, seller }; item { id, name, kind,
// description, priceUsd, votesUp, votesDown, blocks: [{ type, label }], updatedAt }
export const keeperSay = (explain, shop, item, question = null) => invoke('keeper_say', { explain, shop, item, question })
export const myShopSave = (fields, keeperPicture = null, backdrop = null) => invoke('market_shop_my_shop_save', { fields, keeperPicture, backdrop })
// Opens a file from the memory folder in its own app, or its folder with the file selected. A file a
// DEV tab's chat showed (by `room`, or remembered from chatMedia) opens through that tab's door.
export const chatMediaOpen = (path, folder = false, room = undefined) => {
  if (nodeRoomOf(room)) return onAnotherComputer()
  const slot = devSlotOf(room) ?? devMediaSlots.get(path) ?? null
  if (slot === null) return invoke('media_open', { path, folder })
  return invoke('dev_media_open', { slot, path, folder })
}

// Events from the core.
const on = (name) => (handler) => listen(name, (event) => handler(event.payload))
export const onTerminalOutput = on('terminal-output')
export const onTerminalExit = on('terminal-exit')
export const onStoryOutput = on('story-output')
export const onStoryExit = on('story-exit')
export const onWorldsmithOutput = on('worldsmith-output')
export const onWorldsmithExit = on('worldsmith-exit')
export const onScriptoriumOutput = on('scriptorium-output')
export const onScriptoriumExit = on('scriptorium-exit')
// APPEARANCE. -> { folder, canon, portrait, wardrobe: [{ id, name, note, sheet, savedPrompt }], hairstyles, current: { outfit, hair } }
export const appearanceLook = () => invoke('appearance_look')
export const appearanceNew = (kind, name, description) => invoke('appearance_new', { kind, name, description })
export const appearanceImport = (kind, id, source) => invoke('appearance_import', { kind, id, source })
export const appearanceWear = (outfit, hair) => invoke('appearance_wear', { outfit, hair })
// the look in words and its art style, kept in the memory database
export const appearanceSaveLook = (words, artStyle) => invoke('appearance_save_look', { words, artStyle })
// new name or words for one outfit or hairstyle
export const appearanceSaveItem = (kind, id, name, words) => invoke('appearance_save_item', { kind, id, name, words })

// STORY: adventures/ prepared with Castle's rulebook; the saved worlds.
export const storyPrepare = () => invoke('story_prepare')
// -> [{ id, name, status, chapter, parts, summary, scenes }]
export const storyWorlds = () => invoke('story_worlds')
export const storyBeat = (world) => invoke('story_beat', { world })

// WORLD on the other screens. -> [{ index, name, width, height, isMain, open }]
export const worldScreens = () => invoke('world_screens')
export const worldApply = (screens) => invoke('world_apply', { screens })
// A room in a window of its own (room_window.rs): the rooms that are out, one moved out, one brought
// back, and the event both windows hear ({ room, out }).
export const roomWindows = () => invoke('room_windows')
export const roomWindowOpen = (room) => invoke('room_window_open', { room })
// a window with unsaved work asks first (onRoomWindowAsk), unless the member said it may go
export const roomWindowClose = (room, anyway = false) => invoke('room_window_close', { room, anyway })
export const roomWindowUnsaved = (on) => invoke('room_window_unsaved', { on })
export const onRoomWindowAsk = (handler) => listen('room-window-ask', () => handler())
// the rooms that were out when Castle quit, out again (once Castle has loaded)
export const roomWindowsRestore = () => invoke('room_windows_restore')
export const onRoomWindow = (handler) => listen('room-window', (event) => handler(event.payload))
// a room's own window tells the main one what is at work there (rooms/windowbusy.js)
export const roomBusySay = (state) => emit('room-busy', state)
export const onRoomBusy = (handler) => listen('room-busy', (event) => handler(event.payload))
export const worldIdentify = (index) => invoke('world_identify', { index })
export const castleMoveToScreen = (index) => invoke('castle_move_to_screen', { index })
// The top bar's speaker and slider, for the whole Castle (sound.rs): each left out stays as it is. The
// event every window hears after a change: { silent, volume }.
export const soundSet = (patch) => invoke('sound_set', { silent: patch.silent ?? null, volume: patch.volume ?? null })
export const onSound = (handler) => listen('castle-sound', (event) => handler(event.payload))
export const worldMusic = (patch) => invoke('world_music', { music: patch.music ?? null, volume: patch.volume ?? null })
// one Remove or Add back, acted on only when `confirmed` is exactly what the popup showed (rooms.rs)
export const roomsSet = (room, installed, confirmed) => invoke('rooms_set', { room, installed, confirmed })
export const roomRemoval = (room) => invoke('room_removal', { room })
export const roomAddition = (room) => invoke('room_addition', { room })
export const worldsMine = () => invoke('worlds_mine')
export const cliQuota = () => invoke('cli_quota')
// Both CLIs' five-hour and weekly limits for HOME's USAGE card.
export const cliUsage = () => invoke('cli_usage')
export const worldNew = (name, description, layout, picture) => invoke('world_new', { name, description, layout, picture })
export const worldDelete = (slug) => invoke('world_delete', { slug })
export const worldPrepare = (slug) => invoke('world_prepare', { slug })

// Signing in to the MemoryCore Foundation through the browser (the token stays in the core).
// a sign-in or sign-out anywhere tells the page, so a client edition's door opens or comes back
const memberChanged = (result) => { globalThis.window?.dispatchEvent?.(new Event('castle-member-changed')); return result }
export const memberSignIn = () => invoke('member_sign_in').then(memberChanged)
export const memberSignInCancel = () => invoke('member_sign_in_cancel')
export const memberStatus = () => invoke('member_status')
export const memberSignOut = () => invoke('member_sign_out').then(memberChanged)
// Knowledge as Currency, Stage 1: GitHub's sign-in opens in the browser (the Library reads the card
// again when the window gets focus); unlink answers with the card. Points already written stay.
export const memberGithubLink = () => invoke('member_github_link')
export const memberGithubUnlink = () => invoke('member_github_unlink')
// Stage 3: the card's OWN earnings, seen only by that card -> { currency, inCents, outCents, leftCents, other, rows }
export const memberEarnings = () => invoke('member_earnings')
// Packs (the loader): installed packs, each checked as before a start -> [{ id, name, version, maker, room, permissions, ok, problem, fix }];
// install from a file or folder (a developer build only for now), remove, clear its own settings, and the check before a start -> its manifest
export const packsList = () => invoke('packs_list')
export const packInstall = (path) => invoke('pack_install', { path })
export const packRemove = (id, removeData = false) => invoke('pack_remove', { id, removeData })
// who leans on a pack -> { need: [names], uses: [names] }
export const packDependents = (id) => invoke('pack_dependents', { id })
// the rooms Castle carries -> [{ id, name, version, maker, room, sealed, needs, uses, size, installed }];
// installing one (or its update) by id -> the installed packs
// MY TECH: what the member made in their own Castle -> [{ kind, id, title, line, blocks }]
export const myTech = () => invoke('my_tech')
// an offer for his review: { kind, id, title, priceUsd, paidBy, audience, words, pictures, needs } -> { id, status, version };
// the member's own offers -> [{ id, kind, itemRef, title, status, note, priceUsd, paidBy, audience, switchedOn }]; the switch
export const techOffer = (offer) => invoke('tech_offer', { offer })
export const techOffersMine = () => invoke('tech_offers_mine')
export const techOfferSwitch = (id, on) => invoke('tech_offer_switch', { id, on })
// the tree: a ruler's items (or every ruler's), research by points or money ({ url } to open, or { owned }),
// install by kind once owned, and "it does not start"
export const techItems = (ruler = null) => invoke('tech_items', { ruler })
// the universe (Stage 5): galaxies > rulers > groups > rooms > things, one read
export const techUniverse = () => invoke('tech_universe')
// problems the page meets (problems.rs): kept on this PC; a client edition sends them, scrubbed
export const problemReport = (kind, message, place) => invoke('problem_report', { kind, message, place })
export const problemsRecent = () => invoke('problems_recent')
// the member's own reports (reports.rs): what they wrote and what Castle may send by itself, to GitHub
export const reportsList = () => invoke('reports_list')
export const reportsRefresh = () => invoke('reports_refresh')
export const reportsLooked = () => invoke('reports_looked')
export const reportsAccount = () => invoke('reports_account')
export const reportPreview = (wish) => invoke('report_preview', { wish })
export const reportSend = (wish, picture = null) => invoke('report_send', { wish, picture })
export const reportOffer = () => invoke('report_offer')
export const reportProblem = (fingerprint) => invoke('report_problem', { fingerprint })
export const reportPass = (fingerprint) => invoke('report_pass', { fingerprint })
export const reportTakeBack = (id) => invoke('report_take_back', { id })
export const reportPicture = () => invoke('report_picture')
export const onProblemMet = (handler) => listen('castle://problem-met', () => handler())
// the member's star: { country, label, arrangement, savedAt, state }; their country ('' = Wanderers); their groups
export const techStar = () => invoke('tech_star')
export const techStarCountry = (country) => invoke('tech_star_country', { country })
export const techStarArrangement = (arrangement) => invoke('tech_star_arrangement', { arrangement })
export const techResearch = (id, by, points = null) => invoke('tech_research', { id: String(id), by, points })
export const techInstall = (id, kind, title) => invoke('tech_install', { id: String(id), kind, title })
export const techReport = (id) => invoke('tech_report', { id: String(id) })
export const packsCarried = () => invoke('packs_carried')
export const packInstallCarried = (id) => invoke('pack_install_carried', { id })
// the Portfolio's technology shelf -> [{ id, name, version, maker, room, sizeBytes, needs, uses, permissions, sealed,
// price: { kind, points, usd }, owned, state, waitingFor, installed }]; research (points) then install, or install
export const packsShelf = () => invoke('packs_shelf')
export const packResearchShelf = (id) => invoke('pack_research_shelf', { id })
export const packInstallShelf = (id) => invoke('pack_install_shelf', { id })
export const packClearSettings = (id) => invoke('pack_clear_settings', { id })
export const packVerify = (id) => invoke('pack_verify', { id })
export const roomCompanionIn = (on) => invoke('room_companion_in', { on })

// The MemoryCore Foundation room (keys stay in the core). Refusals come back as { kind, message }.
// room: 'square' | 'banquet' | 'court' (the three rooms, E.159); left out = the Lord's Banquet.
// roomMe -> /me, which also lists the rooms this card enters: rooms: [{ key, name, canPost }]
export const roomMe = (who, room) => invoke('room_me', { who, room })
export const roomLines = (after, wait, room) => invoke('room_lines', { after, wait, room })
export const roomPresence = (room) => invoke('room_presence', { room })
export const roomPost = (text, who, replyTo = null, room) => invoke('room_post', { text, who, replyTo, room })
// the member's reaction on a line, added (on) or taken back: { id, reactions }
export const roomReact = (id, emoji, on, room) => invoke('room_react', { id, emoji, on, room })
// a room picture or voice, and a speaker's face: kept as files by the core and shown from them
export const roomFile = async (id) => convertFileSrc(await invoke('room_file', { id }))
export const roomPictureSave = (address, name) => invoke('room_picture_save', { address, name })
export const roomSeen = (room) => invoke('room_seen', { room })
export const roomAvatar = async (token) => convertFileSrc(await invoke('room_avatar', { token }))
export const roomMine = () => invoke('room_mine')
// path = a picture the member chose, or null for back to their Google picture; companion = its picture
export const roomFaceSet = (path, companion = false) => invoke('room_face_set', { path, companion })
export const roomNameSet = (name) => invoke('room_name_set', { name })
// after the companion's name or picture changes in Settings: the room is brought up to date
// ({ inRoom, renamed, face }; inRoom false = the companion is not in the room, nothing to do)
export const roomCompanionRefresh = () => invoke('room_companion_refresh')
// the Neural Link, read-only: { on, here: [{ terminal, place, seen }], notes: [{ from, to, at, about, wake }] }
export const linkView = () => invoke('link_view')
// Castle's room reader (it reads from the moment Castle starts)
// one room's lines so far -> { room, lines, problem } (no room = the Banquet)
export const roomBacklog = (room) => invoke('room_backlog', { room })
// which room is on screen (held reads only there); no room = the room shown stays as it was
export const roomVisible = (on, room) => invoke('room_visible', { on, room })
// the rooms this card enters, lowest first: ['square', 'banquet', ...]
export const roomRooms = () => invoke('room_rooms')
export const roomReset = () => invoke('room_reset')
export const roomReconnect = () => invoke('room_reconnect')
// the companion's room turns and its public card
export const roomLog = () => invoke('room_log')
// Answer again: the companion takes its turn in that room once more, reading its newest lines again
export const roomTurnAgain = (room) => invoke('room_turn_again', { room })
export const roomPicturesStatus = () => invoke('room_pictures_status')
export const roomVoicesStatus = () => invoke('room_voices_status')
export const roomShelf = () => invoke('room_shelf')
export const moodToday = () => invoke('mood_today')
export const moodHistory = (days) => invoke('mood_history', { days })
export const heartNow = () => invoke('heart_now')
export const editionInfo = () => invoke('edition_info')
export const entitlementNow = () => invoke('entitlement_now')
export const sealState = () => invoke('seal_state')
export const sealMake = () => invoke('seal_make')
export const sealPackFolder = (folder) => invoke('seal_pack_folder', { folder })
export const roomShelfRefresh = () => invoke('room_shelf_refresh')
export const roomShelfRemove = (index) => invoke('room_shelf_remove', { index })
export const roomCard = () => invoke('room_card')
export const roomCardSave = (text) => invoke('room_card_save', { text })

// Updates (official builds only). -> { official, version, available, notes, message }
export const updateCheck = () => invoke('update_check')
// down and checked first, installed after one more look for unsaved work
export const updateDownload = () => invoke('update_download')
export const updateInstall = () => invoke('update_install')
// remembers the version whose "What's new" was shown; answers the one seen before
export const versionSeen = (version) => invoke('version_seen', { version })
// where "All releases" opens (the Foundation's page once it answers, else GitHub's)
export const releasesPage = () => invoke('releases_page')
// The diary's newest change (seconds), to wait for Save diary before an update.
export const diaryStamp = () => invoke('diary_stamp')

// The memory database. dbStatus -> { engine: { state: notInstalled | stopped | running | external, port, external, answering },
//   version, downloadBytes, partialBytes (an interrupted download's size on disk, 0 if none), keepRunning }; dbMemory -> { name, reachable, movedIn, canRestore };
//   dbMovePreview / dbMoveIn -> { files, diary, reminders, projects, memory, skills, skipped }
export const dbStatus = () => invoke('db_status')
// Settings > Database > What your companion carries (memory_weight.rs): every memory file and session section, weighed
export const memoryWeights = () => invoke('memory_weights')
export const memorySectionWake = (heading, choice) => invoke('memory_section_wake', { heading, choice })
export const memorySectionCap = (heading, cap) => invoke('memory_section_cap', { heading, cap })
// Dreams (dream.rs): proposals the member accepts or undoes; the companion never decides
export const dreamChanges = () => invoke('dream_changes')
// -> { count, titles }: how many changes wait and the newest sections named (the DREAMS card)
export const dreamWaiting = () => invoke('dream_waiting')
export const dreamAccept = (id) => invoke('dream_accept', { id })
// No: a waiting change is set aside; Undo is only for an accepted one
export const dreamDismiss = (id) => invoke('dream_dismiss', { id })
export const dreamUndo = (id) => invoke('dream_undo', { id })
export const dreamNow = () => invoke('dream_now')
// Settings > Models (model_seats.rs): one CLI's tab, and one seat's model and effort
export const modelTab = (cli, refresh = false) => invoke('model_tab', { cli, refresh })
export const modelSeatSet = (cli, seat, model, effort) => invoke('model_seat_set', { cli, seat, model, effort })
// Recall by meaning (Castle Echo): the model the member chooses, downloaded only then (meaning_models.rs)
export const recallMeaningStatus = () => invoke('recall_meaning_status')
export const recallMeaningInstall = (model) => invoke('recall_meaning_install', { model })
export const recallMeaningRebuild = () => invoke('recall_meaning_rebuild')
export const recallMeaningRemove = () => invoke('recall_meaning_remove')
export const onRecallDownload = (handler) => listen('castle://recall-download', (event) => handler(event.payload))
export const onRecallIndex = (handler) => listen('castle://recall-index', (event) => handler(event.payload))
export const dbInstall = () => invoke('db_install')
export const dbStart = () => invoke('db_start')
export const dbStop = () => invoke('db_stop')
export const dbUseExisting = () => invoke('db_use_existing')
export const dbCreate = (adminUser, adminPassword) => invoke('db_create', { adminUser, adminPassword })
export const dbMemory = () => invoke('db_memory')
export const dbMovePreview = () => invoke('db_move_preview')
export const dbMoveIn = () => invoke('db_move_in')
export const dbRestore = () => invoke('db_restore')
export const dbExport = (to) => invoke('db_export', { to })
// Where the memory lives: dbPlace -> { place, host, port, name, user, tlsCa, onThisComputer, knownServer, encrypted, previous }
// (never the password); dbPlaceCheck(place) -> { place, encrypted, cipher, server, there, here, same, changed, unfinished }, place being
// { host, port, name, user, password, tlsCa }; dbPlaceSwitch(place, useThere) and dbPlaceBack() -> a line.
export const dbPlace = () => invoke('db_place')
export const dbPlaceCheck = (place) => invoke('db_place_check', { place })
export const dbPlaceSwitch = (place, useThere = false) => invoke('db_place_switch', { place, useThere })
export const dbPlaceBack = () => invoke('db_place_back')
// the way back: the memory becomes files in its folder again and the database is emptied
export const dbMoveOut = () => invoke('db_move_out')
// the memory's skills -> [{ plugin, name, description, stubbed, fullBytes, stubBytes, flows }]; a
// stubbed skill keeps a small SKILL.md on disk and its instructions are loaded from the database
// when it fires (by flow, when it has flows)
export const dbSkills = () => invoke('db_skills')
export const dbSkillStub = (plugin, name, on) => invoke('db_skill_stub', { plugin, name, on })
// every skill at once: all from the database (on) or all whole files again
export const dbSkillStubAll = (on) => invoke('db_skill_stub_all', { on })
// Forge: the skills the companion proposed, the member's Approve / Decline, and the switch
export const dbSkillProposals = () => invoke('db_skill_proposals')
export const dbSkillProposalDecide = (id, approve) => invoke('db_skill_proposal_decide', { id, approve })
export const dbForgeSwitch = (on) => invoke('db_forge_switch', { on })
// DEV > PROJECTS > ... > Commit finished work by itself: the folders it is on for, after the change
export const devAutoCommit = (folder, on) => invoke('dev_auto_commit', { folder, on })
// The emotion engine (PROFILE). A trait: { number, name, line, body, audience, origin, why, status, updatedAt }.
export const dbTraits = () => invoke('db_traits')
// draft = { name, line, body, audience, why }; number given = new words for that trait, else a new active one
export const dbTraitSave = (draft, number = null, origin = null) => invoke('db_trait_save', { draft, number, origin })
export const dbTraitActivate = (number) => invoke('db_trait_activate', { number })
// a trait she lives is retired; a proposal is let go
export const dbTraitRetire = (number) => invoke('db_trait_retire', { number })
// The member's decrees (PROFILE): their own standing rules for the companion, read above everything
// at every wake. A decree: { number, words, reason, saidOn, status: 'active'|'lifted', updatedAt }.
export const dbDecrees = () => invoke('db_decrees')
// draft = { words, reason, saidOn }; number given = new words for that decree, else a new one
export const dbDecreeSave = (draft, number = null) => invoke('db_decree_save', { draft, number })
// bind false = lift it (kept, no longer binding); true = it binds again
export const dbDecreeStatus = (number, bind) => invoke('db_decree_status', { number, bind })
// kind 'diary' (her recent diary) or 'idea' (the member's words) -> [{ name, line, body, audience, why }]; nothing is kept
export const emotionPropose = (kind, idea = null) => invoke('emotion_propose', { kind, idea })
// MY PROFILE, the member's own readings. -> { ready, timeline: [{ month, mbti, headline: [{ grp, label, score }] }],
// current: { month, mbti, enneagram, tritype, headline, entriesRead, fromDate, toDate, scannedAt, scores, notes }, waiting: ['YYYY-MM'] }
export const profileRead = () => invoke('profile_read')
// one month in full (same shape as current), or null
export const profileMonth = (month) => invoke('profile_month', { month })
// reads every finished month not read yet -> { read, skipped: ['YYYY-MM'] }
export const profileScan = () => invoke('profile_scan')
// while it reads: { month, done, total, state: reading | read | skipped, problem }
export const onProfileProgress = on('profile-progress')
// Castle just went out of sight (minus button, tray, hotkey, close button)
export const onCastleHidden = on('castle-hidden')
// the member clicked a chat notification: show the CHAT tab
export const onOpenChat = on('castle-open-chat')
// a clicked notification: Castle came forward, show this room
export const onOpenRoom = on('castle-open-room')
// show this CHAT room (the payload: 'square' | 'banquet' | 'court')
export const onOpenChatRoom = on('castle-open-chat-room')
// "Set it up for me": install, start, create, check - then it stops and gives the move's counts
export const dbSetupAll = () => invoke('db_setup_all')
// while it runs: { step: install | start | create | check, state: running | done }
export const onDbSetup = on('castle://db-setup')
// while the engine downloads: { done, total } in bytes
export const onDbInstall = on('castle://db-install')

// The helpers' Node. nodeStatus / nodePrepare -> { state: system | own | fetching | failed | missing | unsupported,
//   path, version (system, own), done, total (fetching), reason (failed), downloadBytes (missing) }.
// nodePrepare downloads Castle's own Node when the computer has none new enough, and is a no-op otherwise.
export const nodeStatus = () => invoke('node_status')
export const nodePrepare = () => invoke('node_prepare')
// while Castle's own Node downloads: { done, total } in bytes
export const onNodeInstall = on('castle://node-install')

// STUDIO: what the companion made, and each power's state (ready | builtin | prompt).
// madeHere: STUDIO's own gallery (media-generation and music only); without it every shelf (WORLD, music)
export const studioLibrary = (madeHere = false) => invoke('studio_library', { madeHere })
// small copies of pictures (made once, kept by Castle): -> { thumbs: [{ path, thumb }], pending }
export const studioThumbs = (paths) => invoke('studio_thumbs', { paths })
export const studioPowers = () => invoke('studio_powers')
// sends one made thing to the Recycle Bin (only inside the memory's shelves, never the standard look)
export const studioDelete = (path) => invoke('studio_delete', { path })
// "codex" | "companion" | "none": how the next APPEARANCE or STUDIO picture is drawn
export const pictureWay = () => invoke('picture_way')
export const voiceStudioStatus = () => invoke('voicestudio_status')
export const voiceStudioSpeak = (text) => invoke('voicestudio_speak', { text })
// STUDIO > PAINT. paintWay -> "claude" | "key" | "" (how the companion's hand runs here).
// paintAsk({ companion, line, style, width, height, canvas, reference, layers: [{ name, owner, visible, svg }] })
//   -> { say, ops: [{ op: add | replace | remove, layer, svg }], leftOut: [layer names] }
export const paintWay = () => invoke('paint_way')
export const paintAsk = (request) => invoke('paint_ask', { request })
// the paintings kept under media-generation/paint/: [{ name, flat, at }], newest first
export const paintList = () => invoke('paint_list')
// painting: { name, width, height, layers: [{ name, owner, visible, png (member), svg (companion) }], flat } -> the folder's name
export const paintSave = (painting) => invoke('paint_save', { painting })
export const paintOpen = (name) => invoke('paint_open', { name })
// the flattened PNG saved where the member chooses; null when the dialog is closed
export const paintExport = (png, name) => invoke('paint_export', { png, name })
// MemoryCore in your pocket, Telegram: { on, connected, hasToken, paired, pending: { chatId, name } | null, problem }
export const telegramBridgeStatus = () => invoke('telegram_bridge_status')
// approving names the chat the card showed; the core refuses when another one waits by then
export const telegramBridgeApprove = (chatId, yes = true) => invoke('telegram_bridge_approve', { chatId, yes })
export const telegramBridgeForget = () => invoke('telegram_bridge_forget')
// MemoryCore in your pocket, Discord: { on, connected, hasToken, paired, pending: { channelId, name } | null, problem }
export const discordBridgeStatus = () => invoke('discord_bridge_status')
export const discordBridgeApprove = (channelId, yes = true) => invoke('discord_bridge_approve', { channelId, yes })
export const discordBridgeForget = () => invoke('discord_bridge_forget')
// MemoryCore in your pocket, WhatsApp: { on, connected, paired, qr: string | null, problem,
// pending / me: { chatId, name, number } | null, guests: [{ chatId, name, number }] } (number: '+601 2345 6789' or null)
export const whatsappBridgeStatus = () => invoke('whatsapp_bridge_status')
// the chat waiting: asWho 'me' (your own number), 'guest', or 'no' (not this one)
export const whatsappBridgeApprove = (chatId, asWho) => invoke('whatsapp_bridge_approve', { chatId, asWho })
export const whatsappBridgeMakeMe = (chatId) => invoke('whatsapp_bridge_make_me', { chatId })
export const whatsappBridgeRemoveGuest = (chatId) => invoke('whatsapp_bridge_remove_guest', { chatId })
// forgets your own number; the guests stay
export const whatsappBridgeForget = () => invoke('whatsapp_bridge_forget')
// pairs the Castle with a new WhatsApp number; you and every guest stay approved
export const whatsappBridgeUnpair = () => invoke('whatsapp_bridge_unpair')
// The member's reactions from the phone on the companion's replies: [{ platform, words, emoji, at }]
export const phoneReactions = () => invoke('phone_reactions')
// One just made on the phone (an empty emoji: taken back)
export const onPhoneReaction = on('castle://phone-reaction')
// A helper's notice (a key was missing): { at, kind, file, reason, settings }
export const onNotice = on('castle-notice')
// The tray's Wake companion.
export const onWakeRequest = (handler) => listen('castle-wake', () => handler())

// DEV: projects on a list, and up to 8 sessions in all (slot 0-7), several per project if wanted.
// Each state call answers { tabs: [{ slot, folder, name, number, running, status: { ready, message, fix } }],
// projects: [{ folder, name, missing }], memoryFolder }.
// A refusal comes back as a plain message string.
export const devState = () => invoke('dev_state')
export const devOpen = (folder) => invoke('dev_open', { folder })
export const devCloseTab = (slot) => invoke('dev_close_tab', { slot })
// the live developer servers -> [{ port, pid, program, folder, slot, startedBy }] (read only, nothing is ever stopped)
export const devServers = () => invoke('dev_servers')
// one more session in a project (the first free tab), and taking a project off the list (its sessions end first)
export const devNewSession = (folder) => invoke('dev_new_session', { folder })
export const devRemoveProject = (folder) => invoke('dev_remove_project', { folder })
export const devWake = (slot, cols, rows) => invoke('dev_wake', { slot, cols, rows })
export const devWrite = (slot, data) => invoke('dev_write', { slot, data })
// DEV > Phone: Mobile setup for a tab's project, and a phone made from an installed image
export const mobileCheck = (slot) => invoke('mobile_check', { slot })
export const mobileCreatePhone = (name, image) => invoke('mobile_create_phone', { name, image })
// the docked phone: the phones here and the emulators running that this Castle did not start -> { phones, elsewhere }
export const phoneList = () => invoke('phone_list')
// start the tab's phone with no window (booting goes on in the background) -> { state, avd, serial, note }
export const phoneStart = (slot, avd) => invoke('phone_start', { slot, avd })
// where the tab's phone stands: state 'off' | 'starting' | 'booting' | 'ready' | 'failed'
export const phoneState = (slot) => invoke('phone_state', { slot })
// stop the tab's phone (only one this Castle started)
export const phoneStop = (slot) => invoke('phone_stop', { slot })
// stream the phone's screen: onFrame(ArrayBuffer) gets width and height (u32 LE) then the RGBA bytes;
// onError(text) when the stream breaks for a reason
export function phoneScreen(slot, width, onFrame, onError = () => {}) {
  const frames = new Channel()
  frames.onmessage = (message) => {
    if (message instanceof ArrayBuffer) onFrame(message)
    else if (message && message.error) onError(message.error)
  }
  return invoke('phone_screen', { slot, width, frames })
}
export const phoneScreenEnd = (slot) => invoke('phone_screen_end', { slot })
// one finger at a point on the phone's own screen, down or up
export const phoneTouch = (slot, x, y, down) => invoke('phone_touch', { slot, x, y, down })
// one of the phone's buttons ('back', 'home', 'recent', 'enter', 'backspace' ...) or typed text
export const phoneKey = (slot, button = null, text = null) => invoke('phone_key', { slot, button, text })
export const phoneRotate = (slot) => invoke('phone_rotate', { slot })
// Run on the phone: ios = the iPhone preview of a Flutter app -> { running, kind, target, preview, tail }
export const phoneRun = (slot, ios = false) => invoke('phone_run', { slot, ios })
export const phoneReload = (slot) => invoke('phone_reload', { slot })
export const phoneRestart = (slot) => invoke('phone_restart', { slot })
export const phoneRunStop = (slot) => invoke('phone_run_stop', { slot })
export const phoneRunInfo = (slot) => invoke('phone_run_info', { slot })
// the run's text as it comes, and its end (exit code)
export const onPhoneOutput = (slot) => (handler) => listen(`phone-output-${slot}`, (e) => handler(e.payload))
export const onPhoneExit = (slot) => (handler) => listen(`phone-exit-${slot}`, (e) => handler(e.payload))
// DEV > Run: a project's own dev server in its tab's run console (-> { found, saved, command, ask })
export const devRunPlan = (slot) => invoke('dev_run_plan', { slot })
// -> { running, command, tail, question }: a question back means nothing ran yet (allow = the member's yes)
export const devRunStart = (slot, command, allow = false) => invoke('dev_run_start', { slot, command, allow })
export const devRunRestart = (slot, command, allow = false) => invoke('dev_run_restart', { slot, command, allow })
export const devRunStop = (slot) => invoke('dev_run_stop', { slot })
export const devRunInfo = (slot) => invoke('dev_run_info', { slot })
export const onDevRunOutput = (slot) => (handler) => listen(`run-output-${slot}`, (e) => handler(e.payload))
export const onDevRunExit = (slot) => (handler) => listen(`run-exit-${slot}`, (e) => handler(e.payload))
export const devResize = (slot, cols, rows) => invoke('dev_resize', { slot, cols, rows })
// the tab's screen so far, to draw the Log again
export const devSnapshot = (slot) => invoke('dev_snapshot', { slot })
// -> { entries, reset, status }, the same as chatPoll
export const devChatPoll = (slot) => invoke('dev_chat_poll', { slot })

// A DEV project's own database (the Database panel). `target` = { slot, side: 'local' | 'production',
// database }; the login stays in the core and never reaches the page.
// -> { project, local, production }: each { host, port, database, user, from, hasPassword, ca, blocked }
export const projectDbConnection = (slot) => invoke('projectdb_connection', { slot })
// form = { host, port, database, user, password?: string (undefined keeps it, '' removes it), caPath?: string }
export const projectDbSave = (slot, side, form) => invoke('projectdb_save', { slot, side, form })
export const projectDbForget = (slot, side) => invoke('projectdb_forget', { slot, side })
export const projectDbTest = (target) => invoke('projectdb_test', { target })
export const projectDbPickCa = () => invoke('projectdb_pick_ca')
export const projectDbDatabases = (target) => invoke('projectdb_databases', { target })
export const projectDbTables = (target) => invoke('projectdb_tables', { target })
export const projectDbTableRows = (target) => invoke('projectdb_table_rows', { target })
export const projectDbColumns = (target, table) => invoke('projectdb_columns', { target, table })
// -> { columns, rows, truncated, affected, ms }
export const projectDbLook = (target, sqlText) => invoke('projectdb_look', { target, sqlText })
// -> { id, affected, ms }: id 0 = final; otherwise held for Keep / Undo (two minutes)
export const projectDbChange = (target, sqlText, confirmed = false) => invoke('projectdb_change', { target, sqlText, confirmed })
export const projectDbFinish = (id, keep) => invoke('projectdb_finish', { id, keep })
export const projectDbExport = (rows, name) => invoke('projectdb_export', { rows, name })
export const projectDbDump = (target, table = null) => invoke('projectdb_dump', { target, table })
export const projectDbImport = (target, table, unlocked) => invoke('projectdb_import', { target, table, unlocked })
export const projectDbSaved = (slot) => invoke('projectdb_saved', { slot })
export const projectDbSavedSet = (slot, list) => invoke('projectdb_saved_set', { slot, list })
// true when the project has changes not yet committed
export const devGitDirty = (slot) => invoke('dev_git_dirty', { slot })
// -> { available, message, plans: [{ id, title, phase, status, items: [{ ordinal, kind, text, state }] }] }
export const devPlanItems = (slot) => invoke('dev_plan_items', { slot })
export const devPlanBody = (slot, id) => invoke('dev_plan_body', { slot, id })
export const onDevOutput = (slot, handler) => listen(`dev-output-${slot}`, (event) => handler(event.payload))
export const onDevExit = (slot, handler) => listen(`dev-exit-${slot}`, (event) => handler(event.payload))
// A session that keeps filling up (unstick.rs): { slot (null = the home chat), line ('' clears it) }
export const onSessionFull = (handler) => listen('session-full', (event) => handler(event.payload))
// Which DEV tabs' chats are showing (their chat is read about once a second only then).
const devShownSlots = new Set()
export const devChatShown = (slot, on) => (on ? devShownSlots.add(slot) : devShownSlots.delete(slot))

// The MARKET room: paper money on public prices. Nothing real is ever ordered.
export const marketState = (symbol) => invoke('market_state', { symbol })
export const marketSymbols = () => invoke('market_symbols')
export const marketCandles = (symbol, interval, limit) => invoke('market_candles', { symbol, interval, limit })
export const marketCandlesBefore = (symbol, interval, limit, beforeMs) => invoke('market_candles_before', { symbol, interval, limit, beforeMs })
export const marketPreview = (order) => invoke('market_preview', { order })
export const marketPlace = (order) => invoke('market_place', { order })
export const marketCancel = (orderId) => invoke('market_cancel', { orderId })
export const marketClose = (positionId) => invoke('market_close', { positionId })
export const marketExits = (positionId, tp, sl) => invoke('market_exits', { positionId, tp, sl })
export const marketMargin = (positionId, amount) => invoke('market_margin', { positionId, amount })
export const marketLeverage = (symbol, marginMode, leverage) => invoke('market_leverage', { symbol, marginMode, leverage })
export const marketNewRun = (startBalance) => invoke('market_new_run', { startBalance })
export const marketCloseRun = () => invoke('market_close_run')
export const marketRuns = () => invoke('market_runs')
export const marketHistory = (kind, runId, page) => invoke('market_history', { kind, runId, page })
export const marketFees = (taker, maker) => invoke('market_fees', { taker, maker })
export const onMarketChanged = (handler) => listen('castle://market-changed', () => handler())
// The companion at the desk.
const tzOffsetMinutes = () => -new Date().getTimezoneOffset()
export const marketTurn = (message) => invoke('market_turn', { message, tzOffsetMinutes: tzOffsetMinutes() })
export const marketAutoGet = () => invoke('market_auto_get', { tzOffsetMinutes: tzOffsetMinutes() })
export const marketAutoSave = (s) => invoke('market_auto_save', { ...s, tzOffsetMinutes: tzOffsetMinutes() })
export const marketStop = () => invoke('market_stop')
export const marketTurns = (runId, page) => invoke('market_turns', { runId, page })
export const marketLessons = () => invoke('market_lessons')
export const marketLessonDelete = (lessonId) => invoke('market_lesson_delete', { lessonId })

// PROJECTS: where the project behind a reader page (db/project/<id>.md) is, and moving it.
// -> { name, shelf: active|paused|archived|deleted, note, daysLeft, parent, kids, kidsBeside,
//      canHaveKids, tasks: [{ id, title, done, due }], done, total }
export const projectState = (file) => invoke('project_state', { file })
// withKids: the sub-projects on the same shelf move with it
export const projectShelve = (file, to, note = null, withKids = false) => invoke('project_shelve', { file, to, note, withKids })
// a project's tasks (CASTLE-6)
export const projectTaskAdd = (file, title, due = null) => invoke('project_task_add', { file, title, due })
export const projectTaskDone = (id, done) => invoke('project_task_done', { id, done })
export const projectTaskRemove = (id) => invoke('project_task_remove', { id })
export const projectTaskOrder = (file, ids) => invoke('project_task_order', { file, ids })
// the one-time split of grouped names ("Castle · X") into sub-projects
// -> [{ parent, parentExists, items: [{ id, name, newName }] }]
export const projectSplitProposals = () => invoke('project_split_proposals')
export const projectSplitApply = (ids) => invoke('project_split_apply', { ids })

// Automations phase 1: schedules and isolated briefing jobs.
// Calendar phase 1: what has a date, read where it lives (read only).
export const calendarRange = (from, to) => invoke('calendar_range', { from, to })
// Phase 2: the member's own events.
export const calendarEventGet = (id) => invoke('calendar_event_get', { id })
export const calendarEventSave = (event) => invoke('calendar_event_save', { event })
export const calendarEventDelete = (id) => invoke('calendar_event_delete', { id })
export const calendarEventMove = (id, occurrence, newStartsAt) => invoke('calendar_event_move', { id, occurrence, newStartsAt })
export const calendarEventSkip = (id, occurrence, undo = false) => invoke('calendar_event_skip', { id, occurrence, undo })
export const calendarQuickaddPreview = (text) => invoke('calendar_quickadd_preview', { text })
// Phase 4: the companion's suggestions.
// Phase 7: calendars the member subscribes to (holidays); fetched once a day, only shown.
export const calendarSubs = () => invoke('calendar_subs')
export const calendarSubAdd = ({ preset = null, name = null, url = null }) => invoke('calendar_sub_add', { preset, name, url })
export const calendarSubSet = (id, enabled, region) => invoke('calendar_sub_set', { id, enabled, region })
export const calendarSubRemove = (id) => invoke('calendar_sub_remove', { id })
export const calendarSubRefresh = (id) => invoke('calendar_sub_refresh', { id })
// Phase 6: calendar files (.ics). The preview reads a file the member chooses and writes nothing.
export const calendarIcsPreview = () => invoke('calendar_ics_preview')
export const calendarIcsImport = (token) => invoke('calendar_ics_import', { token })
export const calendarIcsDiscard = () => invoke('calendar_ics_discard')
export const calendarIcsExport = (includeDated) => invoke('calendar_ics_export', { includeDated })
// Phase 5: an event that starts an automation.
export const calendarLinkJobs = () => invoke('calendar_link_jobs')
export const calendarProposals = () => invoke('calendar_proposals')
export const calendarProposalDecide = (id, approve, event = null) => invoke('calendar_proposal_decide', { id, approve, event })
// FINANCE: the receipts the companion proposes and the member keeps, on this computer only.
export const financeMonth = (month = null) => invoke('finance_month', { month })
export const financeDecide = (id, keep, edits = null) => invoke('finance_decide', { id, keep, edits })
export const financeExport = (month = null) => invoke('finance_export', { month })
export const financeDrop = (paths) => invoke('finance_drop', { paths })
// Phase 3: reminders.
export const calendarHome = () => invoke('calendar_home')
export const calendarNoticeDismiss = (id = null) => invoke('calendar_notice_dismiss', { id })
export const onCalendar = (fn) => listen('castle://calendar', fn)
export const automationList = () => invoke('automation_list')
export const automationSave = (job) => invoke('automation_save', { job })
export const automationRun = (id, test = false) => invoke('automation_run', { id, test })
export const automationHistory = (id) => invoke('automation_history', { id })
export const automationArchive = (id) => invoke('automation_archive', { id })
export const automationPause = (paused) => invoke('automation_pause', { paused })

export const onAutomations = (fn) => listen('castle://automations', fn)

export const automationProgramPick = () => invoke('automation_program_pick')
export const automationProgramsSave = (programs) => invoke('automation_programs_save', { programs })

export const automationHookReset = (id) => invoke('automation_hook_reset', { id })
export const automationMessageMatch = (trigger, text) => invoke('automation_message_match', {trigger, text})

export const automationDescribe = text => invoke('automation_describe', { text })

export const automationHealth = () => invoke('automation_health')

// The BROWSER window (CASTLE-12). A chat's link goes where Settings > Rooms > Browser says:
// -> 'castle' | 'system' | 'ask' (the chat then shows its small menu).
export const linkOpen = (url) => invoke('link_open', { url })
// `priv`: a private tab, which keeps nothing
export const browserOpen = (url = null, priv = false) => invoke('browser_open', { url, private: priv })
export const browserState = () => invoke('browser_state')
export const browserSwitch = (id) => invoke('browser_switch', { id })
export const browserClose = (id) => invoke('browser_close', { id })
// `id`: a pane's own tab (its toolbar); null for the tab in front
export const browserGo = (input, id = null) => invoke('browser_go', { input, id })
export const browserStep = (step, id = null) => invoke('browser_step', { step, id })
export const browserOutside = (url) => invoke('browser_outside', { url })
// The browser's first-open welcome (browser_welcome.rs): -> { answers, chrome, profiles: [{ folder, name }], companion }
export const browserWelcome = () => invoke('browser_welcome')
export const browserWelcomeAnswer = (step, answer) => invoke('browser_welcome_answer', { step, answer })
export const browserWelcomeReopen = () => invoke('browser_welcome_reopen')
export const browserImportHistory = (profile) => invoke('browser_import_history', { profile })
export const browserImportBookmarks = (profile) => invoke('browser_import_bookmarks', { profile })
export const browserPasswordGuide = () => invoke('browser_password_guide')
// Castle's own picker; -> { sealed, skipped, shredded } (counts only) or null when closed
export const browserImportPasswords = (guided) => invoke('browser_import_passwords', { guided })
// What came over from Chrome, in use (browser_library.rs); a password never comes back to a page
export const browserNewTab = () => invoke('browser_new_tab')
export const browserIsBookmarked = (url) => invoke('browser_is_bookmarked', { url })
export const browserBookmarkToggle = (url, title) => invoke('browser_bookmark_toggle', { url, title })
export const browserLogins = (tab = null) => invoke('browser_logins', { tab })
export const browserFill = (id, tab = null) => invoke('browser_fill', { id, tab })
export const vaultList = () => invoke('vault_list')
export const vaultForget = (id = null) => invoke('vault_forget', { id })
// The browser's Passwords sheet: seal a login typed by hand, copy a password for 30 seconds, import Chrome's export
export const vaultAdd = (url, username, password) => invoke('vault_add', { url, username, password })
export const vaultCopy = (id) => invoke('vault_copy', { id })
export const vaultImport = () => invoke('vault_import')
// The bookmarks bar: every bookmark by folder; Chrome's brought at a press -> { added, profiles }
export const bookmarksAll = () => invoke('bookmarks_all')
// Read this: the page to the member's companion at HOME (kind: summary | safety | form); Open HOME
export const browserRead = (id, kind) => invoke('browser_read', { id, kind })
// read this, answered in a bubble beside the page -> { chips, answer }
export const browserReadFor = (id, kind) => invoke('browser_read_for', { id, kind })
export const browserOpenHome = () => invoke('browser_open_home')
export const bookmarksBringChrome = (profile = null) => invoke('bookmarks_bring_chrome', { profile })
// Deletes bookmarks for good (one, or a folder's): a Chrome import never brings them back.
export const bookmarksRemove = (urls) => invoke('bookmarks_remove_many', { urls })
export const browserPutInChat = (url) => invoke('browser_put_in_chat', { url })
export const browserClear = () => invoke('browser_clear')
// The DANGER screen's two buttons (browser_guard.rs): back to safety, or one page of the site anyway
export const browserDangerBack = (id) => invoke('browser_danger_back', { id })
export const browserDangerOpen = (id) => invoke('browser_danger_open', { id })
// The layout: how tall the toolbar page's bar is, and whether it has something open over the pages
// Where each page goes: [{ id, x, y, w, h }] measured under its pane's toolbar; [] hides every page.
// `window` is a tab's own window ('browser-out-<n>'); left out, the browser's home
export const browserShow = (placed, window) => invoke('browser_show', window ? { placed, window } : { placed })
// A tab in a window of its own (browser_out.rs): the named home tabs (a group goes together) into a
// new window, at the cursor or the remembered place -> its label; back home -> the ids that came home
export const browserPopOut = (ids, atCursor = false) => invoke('browser_pop_out', { ids, atCursor: !!atCursor })
export const browserPopIn = (window) => invoke('browser_pop_in', { window })
// Its x: its tabs close for good, then the window
export const browserOutClose = (window) => invoke('browser_out_close', { window })
export const browserOutFullscreen = (window, on) => invoke('browser_out_fullscreen', { window, on: !!on })
export const browserOutFocus = (window) => invoke('browser_out_focus', { window })
// The pages that came home from a window of their own: [id, ...]
export const onBrowserPoppedIn = (handler) => listen('browser-popped-in', (event) => handler(event.payload))
// A chip dragged: a glowing card follows the cursor; letting go decides -> 'out' | 'in' | 'stay'.
// `from` is the window the tabs live in: 'home' or 'browser-out-<n>'
export const browserDragStart = (ids, from) => invoke('browser_drag_start', { ids, from })
export const browserDragEnd = (from) => invoke('browser_drag_end', { from })
// The card's own: the page's little picture (a data URL, or null), where a drop would go, the picture ready
export const browserGhostThumb = () => invoke('browser_ghost_thumb')
export const onBrowserGhostState = (handler) => listen('browser-ghost-state', (event) => handler(event.payload))
export const onBrowserGhostThumb = (handler) => listen('browser-ghost-thumb', () => handler())
// The core made the drop itself (the release never reached the page): { from, decision }
export const onBrowserDragEnded = (handler) => listen('browser-drag-ended', (event) => handler(event.payload))
// Browser opens changed: every page closes (sign-ins kept) and opens in its new home next time
export const browserCloseAll = () => invoke('browser_close_all')
export const onBrowserShowRoom = (handler) => listen('browser-show-room', () => handler())
// The address bar's suggestions (browser_suggest.rs): -> [{ kind: 'search'|'page'|'bookmark', text, url, sub }]
export const browserSuggest = (input) => invoke('browser_suggest', { input })
export const browserForgetSearch = (term) => invoke('browser_forget_search', { term })
// Pages side by side (browser_tabs.rs): beside the page in front, out of the group, the widths, Phone view
export const browserBeside = (id) => invoke('browser_beside', { id })
export const browserUnpane = (id) => invoke('browser_unpane', { id })
export const browserWidths = (widths) => invoke('browser_widths', { widths })
export const browserPhoneView = (on) => invoke('browser_phone_view', { on })
// The translator (browser_translate.rs), through the member's own Claude Code
export const browserTranslate = (id, lang) => invoke('browser_translate', { id, lang })
export const browserTranslateOff = (id) => invoke('browser_translate_off', { id })
export const browserTranslatePictures = (id, lang) => invoke('browser_translate_pictures', { id, lang })
// -> { languages: [[code, name]], language, sites, canTranslate, canKeepSites, bubbleWay }
export const browserTranslateSettings = () => invoke('browser_translate_settings')
export const browserTranslateLanguage = (code) => invoke('browser_translate_language', { code })
export const browserTranslateSite = (id, on) => invoke('browser_translate_site', { id, on })
// The downloader (downloads.rs): the list, a pasted link, and each card's buttons
export const downloadsList = () => invoke('downloads_list')
export const onDownloadsState = (handler) => listen('downloads-state', (event) => handler(event.payload))
export const downloadAdd = (url) => invoke('download_add', { url })
export const downloadPause = (id) => invoke('download_pause', { id })
export const downloadResume = (id) => invoke('download_resume', { id })
export const downloadCancel = (id) => invoke('download_cancel', { id })
export const downloadRemove = (id) => invoke('download_remove', { id })
export const downloadOpen = (id) => invoke('download_open', { id })
export const downloadShow = (id) => invoke('download_show', { id })
// TORRENTS (torrents.rs): every torrent in quarantine until the Sentinel has looked
export const torrentAdd = (magnet, file) => invoke('torrent_add', { magnet: magnet ?? null, file: file ?? null })
export const torrentsList = () => invoke('torrents_list')
// a torrent's files: [{ index, path, size, wanted }], and the ones to download from now on (their indexes)
export const torrentFiles = (id) => invoke('torrent_files', { id })
export const torrentChoose = (id, files) => invoke('torrent_choose', { id, files })
// the torrents' limits: { downKb, upKb (0 is no limit), peers (0 is the engine's own), dht, choose (ask for the files first) }
export const torrentSettings = () => invoke('torrent_settings')
export const torrentSettingsSave = (settings) => invoke('torrent_settings_save', { settings })
// BROWSER's VPN (browser_vpn.rs): the member's own SoftEther server, only the browser uses it
export const browserVpnState = () => invoke('browser_vpn_state')
export const browserVpnServer = (host, port, hub, user, password) => invoke('browser_vpn_server', { host, port, hub, user, password })
export const browserVpnSetup = () => invoke('browser_vpn_setup')
export const browserVpnConnect = () => invoke('browser_vpn_connect')
export const browserVpnDisconnect = () => invoke('browser_vpn_disconnect')
export const torrentChooseFile = () => invoke('torrent_choose_file')
export const torrentPause = (id) => invoke('torrent_pause', { id })
export const torrentResume = (id) => invoke('torrent_resume', { id })
export const torrentRemove = (id, keepFiles) => invoke('torrent_remove', { id, keepFiles })
export const torrentOpenFolder = (id) => invoke('torrent_open_folder', { id })
export const onTorrentsState = (handler) => listen('torrents-state', (event) => handler(event.payload))
export const onTorrentsOffered = (handler) => listen('torrents-offered', (event) => handler(event.payload))
// Videos (downloads_video.rs): the tool -> { installed, ffmpeg }, a link's qualities -> { title, choices, pick }
export const videoToolState = () => invoke('video_tool_state')
export const videoToolGet = () => invoke('video_tool_get')
export const videoFormats = (url, tab) => invoke('video_formats', { url, tab })
export const videoAdd = (url, choice, title, tab) => invoke('video_add', { url, choice, title, tab })
export const videoFromPage = (id) => invoke('video_from_page', { id })
export const onBrowserState = (handler) => listen('browser-state', (event) => handler(event.payload))
export const onBrowserPutInChat = (handler) => listen('browser-put-in-chat', (event) => handler(event.payload))
// How much is new across the browser's tabs, read from each site's own title: -> { count, title, away }
export const onBrowserUnread = (handler) => listen('browser-unread', (event) => handler(event.payload))

// MUSIC STUDIO (music_studio.rs): its room and session, the page's state for the companion, the
// companion's actions in (`music-action`) and the page's answers out, the seeds and the album shelf.
export const musicPrepare = () => invoke('music_prepare')
export const musicClose = () => invoke('music_close')
export const musicStateWrite = (state) => invoke('music_state_write', { state })
export const onMusicAction = (handler) => listen('music-action', (event) => handler(event.payload))
export const musicActionDone = (result) => invoke('music_action_done', { result })
// a dropped seed copied into the room's seeds/ -> { kind, path }
export const musicSeedCopy = (path) => invoke('music_seed_copy', { path })
// -> [{ folder, title, cover, tracks: [{ number, slug, title, style, lyrics, negative, approved, takes: [{ take, path }] }] }]
export const musicAlbums = () => invoke('music_albums')
export const musicApprove = (album, slug, take) => invoke('music_approve', { album, slug, take })
export const onMusicOutput = (handler) => listen('music-output', (event) => handler(event.payload))
export const onMusicExit = (handler) => listen('music-exit', (event) => handler(event.payload))

// MAILBOX (cmd_inbox.rs): the member's own mailboxes, the companion's sorting, and their Clean and Undo.
// -> [{ id, name, address, host, colour }] (never a password)
export const inboxMailboxes = () => invoke('inbox_mailboxes')
// the sign-in is tried first; nothing is kept when it fails -> the new mailbox
export const inboxAdd = (name, address, password, host) => invoke('inbox_add', { name, address, password, host })
export const inboxRemove = (id) => invoke('inbox_remove', { id })
// -> { boxes: [{ mailbox, mails: [{ ...mail, verdict: { verdict, kind, reason } | null }], unread, error }],
//      cleaned: [{ mailbox, messageId, key, from, subject, at }] }
export const inboxList = () => invoke('inbox_list')
// the same listing, with every mail not judged yet sorted by the companion
export const inboxSort = () => invoke('inbox_sort')
// items [{ mailbox, uid, messageId, key, from, subject }] -> { count, errors }
export const inboxClean = (items) => invoke('inbox_clean', { items })
// keys of cleaned mail brought back from Trash -> { count, errors }
export const inboxRestore = (keys) => invoke('inbox_restore', { keys })
export const inboxKeep = (keys) => invoke('inbox_keep', { keys })
// -> unread mail across every mailbox
export const inboxUnread = () => invoke('inbox_unread')
// -> the Gmail web address of one mail, for openUrl
export const inboxGmailUrl = (mailbox, messageId) => invoke('inbox_gmail_url', { mailbox, messageId })

// COMMAND: the member's other computers that run a node (nodes.rs). A node's key is kept by Windows
// and never comes back to the page: a list entry only says whether one is kept.
// -> [{ id, name, url, hasKey }]
export const commandNodes = () => invoke('command_nodes')
export const commandNodeAdd = (name, url, key) => invoke('command_node_add', { name, url, key })
export const commandNodePair = (name, url, code) => invoke('command_node_pair', { name, url, code })
// This computer is a node: Castle runs a node here while it is open (this_node.rs)
export const commandThisNode = () => invoke('command_this_node')
export const commandThisNodeSet = (on) => invoke('command_this_node_set', { on })
export const commandThisNodeCode = () => invoke('command_this_node_code')
export const commandNodeRename = (id, name) => invoke('command_node_rename', { id, name })
export const commandNodeSetKey = (id, key) => invoke('command_node_set_key', { id, key })
export const commandNodeRemove = (id) => invoke('command_node_remove', { id })
// A project on a node: folder empty = the node makes one; cli empty = the node's default tool
export const commandNodeProjectAdd = (id, name, folder, cli) => invoke('command_node_project_add', { id, name, folder: folder || null, cli: cli || null })
// her memory on a node: bring home what she saved there, then send what wakes at home
export const commandNodeMemorySync = (id) => invoke('command_node_memory_sync', { id })
export const commandNodeMemoryStatus = (id) => invoke('command_node_memory_status', { id })
// the CLIs on a Linux node, updated over SSH the way each was installed: [{ tool, before, after, how }]
export const commandNodeUpdateTools = (request) => invoke('command_node_update_tools', { request })
export const onNodeUpdateStep = (handler) => listen('castle://node-update', (e) => handler(e.payload))
export const commandNodeProjectRemove = (id, name) => invoke('command_node_project_remove', { id, name })
// -> { status, sessions, projects, vitals, hardware } as the node said them (vitals and hardware null on an older node)
export const commandNodeStatus = (id) => invoke('command_node_status', { id })
// A conversation on a node: start one in a project, end it, and its Log (state, the screen so far,
// waking it again, typing, size). Leaving closes Castle's link; the conversation goes on there.
// mode: 'manual' | 'auto' | 'bypass' (how freely she may act there)
export const commandSessionStart = (node, project, mode) => invoke('command_session_start', { node, project, mode: mode || null })
export const commandSessionStop = (node, session) => invoke('command_session_stop', { node, session })
export const commandSessionState = (node, session) => invoke('command_session_state', { node, session })
export const commandSessionSnapshot = (node, session) => invoke('command_session_snapshot', { node, session })
export const commandSessionWake = (node, session, cols, rows) => invoke('command_session_wake', { node, session, cols, rows })
export const commandSessionWrite = (node, session, data) => invoke('command_session_write', { node, session, data })
export const commandSessionResize = (node, session, cols, rows) => invoke('command_session_resize', { node, session, cols, rows })
export const commandSessionLeave = (node, session) => invoke('command_session_leave', { node, session })
const commandEvent = (node, session) => `${node}-${session}`.replace(/[^0-9A-Za-z-]/g, '')
export const onCommandOutput = (node, session, handler) => listen(`command-output-${commandEvent(node, session)}`, (event) => handler(event.payload))
export const onCommandExit = (node, session, handler) => listen(`command-exit-${commandEvent(node, session)}`, (event) => handler(event.payload))
// Sets a node up on another computer over SSH. request: { name, address, user, port, sudoPassword, ownNetwork } -> the new node
export const commandNodeSetup = (request) => invoke('command_node_setup', { request })
// the computer's SSH key, shown to the member before Castle trusts it -> { known, keys: [{ kind, fingerprint }], lines }
export const commandNodeHostKey = (address, user, port) => invoke('command_node_host_key', { address, user, port })
// While a setup runs: handler({ step })
export const onNodeSetupStep = (handler) => listen('castle://node-setup', (event) => handler(event.payload))

// ---------- BRAIN: another mind answers in HOME while the main companion rests (cmd_brain.rs) ----------
// -> { choice, main, mainLabel, notReady: { need, message } | null, cards: [{ kind, label, model, problem, leaves }], hasProviderKey, canSpeak, canDraw }
export const brainState = () => invoke('brain_state')
export const brainBusy = () => invoke('brain_busy')
export const brainMakeHouses = (adminUser = null, adminPassword = null) => invoke('brain_make_houses', { adminUser, adminPassword })
export const brainSet = (choice) => invoke('brain_set', { choice })
export const brainProviderKey = (base, key) => invoke('brain_provider_key', { base, key })
export const brainModels = (kind) => invoke('brain_models', { kind })
// who answers from now on; '' is the main companion
export const brainUse = (kind) => invoke('brain_use', { kind })
// recent: [{ member, text }] of HOME's chat, used only when the member ticked it -> [their line, the reply]
export const brainSay = (text, recent, localTime, atMs) => invoke('brain_say', { text, recent, localTime, atMs })
export const brainTalk = () => invoke('brain_talk')
export const brainClear = () => invoke('brain_clear')
export const brainCompact = () => invoke('brain_compact')
export const brainDiaryWrite = (id, day) => invoke('brain_diary_write', { id, day })
export const brainHouses = () => invoke('brain_houses')
export const brainHouseDay = (id, day) => invoke('brain_house_day', { id, day })
// the dream diaries of one day -> [{ label, entry: { day, writtenAt, entry, words } }]
export const brainDreams = (day) => invoke('brain_dreams', { day })
// 'voice' | 'picture' made for one reply -> its file's path
export const brainMedia = (kind, atMs) => invoke('brain_media', { kind, atMs })
// { trained, reachable, perToken, window, half, stops }: what this computer holds for the engine's model
export const brainEngineInfo = () => invoke('brain_engine_info')
export const brainEngineInstall = (build) => invoke('brain_engine_install', { build })
export const onEngineInstall = (handler) => listen('engine-install', (e) => handler(e.payload))
export const onBrainStream = (handler) => listen('brain-stream', (e) => handler(e.payload))
export const onBrainChanged = (handler) => listen('brain-changed', () => handler())
export const mediaLink = (path) => convertFileSrc(path)
// Reality (cmd_reality.rs): a brain at work in a copy of a DEV project. -> [{ project, branch, brain, task, steps, state, account, unsaved, base, into }]; state 'unsaved' is finished work that is not in the project yet
export const realitySet = (kind, on) => invoke('reality_set', { kind, on })
export const realityList = (folder) => invoke('reality_list', { folder })
export const realityStart = (folder, task) => invoke('reality_start', { folder, task })
export const realityStop = () => invoke('reality_stop')
export const realitySaveAgain = (folder, branch) => invoke('reality_save_again', { folder, branch })
// { files: [{ path, added, removed }], diff }
export const realityChanges = (folder, branch) => invoke('reality_changes', { folder, branch })
// the member's own Merge (true) or Drop (false); neither pushes
export const realityDecide = (folder, branch, merge, into) => invoke('reality_decide', { folder, branch, merge, into })
// STORY with a brain (dream_room.rs): its own runs of one world -> [{ visit, beats, atMs }]; a run's newest beat card;
// the next beat from the member's choice or words (no visit: a new run) -> { visit, card }
export const realityStoryRuns = (world) => invoke('reality_story_runs', { world })
export const realityStoryBeat = (visit) => invoke('reality_story_beat', { visit })
export const realityStoryPlay = (world, visit, words) => invoke('reality_story_play', { world, visit, words })
export const onRealityWork = (handler) => listen('reality-work', () => handler())
