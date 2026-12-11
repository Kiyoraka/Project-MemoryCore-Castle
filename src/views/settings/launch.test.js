import { describe, expect, it } from 'vitest'
import { argumentsLine, argumentsText, linesWithoutEquals, modeLine, namesLine, parseArguments, parseVariables, sameLists, variablesText } from './launch.js'

describe('your own startup: the text boxes', () => {
  it('reads one argument per line and keeps what is inside a line', () => {
    expect(parseArguments('--add-dir\r\n  D:/My Projects/shop  \n\n--model\n')).toEqual(['--add-dir', 'D:/My Projects/shop', '--model'])
    expect(parseArguments('')).toEqual([])
    expect(parseArguments(null)).toEqual([])
    expect(argumentsText(['--add-dir', 'D:/My Projects/shop'])).toBe('--add-dir\nD:/My Projects/shop')
    expect(parseArguments(argumentsText(['a b', 'c']))).toEqual(['a b', 'c'])
  })

  it('splits a variable at the first equals sign only', () => {
    expect(parseVariables('A=1\n B = two=parts \n\nEMPTY=')).toEqual([
      ['A', '1'],
      ['B', 'two=parts'],
      ['EMPTY', ''],
    ])
    expect(variablesText([['A', '1'], ['EMPTY', '']])).toBe('A=1\nEMPTY=')
    expect(parseVariables(variablesText([['A', 'x=y']]))).toEqual([['A', 'x=y']])
  })

  it('names a line with no equals sign instead of dropping it', () => {
    expect(linesWithoutEquals('A=1\nJUSTANAME\n\n B=2')).toEqual(['JUSTANAME'])
    expect(parseVariables('JUSTANAME')).toEqual([['JUSTANAME', '']])
  })

  it('knows when a draft is the saved list', () => {
    expect(sameLists(['a'], ['a'])).toBe(true)
    expect(sameLists(['a'], ['a', 'b'])).toBe(false)
    expect(sameLists(undefined, [])).toBe(true)
    expect(sameLists([['A', '1']], [['A', '2']])).toBe(false)
  })
})

describe('your own startup: what a new session gets', () => {
  it('says the mode and where it comes from', () => {
    expect(modeLine({ mode: 'bypassPermissions', modeFrom: 'argument', personal: false })).toBe('no permission prompts (bypass), from the arguments below')
    expect(modeLine({ mode: 'auto', modeFrom: 'personal', personal: true })).toBe('auto mode, from your own Claude settings')
    expect(modeLine({ mode: 'somethingNew', modeFrom: 'argument', personal: false })).toBe('somethingNew, from the arguments below')
    expect(modeLine({ mode: '', modeFrom: 'claude', personal: false })).toBe("Claude Code's own default (your Claude settings are not read here)")
    expect(modeLine({ mode: '', modeFrom: 'claude', personal: true })).toBe("Claude Code's own default (your Claude settings name none)")
    expect(modeLine(null)).toBe('')
  })

  it('shows a token with a space in quotes, and says none for nothing', () => {
    expect(argumentsLine(['--add-dir', 'D:/My Projects'])).toBe('--add-dir "D:/My Projects"')
    expect(argumentsLine([])).toBe('none')
    expect(namesLine(['A', 'B'])).toBe('A, B')
    expect(namesLine([])).toBe('none')
  })
})
