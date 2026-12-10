import { describe, expect, it } from 'vitest'
import { level, resetWords, rows, staleWords, windowNow } from './usage.js'

const now = new Date('2026-11-11T03:00:00').getTime()
const hours = (h) => now + h * 3600e3

describe('usage card', () => {
  it('treats a window past its reset time as started over', () => {
    expect(windowNow({ usedPercent: 100, resetsAt: hours(-1) }, now)).toEqual({ usedPercent: 0, resetsAt: null, startedOver: true })
    expect(windowNow({ usedPercent: 40, resetsAt: hours(2) }, now).usedPercent).toBe(40)
    expect(windowNow(null, now)).toBeNull()
  })

  it('warms at 80% and is full at 100%', () => {
    expect([level(79), level(80), level(99.5), level(100)]).toEqual(['calm', 'warm', 'warm', 'full'])
  })

  it('says the reset time, with the weekday when it is not today', () => {
    expect(resetWords(hours(1), now)).toMatch(/^resets 4:00\sAM$/)
    expect(resetWords(new Date('2026-11-13T03:10:00').getTime(), now)).toMatch(/^resets Fri 3:10\sAM$/)
    expect(resetWords(null, now)).toBe('')
  })

  it('marks numbers older than ten minutes', () => {
    expect(staleWords(now - 5 * 60000, now)).toBe('')
    expect(staleWords(new Date('2026-11-11T02:10:00').getTime(), now)).toMatch(/^as of 2:10\sAM$/)
  })

  it('shows two bars for a CLI with numbers', () => {
    const card = rows({ status: 'ok', fiveHour: { usedPercent: 58.4, resetsAt: hours(2) }, weekly: { usedPercent: 61.5, resetsAt: hours(50) }, weeklyModel: 'Opus', observedAt: now }, now)
    expect(card.bars.map((b) => [b.label, b.percent, b.level])).toEqual([['5h', 58, 'calm'], ['Week · Opus', 62, 'calm']])
    expect(card.stale).toBe('')
  })

  it("adds a bar for each model's own week, and leaves out a window the plan does not have", () => {
    const card = rows(
      {
        status: 'ok',
        fiveHour: null,
        weekly: { usedPercent: 80, resetsAt: hours(10) },
        more: [{ label: 'Week · Fable', window: { usedPercent: 100, resetsAt: hours(10) } }],
        observedAt: now,
      },
      now,
    )
    expect(card.bars.map((b) => [b.label, b.percent, b.level])).toEqual([['Week', 80, 'warm'], ['Week · Fable', 100, 'full']])
    expect(card.message).toBe('')
    // the narrow label column: a short word on the row, the rest as a caption line above it, once
    expect(card.bars.map((b) => [b.short, b.caption])).toEqual([['Wk', ''], ['Wk', 'Fable']])
    const agy = rows(
      {
        status: 'ok',
        fiveHour: { usedPercent: 0 },
        weekly: { usedPercent: 54 },
        more: [
          { label: 'Claude and GPT · 5h', window: { usedPercent: 0 } },
          { label: 'Claude and GPT · Week', window: { usedPercent: 0 } },
        ],
      },
      now,
    )
    expect(agy.bars.map((b) => [b.short, b.caption])).toEqual([['5h', ''], ['Wk', ''], ['5h', 'Claude and GPT'], ['Wk', '']])
    const dotted = rows({ status: 'ok', more: [{ label: 'Pool · Sub · Week', window: { usedPercent: 1 } }, { label: 'Week · Model · X', window: { usedPercent: 2 } }] }, now)
    expect(dotted.bars.map((b) => [b.short, b.caption])).toEqual([['Wk', 'Pool · Sub'], ['Wk', 'Model · X']])
  })

  it('shows one quiet line when there is nothing to show', () => {
    expect(rows({ status: 'not_installed' }, now)).toEqual({ message: 'Not installed', bars: [] })
    expect(rows({ status: 'signed_out' }, now).message).toBe('Sign in to see usage')
    expect(rows({ status: 'api_key' }, now)).toEqual({ message: 'API key · billed per use', bars: [] })
    expect(rows({ status: 'ok', fiveHour: null, weekly: null }, now).message).toBe('Usage not available yet')
  })
})
