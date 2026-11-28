import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { GROUP_PAGES, PANE_PAGES, buildIndex, searchSettings, tagsOf } from './settingsearch.js'

const PANE = `<template>
  <SettingGroup id="clock" title="Clock">
    <SettingRow
      id="clock-format"
      label="Clock format"
      description="How times are written."
    >
      <SettingChoice :model-value="x" @update:model-value="(f) => saveRow('clock-format', f)" />
    </SettingRow>
    <SettingRow id="dyn" :label="\`Only \${name}\`"><SettingSwitch /></SettingRow>
  </SettingGroup>
</template>`

describe('search settings', () => {
  it('reads groups and static rows from a pane, skipping words made at run time', () => {
    const tags = tagsOf(PANE)
    expect(tags.map((t) => [t.kind, t.id, t.text])).toEqual([
      ['group', 'clock', 'Clock'],
      ['row', 'clock-format', 'Clock format'],
      ['row', 'dyn', ''],
    ])
    expect(tags[1].more).toBe('How times are written.')
  })

  it('puts each setting on its page, a group of a shared file by its id', () => {
    const index = buildIndex({ '/src/views/SettingsView.vue': PANE })
    expect(index).toEqual([
      { page: 'startup', anchor: 'clock', label: 'Clock', group: '', more: '' },
      { page: 'startup', anchor: 'clock-format', label: 'Clock format', group: 'Clock', more: 'How times are written.' },
    ])
    expect(searchSettings(index, 'clock FORMAT')[0]).toMatchObject({ page: 'startup', anchor: 'clock-format', pageLabel: 'Start-up' })
    expect(searchSettings(index, 'written')).toHaveLength(1) // the line under a row is searched too
    expect(searchSettings(index, 'nothing like this')).toEqual([])
    expect(searchSettings(index, '  ')).toEqual([])
  })

  it('finds real settings in the real panes', () => {
    const files = Object.fromEntries(
      ['views/SettingsView.vue', 'views/settings/RoomsPane.vue', 'views/settings/ChatPane.vue', 'views/settings/CompanionPane.vue', 'views/ComfySettings.vue', 'views/SentinelSettings.vue', 'views/AlertsPane.vue']
        .map((f) => [f, readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8')]),
    )
    const index = buildIndex(files)
    expect(index.length).toBeGreaterThan(40)
    expect(searchSettings(index, 'neural link')[0].page).toBe('link')
    expect(searchSettings(index, 'top bar')[0].page).toBe('look')
    expect(searchSettings(index, 'groups')[0].page).toBe('groups')
    // a row inside a group made at run time (each alert) opens its page at the top
    expect(searchSettings(index, 'desktop notification')[0]).toMatchObject({ page: 'alerts' })
  })

  it('names a page for every pane and shared group', () => {
    for (const page of [...Object.values(PANE_PAGES), ...Object.values(GROUP_PAGES)]) expect(typeof page).toBe('string')
  })
})
