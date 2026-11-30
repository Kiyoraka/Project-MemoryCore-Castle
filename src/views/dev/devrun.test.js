import { describe, expect, it } from 'vitest'
import { browserLink, canRun, endedLine, phoneLine, sourceLine } from './devrun.js'

const found = { command: 'npm run dev', source: 'package.json', phone: '' }

describe('DEV > Run', () => {
  it('says where the command in the box came from', () => {
    expect(sourceLine({ found, saved: '', command: 'npm run dev' }, 'npm run dev')).toBe('Found in package.json.')
    expect(sourceLine({ found, saved: 'npm run dev -- --open', command: 'npm run dev -- --open' }, 'npm run dev -- --open')).toBe('Your command for this project.')
    expect(sourceLine({ found, saved: '' }, 'npm run dev -- --host')).toBe('Your command - Run saves it for this project.')
    expect(sourceLine({ found: { command: '', source: '', phone: '' }, saved: '' }, '')).toBe('Type the command that starts this project, then Run.')
    expect(sourceLine(null, 'x')).toBe('')
  })

  it('points a phone project to the Phone button', () => {
    expect(phoneLine({ phone: 'flutter' })).toMatch(/Flutter app: run it from the Phone button/)
    expect(phoneLine({ phone: 'android' })).toMatch(/Android app: run it from the Phone button/)
    expect(phoneLine(found)).toBe('')
    expect(phoneLine(null)).toBe('')
    expect(sourceLine({ found: { command: '', source: '', phone: 'flutter' }, saved: '' }, '')).toBe('')
  })

  it("opens the tab's lowest port, and nothing without one", () => {
    expect(browserLink([{ port: 5174 }, { port: 5173 }])).toBe('http://localhost:5173')
    expect(browserLink([])).toBe('')
    expect(browserLink(null)).toBe('')
  })

  it('runs only a command, and only once', () => {
    expect(canRun('npm run dev', false)).toBe(true)
    expect(canRun('npm run dev', true)).toBe(false)
    expect(canRun('   ', false)).toBe(false)
    expect(canRun(undefined, false)).toBe(false)
  })

  it('names how a run ended', () => {
    expect(endedLine(0)).toBe('[the server stopped]')
    expect(endedLine(1)).toBe('[the server ended with code 1]')
    expect(endedLine(null)).toBe('[stopped]')
  })
})
