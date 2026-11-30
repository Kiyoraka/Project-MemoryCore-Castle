import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

// The popup before a room comes off: it shows every group the words carry, never acts on its own,
// and leaves everything as it was on Cancel, Esc or a click outside.
describe('RoomRemoveModal', () => {
  const source = readFileSync(new URL('./RoomRemoveModal.vue', import.meta.url), 'utf8')
  const library = readFileSync(new URL('../views/settings/RoomsLibrary.vue', import.meta.url), 'utf8')

  it('shows the three groups, what stays and the counted button', () => {
    for (const part of ['words.goesTitle', 'words.goes', 'Keeps working, with less', 'words.uses', 'Downloads deleted', 'words.downloads', 'words.stays', 'words.button']) {
      expect(source).toContain(part)
    }
  })

  it('acts only on the button; Cancel, Esc and a click outside cancel', () => {
    expect(source).toContain("@click=\"emit('confirm')\"")
    expect(source).toContain('>Cancel</button>')
    expect(source).toContain("event.key === 'Escape'")
    expect(source).toContain("@click.self=\"!busy && emit('cancel')\"")
    expect(source).toContain('aria-modal="true"')
  })

  it('is the one way the Library removes or adds back a room that is part of Castle', () => {
    expect(library).toContain("import RoomRemoveModal from '../../components/RoomRemoveModal.vue'")
    expect(library).toContain('roomsSet(s.room, s.installed, confirmedIds(s.effect))')
    expect(library).not.toContain('switch-room')
  })
})
