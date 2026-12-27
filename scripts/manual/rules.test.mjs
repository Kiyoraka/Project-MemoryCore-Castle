import { describe, expect, it } from 'vitest'
import { checkManual } from './check.mjs'
import { chapterProblems, coverProblems, HEAVIEST, newThings, pictureProblems, pullProblems, RULE_SINCE, says } from './rules.mjs'

const guide = '# Guide\n\n## 6. HOME\n\nPress **Manage widgets**. Switch a card off, or open its settings.\n\n![HOME](manual/home-1.webp)\n\n### The cards\n\nAll of them.\n\n## 8. Apps, Diary, Projects and Library\n\n### APPS\n\nSearch rooms.\n'

describe("the manual's pictures", () => {
  it('pass when each is there, light enough and shown', () => {
    expect(pictureProblems(guide, { 'home-1.webp': 1000 })).toEqual([])
  })
  it('are refused when missing, too heavy, unused or not WebP', () => {
    expect(pictureProblems(guide, {})[0]).toContain('--only home-1')
    expect(pictureProblems(guide, { 'home-1.webp': HEAVIEST + 1 })[0]).toContain('more than 150')
    expect(pictureProblems(guide, { 'home-1.webp': 1, 'old.webp': 1 })).toEqual(['docs/manual/old.webp is not shown anywhere in the guide.'])
    expect(pictureProblems('![x](manual/a.png)', {})).toEqual(['docs/manual/a.png: pictures are WebP only.'])
  })
})

describe('a written chapter', () => {
  it('says every name its room shows, a gap in a name standing for any card', () => {
    expect(says('**Open `CHAT`** from here', 'open chat')).toBe(true)
    expect(says('Switch a card off', 'Switch … off')).toBe(true)
    expect(says('The circle is Mark done.', 'Mark done: …')).toBe(true)
    expect(chapterProblems(guide, ['home'], { home: ['Manage widgets', '… settings'] }, ['home'])).toEqual({ problems: [], waiting: [] })
    expect(chapterProblems(guide, ['home'], { home: ['Manage widgets', 'Let it out'] }, ['home']).problems).toEqual(['"HOME" does not say: Let it out'])
  })
  it('is only listed while it waits to be written, and a written one must be there', () => {
    expect(chapterProblems(guide, ['home', 'market'], { home: ['Let it out'] }, [])).toEqual({ problems: [], waiting: ['home', 'market'] })
    expect(chapterProblems(guide, ['nowhere'], {}, ['nowhere']).problems).toEqual(['nowhere has no page in the guide.'])
  })
})

describe('every new thing in the changelog', () => {
  const log = (...lines) => `# Changelog\n\n## Unreleased\n\n${lines.map((l) => `- ${l}`).join('\n')}\n\n## 0.1.0\n\n- New: an old thing nobody asks about\n`
  // the one 0.18.0 went out without (Dec 27 2026)
  const missed = "Chat shows Claude Code's warning about bypass mode as a card"

  it('is read without the repairs, from what waits, and from the newest release when nothing does', () => {
    expect(newThings(log('New: a pet', 'Fixed: a crash', 'Security: a wall', 'For builders: Vite', missed))).toEqual(['New: a pet', missed])
    expect(newThings('# Changelog\n\n## Unreleased\n\n## 0.2.0\n\n- New: a pet\n\n## 0.1.0\n\n- New: a cat\n')).toEqual(['New: a pet'])
    expect(newThings('# Changelog\n')).toEqual([])
  })
  it('is refused without a place in the manual', () => {
    expect(coverProblems(log(missed), [], guide)[0]).toContain('Not in the manual yet')
    expect(coverProblems(log(missed), [{ line: missed.slice(0, 30), guide: '#the-cards' }], guide)).toEqual([])
    expect(coverProblems(log(missed), [{ line: missed.slice(0, 30), guide: '#no-such-place' }], guide)[0]).toContain('not in the guide')
  })
  it('may need none, and then says why', () => {
    expect(coverProblems(log(missed), [{ line: missed, notNeeded: 'nothing to press or to know' }], guide)).toEqual([])
    expect(coverProblems(log(missed), [{ line: missed, notNeeded: 'no' }], guide)).toHaveLength(1)
    expect(coverProblems(log(missed), [{ line: 'Chat', guide: '#the-cards' }], guide), 'a word is not a name').toHaveLength(1)
  })
})

describe('the manual as it stands', () => {
  it('has its pictures, and every written chapter says all its room shows', () => {
    expect(checkManual().problems).toEqual([])
  })
})

describe('a pull request', () => {
  const after = RULE_SINCE + 1
  it('that changes a screen changes the manual too', () => {
    expect(pullProblems({ files: ['src/views/ChatView.vue', 'src/a.js'], number: after })[0]).toContain('src/views/ChatView.vue')
    expect(pullProblems({ files: ['src/views/ChatView.vue', 'docs/user-guide.md'], number: after })).toEqual([])
    expect(pullProblems({ files: ['src/views/ChatView.vue', 'docs/manual/chat-1.webp'], number: after })).toEqual([])
  })
  it('or says why it need not', () => {
    const files = ['src/views/ChatView.vue']
    expect(pullProblems({ files, body: '## Changes\n\nManual: not needed - only a colour in one theme\n', number: after })).toEqual([])
    for (const body of ['Manual: not needed', 'Manual: not needed - no', 'the manual is not needed - trust me', null]) expect(pullProblems({ files, body, number: after }), String(body)).toHaveLength(1)
  })
  it('that touches no screen, or came before the rule, passes', () => {
    expect(pullProblems({ files: ['src-tauri/src/a.rs', 'src/a.js'], number: after })).toEqual([])
    expect(pullProblems({ files: ['src/views/ChatView.vue'], number: RULE_SINCE })).toEqual([])
  })
})
