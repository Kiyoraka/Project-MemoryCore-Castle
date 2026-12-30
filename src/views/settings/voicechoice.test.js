import { describe, expect, it } from 'vitest'
import { hasSample, isVoiceId, voiceOptions } from './voicechoice.js'

const VOICES = [
  { id: 'aaa111', name: 'Rin', about: 'british, female', sample: true },
  { id: 'bbb222', name: 'Plain', about: '', sample: false },
]

describe('the preferred voice dropdown', () => {
  it('lists the default first, then the voices by name', () => {
    expect(voiceOptions(VOICES, '')).toEqual([
      { value: '', label: 'Default voice' },
      { value: 'aaa111', label: 'Rin (british, female)' },
      { value: 'bbb222', label: 'Plain' },
    ])
  })

  it('keeps the chosen voice on show when the list does not have it', () => {
    expect(voiceOptions([], 'zzz999').map((o) => o.value)).toEqual(['', 'zzz999'])
    expect(voiceOptions(null, 'zzz999')[1].label).toBe('zzz999')
    expect(voiceOptions(VOICES, 'aaa111')).toHaveLength(3)
  })

  it('cuts a very long name, so the list stays inside the window', () => {
    const [, long] = voiceOptions([{ id: 'ccc333', name: 'A voice with a very long name for a narrow window', about: '' }], '')
    expect([...long.label].length).toBeLessThanOrEqual(34)
    expect(long.label.startsWith('A voice with a very long')).toBe(true)
    expect(long.label.endsWith('…')).toBe(true)
  })

  it('offers a sample only for a listed voice that has one', () => {
    expect(hasSample(VOICES, 'aaa111')).toBe(true)
    expect(hasSample(VOICES, 'bbb222')).toBe(false)
    expect(hasSample(VOICES, '')).toBe(false)
    expect(hasSample(null, 'aaa111')).toBe(false)
  })

  it('knows what can be a voice ID', () => {
    expect(isVoiceId(' 21m00Tcm4TlvDq8ikWAM ')).toBe(true)
    expect(isVoiceId('')).toBe(true)
    expect(isVoiceId('https://elevenlabs.io/voice')).toBe(false)
    expect(isVoiceId('a'.repeat(65))).toBe(false)
  })
})
