import { describe, expect, it } from 'vitest'
import { diskRows } from './meters.js'

describe('the stage dials', () => {
  it('DISK is the fullest drive, with every drive in the tooltip', () => {
    const rows = diskRows([
      { mount: 'C:\\', total: 1000e9, free: 700e9 },
      { mount: 'D:\\', total: 1000e9, free: 100e9 },
    ])
    expect(rows.map((r) => r.percent)).toEqual([90, 30])
    expect(rows[0].line).toContain('90%')
  })
  it('no drive read yet is an empty list, never an error', () => {
    expect(diskRows([])).toEqual([])
  })
})
