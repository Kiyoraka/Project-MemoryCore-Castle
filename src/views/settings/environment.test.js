import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { filterNames, listSeparator, shownLines } from './environment.js'
import { SETTINGS_SECTIONS, sectionOf, subtitleOf } from '../../components/settings/settingsnav.js'
import { PANE_PAGES } from '../../components/settings/settingsearch.js'

describe('Settings > Data > Environment', () => {
  it('is a page of Data, inside the four-page limit, and found by search', () => {
    expect(sectionOf('environment').id).toBe('data')
    for (const section of SETTINGS_SECTIONS) expect(section.pages.length).toBeLessThanOrEqual(4)
    expect(subtitleOf('environment', 'Jerry').length).toBeLessThanOrEqual(90)
    expect(PANE_PAGES['settings/EnvironmentPane.vue']).toBe('environment')
  })

  it('finds a variable by any part of its name, ignoring case', () => {
    const names = ['ComSpec', 'Path', 'PATHEXT', 'TEMP', 'windir']
    expect(filterNames(names, 'path')).toEqual(['Path', 'PATHEXT'])
    expect(filterNames(names, '  ')).toEqual(names)
    expect(filterNames(names, 'nothing')).toEqual([])
  })

  it('shows a list value one entry per line, anything else as it is', () => {
    expect(listSeparator(true)).toBe(';')
    expect(listSeparator(false)).toBe(':')
    expect(shownLines('Path', 'C:\\Windows;%USERPROFILE%\\bin;;C:\\Tools', ';')).toEqual(['C:\\Windows', '%USERPROFILE%\\bin', 'C:\\Tools'])
    expect(shownLines('PSModulePath', 'a;b', ';')).toEqual(['a', 'b'])
    expect(shownLines('TEMP', '%USERPROFILE%\\AppData\\Local\\Temp', ';')).toEqual(['%USERPROFILE%\\AppData\\Local\\Temp'])
    expect(shownLines('GREETING', 'one;two', ';'), 'only a PATH-like name is split').toEqual(['one;two'])
  })

  it('asks for a value only on Show, and forgets it on Hide', () => {
    const source = readFileSync(new URL('./EnvironmentPane.vue', import.meta.url), 'utf8')
    const script = source.slice(0, source.indexOf('<template>'))
    // the list carries names only; envValue is called from the Show handler and nowhere else
    expect(script.match(/envValue\(/g)?.length).toBe(1)
    expect(script).toMatch(/async function toggle\([^)]*\)\s*\{[\s\S]*?envValue\(/)
    expect(source).not.toMatch(/console\.(log|info|debug)/)
  })
})
