import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterAll, describe, expect, it } from 'vitest'
import { errorIn, good, sourceOf } from './pack-try.mjs'

describe('what a pack page said', () => {
  it('is an error in one line, with its file, when its script broke', () => {
    const params = { exceptionDetails: { text: 'Uncaught', url: 'http://castlepack.localhost/garden/app.js', lineNumber: 4, exception: { description: 'TypeError: x is not a function\n    at app.js:5:1' } } }
    expect(errorIn({ method: 'Runtime.exceptionThrown', params })).toBe('TypeError: x is not a function (app.js:5)')
  })
  it('is an error when it wrote one, or when Castle refused it something', () => {
    expect(errorIn({ method: 'Runtime.consoleAPICalled', params: { type: 'error', args: [{ value: 'No month' }, { description: 'Error: gone\n at x' }] } })).toBe('No month Error: gone')
    expect(errorIn({ method: 'Log.entryAdded', params: { entry: { level: 'error', text: 'Refused to connect' } } })).toBe('Refused to connect')
  })
  it('is none for its other words', () => {
    expect(errorIn({ method: 'Runtime.consoleAPICalled', params: { type: 'warning', args: [{ value: 'slow' }] } })).toBe('')
    expect(errorIn({ method: 'Log.entryAdded', params: { entry: { level: 'info', text: 'hello' } } })).toBe('')
    expect(errorIn({ method: 'Runtime.executionContextCreated', params: {} })).toBe('')
  })
})

describe('the answer', () => {
  it('is good only when all three happened and nothing went wrong', () => {
    const all = { installed: true, opened: true, removed: true, errors: [] }
    expect(good(all)).toBe(true)
    for (const name of ['installed', 'opened', 'removed']) expect(good({ ...all, [name]: false })).toBe(false)
    expect(good({ ...all, errors: ['TypeError'] })).toBe(false)
  })
})

describe('the pack that is meant', () => {
  const at = mkdtempSync(join(tmpdir(), 'pack-try-'))
  afterAll(() => rmSync(at, { recursive: true, force: true }))
  it('is a folder with its pack.json, a project with its dist, or a .castlepack', () => {
    mkdirSync(join(at, 'garden', 'dist'), { recursive: true })
    writeFileSync(join(at, 'garden', 'dist', 'pack.json'), '{}')
    writeFileSync(join(at, 'garden.castlepack'), '')
    expect(sourceOf(join(at, 'garden'))).toBe(join(at, 'garden', 'dist'))
    expect(sourceOf(join(at, 'garden', 'dist'))).toBe(join(at, 'garden', 'dist'))
    expect(sourceOf(join(at, 'garden.castlepack'))).toBe(join(at, 'garden.castlepack'))
    expect(() => sourceOf(at)).toThrow('No pack is at')
  })
})
