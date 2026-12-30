// What the Database panel and the HOME card say, worked out from the two things Castle's core
// reports: the engine ({ state, port, external, answering }) and this memory's own database
// ({ name, reachable, movedIn, canRestore }). Pure, so it is tested without a window.
import { isMac } from '../platform.js'

// How the words name this computer: 'this Mac' on a Mac, 'this PC' elsewhere.
export function thisComputer(mac = isMac) {
  return mac ? 'this Mac' : 'this PC'
}

// A memory that is not in the engine Castle starts here (a container, another computer, a cloud): place is db_place's answer.
// One on this computer that Castle did not move there and nothing answers for is the memory of an engine that is gone
// (a folder brought to a new computer): the engine is offered again.
export function elsewhere(place, engine = null, memory = null) {
  const engineGone = place?.onThisComputer && !place.previous && engine?.state === 'notInstalled' && !memory?.reachable
  return !!place?.place && !place.knownServer && !engineGone
}

// The four steps, in order, each done or not. A memory elsewhere has two: it answers, it is moved in.
export function steps(engine, memory, mac = isMac, place = null) {
  if (elsewhere(place, engine, memory)) {
    const reached = !!memory?.reachable
    return [
      { id: 'reach', label: `Lives at ${place.place}${place.encrypted ? ', encrypted' : ''}`, ok: reached },
      { id: 'move', label: 'Memory moved in', ok: reached && !!memory?.movedIn },
    ]
  }
  const state = engine?.state
  const installed = state === 'stopped' || state === 'running' || state === 'external'
  const running = state === 'running' || (state === 'external' && engine.answering)
  return [
    { id: 'install', label: state === 'external' ? `Using the database already on ${thisComputer(mac)}` : 'Database installed', ok: installed },
    { id: 'start', label: 'Database running', ok: running },
    { id: 'create', label: memory?.name ? `${memory.name} created` : 'Your memory database created', ok: running && !!memory?.name && !!memory?.reachable },
    { id: 'move', label: 'Memory moved in', ok: running && !!memory?.movedIn },
  ]
}

// The first step still open, or null when everything is done.
export function nextStep(engine, memory, place = null) {
  return steps(engine, memory, isMac, place).find((step) => !step.ok)?.id ?? null
}

const holdsMemory = (c) => !!c && c.diary + c.files + c.reminders + c.projects + (c.other ?? 0) > 0

// What a check of a place found, in one line.
export function checkedLine(checked) {
  if (!checked) return ''
  const how = checked.encrypted ? `encrypted (${checked.cipher})` : 'on this computer, not encrypted'
  const there = checked.there
  const holds = checked.unfinished ? 'a copy that was cut off, to be made again' : holdsMemory(there) ? `already holds a memory: ${there.diary} diary entries, ${there.files} files` : 'empty'
  return `${checked.place} answered · ${checked.server} · ${how} · ${holds}`
}

// What pressing the switch will do, so the button can say it before anything moves.
export function switchPlan(checked, companion = 'your companion') {
  if (!checked) return { action: null, line: '' }
  if (checked.changed) return { action: 'save', line: `${companion}'s memory already lives there; only the login or the certificate is new.` }
  if (checked.same) return { action: null, line: `This is where ${companion}'s memory lives now.` }
  const full = holdsMemory
  if (full(checked.there) && full(checked.here)) {
    return { action: 'use-there', line: `Both places hold a memory. Castle never copies over one: "Use what is there" switches to it as it is, and the memory here stays untouched.` }
  }
  // the database before may be the one that is down: nothing is copied, so it is not needed
  if (full(checked.there)) return { action: checked.here ? 'switch' : 'use-there', line: `${companion}'s memory there is used as it is.` }
  if (full(checked.here)) return { action: 'switch', line: `Castle copies ${companion}'s memory there, checks every table, then switches. The database here stays untouched.` }
  return { action: 'switch', line: `Castle switches to it; ${companion}'s memory starts there.` }
}

// "95 MB" from a byte count.
export function megabytes(bytes) {
  return `${Math.round((bytes ?? 0) / (1024 * 1024))} MB`
}

// How Install gets the engine, in words: the download's size, or Homebrew on a Mac. An
// interrupted download is said so, with how much of it is already here.
export function installLine(view) {
  if (view?.source === 'homebrew') return 'Installed with Homebrew'
  if (view?.partialBytes > 0) return `${megabytes(view.partialBytes)} of ${megabytes(view.downloadBytes)} already downloaded`
  return `About ${megabytes(view?.downloadBytes)}`
}

// The Install button's words: it carries on when an interrupted download is waiting.
export function installButton(view) {
  return view?.source !== 'homebrew' && view?.partialBytes > 0 ? 'Continue the download' : 'Install the database'
}

// "Downloading… 43%" while the engine downloads.
export function progressLine(done, total) {
  if (!total) return 'Downloading…'
  return `Downloading… ${Math.min(100, Math.floor((done / total) * 100))}%`
}

// What moving in will take, in one sentence.
export function moveLine(counts) {
  if (!counts) return ''
  const parts = [
    [counts.diary, 'diary page'],
    [counts.memory, 'memory file'],
    [counts.reminders, 'reminder'],
    [counts.projects, 'project'],
  ]
    .filter(([n]) => n > 0)
    .map(([n, word]) => `${n} ${word}${n === 1 ? '' : 's'}`)
  if (!parts.length) return 'There is nothing to move: this memory has no diary, memory files, reminders or projects in files.'
  return `${counts.files} ${counts.files === 1 ? 'file' : 'files'} will move: ${parts.join(', ')}.`
}

// What Castle says after the memory went back to files. The core's line ends with the whole copy's place.
export function movedOutLine(line) {
  const kept = String(line ?? '').split('; whole copy: ')[1]
  return `Your memory is in files again. The database is empty and can be used again any time.${kept ? ` A whole copy of it is in ${kept}, in your memory folder. It stays on this computer: the GitHub backup does not carry it.` : ''}`
}

// The HOME card: one line and at most one button.
export function card(engine, memory, mac = isMac, place = null) {
  const next = nextStep(engine, memory, place)
  if (!engine) return { line: 'Checking…', button: null }
  if (elsewhere(place, engine, memory)) {
    if (next === 'reach') return { line: `${place.place} is not answering.`, button: { label: 'Open', action: 'open' } }
    if (next === 'move') return { line: `${place.place} · your memory is still in files.`, button: { label: 'Open', action: 'open' } }
    return { line: `${memory.name} · ${place.place}${place.encrypted ? ' · encrypted' : ''}`, button: null }
  }
  if (next === 'install') return { line: 'Not set up yet.', button: { label: 'Set up', action: 'open' } }
  if (next === 'start') {
    return engine.state === 'external'
      ? { line: `The database on ${thisComputer(mac)} is stopped.`, button: { label: 'Open', action: 'open' } }
      : { line: 'Stopped.', button: { label: 'Start', action: 'start' } }
  }
  if (next === 'create') return { line: 'Running · no memory database yet.', button: { label: 'Open', action: 'open' } }
  if (next === 'move') return { line: 'Running · your memory is still in files.', button: { label: 'Open', action: 'open' } }
  return { line: `${memory.name} · running`, button: null }
}

// The words beside each step while "Set it up for me" runs.
export function setupStepLabel(step) {
  return (
    {
      install: 'Downloading and installing the database',
      start: 'Starting it',
      create: 'Creating your memory database',
      check: 'Checking what would move',
    }[step] ?? step
  )
}

// Whether to show the one-time offer: only to someone who had Castle before this version
// (an update, not a first run), whose memory folder is chosen, who has not answered yet, and
// who has no database of any kind - not installed, not an existing one chosen, none created.
export function shouldOffer({ offerSeen, hadCastleBefore, hasFolder, setupOpen }, engine, memory) {
  if (offerSeen || !hadCastleBefore || !hasFolder || setupOpen) return false
  if (!engine || engine.state !== 'notInstalled') return false
  return !memory?.name && !memory?.movedIn
}

// What a skill costs a session to read, beside its switch: the stub's size against the whole
// file, and its flows when it has any ("1.2 KB of 9.8 KB · flows: write, read").
export function skillSize(skill) {
  const kb = (bytes) => `${((bytes ?? 0) / 1024).toFixed(1)} KB`
  const size = skill?.stubbed ? `${kb(skill.stubBytes)} of ${kb(skill.fullBytes)}` : kb(skill?.fullBytes)
  const flows = skill?.flows?.length ? ` · flows: ${skill.flows.join(', ')}` : ''
  return `${size}${flows}`
}

// The line after "All from the database" / "All as full files".
export function allSkillsLine(on, companion) {
  return on
    ? `Every skill is served from the database now. Start a new session with ${companion} to pick them up.`
    : 'Every skill is a whole file again.'
}

// What a proposed skill is, beside its name: a new skill, a new version of one already
// installed, or what the member answered (approved, declined).
export function proposalKind(p) {
  if (p?.state === 'proposed') return p.replaces ? 'a new version of an installed skill' : 'a new skill'
  return p?.state ?? ''
}

// The line under a proposed skill's name: "kiyo · a new skill · 2026-12-01 10:00".
export function proposalLine(p) {
  return `${p?.plugin ?? ''} · ${proposalKind(p)} · ${p?.proposedAt ?? ''}`
}

// Approve and Decline show only while the proposal still waits for an answer.
export function canAnswer(p) {
  return p?.state === 'proposed'
}
