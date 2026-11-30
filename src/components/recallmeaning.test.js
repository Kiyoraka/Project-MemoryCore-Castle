import { describe, expect, it } from 'vitest'
import { MODEL_CHOICES, progressLine, sizeOf } from './recallmeaning.js'

describe('recall by meaning, in Settings', () => {
  it('offers the small model first and the large one second', () => {
    expect(MODEL_CHOICES.map((m) => m.name)).toEqual(['e5-small', 'bge-m3'])
    expect(MODEL_CHOICES.every((m) => m.line.length <= 90)).toBe(true)
  })

  it('says sizes the way the button shows them', () => {
    expect([sizeOf(135_390_915), sizeOf(2_200_000), sizeOf(600_000_000 * 2)]).toEqual(['129 MB', '2.1 MB', '1.1 GB'])
  })

  it('says the progress in two steps', () => {
    expect(progressLine('download', 43, 100)).toBe('Downloading… 43%')
    expect(progressLine('download', 0, 0)).toBe('Downloading… 0%')
    expect(progressLine('index', 412, 2180)).toBe('Reading your diary… 412 of 2,180 pieces')
  })
})
