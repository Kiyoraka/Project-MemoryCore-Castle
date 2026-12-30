import { describe, expect, it } from 'vitest'
import { allSkillsLine, canAnswer, card, checkedLine, elsewhere, switchPlan, thisComputer, installButton, installLine, megabytes, movedOutLine, moveLine, nextStep, progressLine, proposalKind, proposalLine, setupStepLabel, shouldOffer, skillSize, steps } from './database.js'

const none = { state: 'notInstalled', external: null }
const stopped = { state: 'stopped', port: 3307 }
const running = { state: 'running', port: 3307 }
const xampp = (answering) => ({ state: 'external', port: 3306, answering })
const empty = { name: null, reachable: false, movedIn: false, canRestore: false }
const made = { name: 'lyra_memorycoredb', reachable: true, movedIn: false, canRestore: false }
const home = { ...made, movedIn: true }

describe('the memory back in files', () => {
  it('names the whole copy, and says nothing of one it does not know', () => {
    expect(movedOutLine('MOVED OUT 3 diary page(s) -> D:\\Mem; whole copy: backup/before-move-out-20261230-120000.sql')).toContain('A whole copy of it is in backup/before-move-out-20261230-120000.sql, in your memory folder.')
    expect(movedOutLine('MOVED OUT 3 diary page(s)')).toBe('Your memory is in files again. The database is empty and can be used again any time.')
  })
})

describe('the database steps', () => {
  it('walks install, start, create, move in order', () => {
    expect(nextStep(none, empty)).toBe('install')
    expect(nextStep(stopped, empty)).toBe('start')
    expect(nextStep(running, empty)).toBe('create')
    expect(nextStep(running, made)).toBe('move')
    expect(nextStep(running, home)).toBe(null)
  })

  it('never counts a database as created or moved in while the engine is stopped', () => {
    // the .env still names it, but nothing answers
    expect(nextStep(stopped, { ...home, reachable: false })).toBe('start')
    expect(steps(stopped, home).map((s) => s.ok)).toEqual([true, false, false, false])
  })

  it('treats an existing server as installed, and running only while it answers', () => {
    expect(steps(xampp(true), made)[0].label).toBe('Using the database already on this PC')
    expect(steps(xampp(true), made, false)[0].label).toBe('Using the database already on this PC')
    expect(steps(xampp(true), made, true)[0].label).toBe('Using the database already on this Mac')
    expect(card(xampp(false), made, true).line).toBe('The database on this Mac is stopped.')
    expect(card(xampp(false), made, false).line).toBe('The database on this PC is stopped.')
    expect(thisComputer(true)).toBe('this Mac')
    expect(thisComputer(false)).toBe('this PC')
    expect(nextStep(xampp(false), made)).toBe('start')
    expect(nextStep(xampp(true), made)).toBe('move')
  })

  it('names the database once it exists', () => {
    expect(steps(running, made)[2].label).toBe('lyra_memorycoredb created')
    expect(steps(running, empty)[2].label).toBe('Your memory database created')
  })

  it('still answers before the core has', () => {
    expect(nextStep(null, null)).toBe('install')
  })
})

describe('the words', () => {
  it('rounds the download size and the progress', () => {
    expect(megabytes(95024126)).toBe('91 MB')
    expect(installLine({ source: 'download', downloadBytes: 95024126 })).toBe('About 91 MB')
    expect(installLine({ source: 'homebrew', downloadBytes: 95024126 })).toBe('Installed with Homebrew')
    expect(installLine({ source: 'download', downloadBytes: 95024126, partialBytes: 26214400 })).toBe('25 MB of 91 MB already downloaded')
    expect(installLine({ source: 'download', downloadBytes: 95024126, partialBytes: 0 })).toBe('About 91 MB')
    expect(installButton({ source: 'download', downloadBytes: 95024126, partialBytes: 26214400 })).toBe('Continue the download')
    expect(installButton({ source: 'download', downloadBytes: 95024126, partialBytes: 0 })).toBe('Install the database')
    expect(installButton({ source: 'homebrew', partialBytes: 5 })).toBe('Install the database')
    expect(installButton(null)).toBe('Install the database')
    expect(progressLine(0, 0)).toBe('Downloading…')
    expect(progressLine(41, 95)).toBe('Downloading… 43%')
    expect(progressLine(200, 95)).toBe('Downloading… 100%')
  })

  it('says what will move, in plain counts', () => {
    expect(moveLine({ files: 14, diary: 6, memory: 4, reminders: 3, projects: 3 })).toBe('14 files will move: 6 diary pages, 4 memory files, 3 reminders, 3 projects.')
    expect(moveLine({ files: 1, diary: 1, memory: 0, reminders: 0, projects: 0 })).toBe('1 file will move: 1 diary page.')
    expect(moveLine({ files: 0, diary: 0, memory: 0, reminders: 0, projects: 0 })).toMatch(/nothing to move/)
    expect(moveLine(null)).toBe('')
  })
})

describe('the HOME card', () => {
  it('offers the one thing to do next', () => {
    expect(card(null, null)).toEqual({ line: 'Checking…', button: null })
    expect(card(none, empty).button).toEqual({ label: 'Set up', action: 'open' })
    expect(card(stopped, made)).toEqual({ line: 'Stopped.', button: { label: 'Start', action: 'start' } })
    expect(card(running, made).line).toBe('Running · your memory is still in files.')
    expect(card(running, home)).toEqual({ line: 'lyra_memorycoredb · running', button: null })
  })

  it('never offers to start a server Castle does not own', () => {
    expect(card(xampp(false), made).button.action).toBe('open')
  })
})

describe('the one-time offer after an update', () => {
  const member = { offerSeen: false, hadCastleBefore: true, hasFolder: true, setupOpen: false }

  it('is shown to a member who updated and whose memory is still in files', () => {
    expect(shouldOffer(member, none, empty)).toBe(true)
  })

  it('is asked once: either button marks it seen', () => {
    expect(shouldOffer({ ...member, offerSeen: true }, none, empty)).toBe(false)
  })

  it('never shows on a first run, during setup, or before a memory folder is chosen', () => {
    expect(shouldOffer({ ...member, hadCastleBefore: false }, none, empty)).toBe(false)
    expect(shouldOffer({ ...member, setupOpen: true }, none, empty)).toBe(false)
    expect(shouldOffer({ ...member, hasFolder: false }, none, empty)).toBe(false)
  })

  it('never shows once any database is there, or before the core has answered', () => {
    expect(shouldOffer(member, stopped, empty)).toBe(false)
    expect(shouldOffer(member, running, made)).toBe(false)
    expect(shouldOffer(member, xampp(true), empty)).toBe(false)
    expect(shouldOffer(member, none, home)).toBe(false)
    expect(shouldOffer(member, null, null)).toBe(false)
  })

  it('names each step as it runs', () => {
    expect(setupStepLabel('install')).toBe('Downloading and installing the database')
    expect(setupStepLabel('check')).toBe('Checking what would move')
    expect(setupStepLabel('other')).toBe('other')
  })
})

describe('a skill beside its switch', () => {
  it('shows what a session reads, and the flows when there are any', () => {
    expect(skillSize({ stubbed: true, stubBytes: 1229, fullBytes: 10035, flows: ['write', 'read'] })).toBe('1.2 KB of 9.8 KB · flows: write, read')
    expect(skillSize({ stubbed: false, stubBytes: 1229, fullBytes: 10035, flows: [] })).toBe('9.8 KB')
    expect(skillSize({})).toBe('0.0 KB')
  })

  it('says what switching every skill did', () => {
    expect(allSkillsLine(true, 'Lyra')).toContain('new session with Lyra')
    expect(allSkillsLine(false, 'Lyra')).toBe('Every skill is a whole file again.')
  })
})

describe('a proposed skill', () => {
  const at = '2026-12-01 10:00'
  it('names a new skill', () => {
    const p = { plugin: 'kiyo', state: 'proposed', replaces: null, proposedAt: at }
    expect(proposalKind(p)).toBe('a new skill')
    expect(proposalLine(p)).toBe('kiyo · a new skill · 2026-12-01 10:00')
  })

  it('names a new version of an installed skill', () => {
    const p = { plugin: 'kiyo', state: 'proposed', replaces: 'observe', proposedAt: at }
    expect(proposalKind(p)).toBe('a new version of an installed skill')
    expect(proposalLine(p)).toBe('kiyo · a new version of an installed skill · 2026-12-01 10:00')
  })

  it('says what was answered once approved or declined', () => {
    expect(proposalLine({ plugin: 'kiyo', state: 'approved', replaces: 'observe', proposedAt: at })).toBe('kiyo · approved · 2026-12-01 10:00')
    expect(proposalLine({ plugin: 'kiyo', state: 'declined', replaces: null, proposedAt: at })).toBe('kiyo · declined · 2026-12-01 10:00')
  })

  it('leaves a missing field blank, as the template did', () => {
    expect(proposalLine({ state: 'declined' })).toBe(' · declined · ')
  })

  it('may be answered only while it is still proposed', () => {
    expect(canAnswer({ state: 'proposed' })).toBe(true)
    expect(canAnswer({ state: 'approved' })).toBe(false)
    expect(canAnswer({ state: 'declined' })).toBe(false)
    expect(canAnswer(null)).toBe(false)
  })
})

describe('a memory database elsewhere', () => {
  const far = { place: '100.64.0.7:3306', onThisComputer: false, encrypted: true }
  const none = { diary: 0, files: 0, reminders: 0, projects: 0 }
  const some = { diary: 12, files: 3, reminders: 0, projects: 1 }

  it('has two steps, and never asks to install or start an engine here', () => {
    expect(elsewhere(far)).toBe(true)
    expect(elsewhere({ place: 'this computer, port 3306', onThisComputer: true, knownServer: true })).toBe(false)
    expect(elsewhere({ place: 'this computer, port 3310', onThisComputer: true, knownServer: false }), 'a container').toBe(true)
    expect(elsewhere(null)).toBe(false)
    const gone = { place: 'this computer, port 3306', onThisComputer: true, knownServer: false, previous: null }
    expect(nextStep({ state: 'notInstalled' }, empty, gone), 'the engine is gone: Install is offered again').toBe('install')
    expect(nextStep({ state: 'notInstalled' }, empty, { ...gone, previous: 'this computer, port 3307' }), 'a container that is stopped').toBe('reach')
    const engine = { state: 'missing' }
    expect(steps(engine, { name: 'n', reachable: false }, false, far).map((s) => s.id)).toEqual(['reach', 'move'])
    expect(steps(engine, { name: 'n', reachable: false }, false, far)[0].label).toBe('Lives at 100.64.0.7:3306, encrypted')
    expect(nextStep(engine, { name: 'n', reachable: false }, far)).toBe('reach')
    expect(nextStep(engine, { name: 'n', reachable: true, movedIn: false }, far)).toBe('move')
    expect(nextStep(engine, { name: 'n', reachable: true, movedIn: true }, far)).toBe(null)
    // here, as it always was
    expect(nextStep(engine, null, null)).toBe('install')
    // the HOME card never asks to set up or start an engine for a memory elsewhere
    expect(card(engine, { name: 'n', reachable: true, movedIn: true }, false, far)).toEqual({ line: 'n · 100.64.0.7:3306 · encrypted', button: null })
    expect(card(engine, { name: 'n', reachable: false }, false, far).line).toBe('100.64.0.7:3306 is not answering.')
  })

  it('says what a check found', () => {
    expect(checkedLine({ place: 'db.example.com:3306', server: '11.4.4-MariaDB', encrypted: true, cipher: 'TLS_AES_256_GCM_SHA384', there: none })).toBe(
      'db.example.com:3306 answered · 11.4.4-MariaDB · encrypted (TLS_AES_256_GCM_SHA384) · empty',
    )
    expect(checkedLine({ place: 'this computer, port 3310', server: '11.4', encrypted: false, there: some })).toContain('not encrypted · already holds a memory: 12 diary entries, 3 files')
  })

  it('never copies over a memory: the button says what it will do first', () => {
    expect(switchPlan({ same: true }, 'Lyra').action).toBe(null)
    expect(switchPlan({ same: true, changed: true }, 'Lyra').action, 'a new password for the same place').toBe('save')
    expect(switchPlan({ there: none, here: some }, 'Lyra')).toEqual({ action: 'switch', line: expect.stringContaining('copies Lyra') })
    expect(switchPlan({ there: some, here: some }, 'Lyra').action).toBe('use-there')
    expect(switchPlan({ there: some, here: null }, 'Lyra')).toEqual({ action: 'use-there', line: expect.stringContaining('used as it is') })
    expect(switchPlan({ there: { ...none, other: 3 }, here: some }, 'Lyra').action, 'a memory with no diary yet').toBe('use-there')
    expect(checkedLine({ place: 'p', server: 's', there: none, unfinished: true })).toContain('cut off')
    expect(switchPlan({ there: none, here: none }, 'Lyra').line).toContain('starts there')
  })
})
