import { readFileSync } from 'node:fs'
import { compileScript, compileTemplate, parse } from 'vue/compiler-sfc'
import { describe, expect, it } from 'vitest'
import {
  boxProblems,
  cleanItems,
  cleanLabel,
  cleanedLine,
  cleanedRows,
  folderCounts,
  groupOf,
  groupRows,
  hostFor,
  inboxRows,
  nextColour,
  restoredLine,
  tagOf,
  ticksFor,
  timeLabel,
  toCleanRows,
  unreadBadge,
} from './mailbox.js'

const work = { id: 'work', name: 'Work', address: 'me@gmail.com', host: 'imap.gmail.com', colour: '#8ab4ff' }
const shop = { id: 'shop', name: 'Shop', address: 'shop@mine.my', host: 'imap.mine.my', colour: '#f29ad8' }

const mail = (box, uid, at, verdict, extra = {}) => ({
  mailbox: box,
  uid,
  messageId: `m${uid}@x`,
  key: `${box}:m${uid}@x`,
  fromName: `Sender ${uid}`,
  fromAddress: `s${uid}@x.com`,
  subject: `Subject ${uid}`,
  at,
  unread: false,
  verdict,
  ...extra,
})

const listing = {
  boxes: [
    {
      mailbox: work,
      unread: 3,
      error: '',
      mails: [
        mail('work', 1, 1000, { verdict: 'clean', kind: 'promotion', reason: 'sale offer' }),
        mail('work', 2, 3000, { verdict: 'clean', kind: 'newsletter', reason: 'newsletter sender' }),
        mail('work', 3, 2000, { verdict: 'unsure', kind: 'notification', reason: 'looks like a statement' }),
        mail('work', 4, 4000, { verdict: 'keep', kind: 'personal', reason: 'a person' }),
        mail('work', 5, 5000, null, { fromName: '', subject: '' }),
        mail('work', 6, 500, { verdict: 'clean', kind: 'important', reason: 'odd' }),
      ],
    },
    { mailbox: shop, unread: 0, error: 'Shop refused the sign-in - check its app password.', mails: [] },
  ],
  cleaned: [
    { mailbox: 'work', messageId: 'old@x', key: 'work:old@x', from: 'Lazada', subject: 'deals', at: 10 },
    { mailbox: 'shop', messageId: 'o2@x', key: 'shop:o2@x', from: '', subject: '', at: 20 },
  ],
}

describe('MAILBOX groups and ticks', () => {
  it('puts each verdict in its group; a clean that is not bulk goes to Unsure', () => {
    expect(groupOf(null)).toBe('')
    expect(groupOf({ verdict: 'keep', kind: 'personal' })).toBe('')
    expect(groupOf({ verdict: 'unsure', kind: 'promotion' })).toBe('unsure')
    expect(groupOf({ verdict: 'clean', kind: 'spam-like' })).toBe('spam-like')
    expect(groupOf({ verdict: 'clean', kind: 'important' })).toBe('unsure')
  })

  it('splits the mail into To clean and Inbox, newest first', () => {
    expect(toCleanRows(listing).map((r) => r.uid)).toEqual([2, 3, 1, 6])
    expect(inboxRows(listing).map((r) => r.uid)).toEqual([5, 4])
    const bare = inboxRows(listing)[0]
    expect(bare.from).toBe('s5@x.com')
    expect(bare.subject).toBe('(no subject)')
    expect(bare.gmail).toBe(true)
    expect(bare.colour).toBe('#8ab4ff')
  })

  it('shows the groups in order with Unsure last, empty ones left out', () => {
    const groups = groupRows(toCleanRows(listing))
    expect(groups.map((g) => g.title)).toEqual(['Promotions', 'Newsletters', 'Unsure'])
    expect(groups[2].rows.map((r) => r.uid)).toEqual([3, 6])
    expect(tagOf('promotion')).toBe('promo')
  })

  it('ticks every row but Unsure, and keeps the member choices across a refresh', () => {
    const rows = toCleanRows(listing)
    const ticks = ticksFor(rows)
    expect(ticks).toEqual({ 'work:m2@x': true, 'work:m3@x': false, 'work:m1@x': true, 'work:m6@x': false })
    const changed = { ...ticks, 'work:m2@x': false, 'work:m3@x': true, 'gone:x': true }
    expect(ticksFor(rows, changed)).toEqual({ 'work:m2@x': false, 'work:m3@x': true, 'work:m1@x': true, 'work:m6@x': false })
  })

  it('hands inbox_clean only the ticked mail', () => {
    const rows = toCleanRows(listing)
    expect(cleanItems(rows, ticksFor(rows))).toEqual([
      { mailbox: 'work', uid: 2, messageId: 'm2@x', key: 'work:m2@x', from: 'Sender 2', subject: 'Subject 2' },
      { mailbox: 'work', uid: 1, messageId: 'm1@x', key: 'work:m1@x', from: 'Sender 1', subject: 'Subject 1' },
    ])
  })
})

describe('MAILBOX folders and words', () => {
  it('counts the three folders, for all or one mailbox', () => {
    expect(folderCounts(listing)).toEqual({ inbox: 2, toClean: 4, cleaned: 2 })
    expect(folderCounts(listing, 'shop')).toEqual({ inbox: 0, toClean: 0, cleaned: 1 })
    expect(folderCounts(null)).toEqual({ inbox: 0, toClean: 0, cleaned: 0 })
  })

  it('lists cleaned mail newest first with its mailbox dot', () => {
    const rows = cleanedRows(listing)
    expect(rows.map((r) => r.key)).toEqual(['shop:o2@x', 'work:old@x'])
    expect(rows[0].colour).toBe('#f29ad8')
    expect(rows[0].from).toBe('(no sender)')
  })

  it('names each mailbox that could not be read, and one whose sorting stopped', () => {
    expect(boxProblems(listing)).toEqual([{ id: 'shop', line: 'Shop mailbox could not be read: Shop refused the sign-in - check its app password.' }])
    const stopped = { boxes: [{ mailbox: work, mails: [], error: 'Sorting stopped: no answer' }] }
    expect(boxProblems(stopped)[0].line).toBe('Work mailbox: Sorting stopped: no answer')
    expect(boxProblems(listing, 'work')).toEqual([])
  })

  it('says the counts plainly', () => {
    expect(cleanLabel(2)).toBe('Clean 2 emails')
    expect(cleanLabel(1)).toBe('Clean 1 email')
    expect(cleanedLine(5)).toBe('5 emails moved to Trash')
    expect(restoredLine(1)).toBe('1 email brought back to the inbox')
    expect(unreadBadge(0)).toBe('')
    expect(unreadBadge(12)).toBe('12')
    expect(unreadBadge(240)).toBe('99+')
    expect(unreadBadge(undefined)).toBe('')
  })

  it('writes the time as the hour today, the day this week, the date before', () => {
    const now = new Date(2026, 11, 7, 15, 0).getTime()
    expect(timeLabel(new Date(2026, 11, 7, 10, 24).getTime(), now)).toBe('10:24 AM')
    expect(timeLabel(new Date(2026, 11, 7, 0, 5).getTime(), now)).toBe('12:05 AM')
    expect(timeLabel(new Date(2026, 11, 7, 13, 0).getTime(), now)).toBe('1:00 PM')
    expect(timeLabel(new Date(2026, 11, 6, 9, 0).getTime(), now)).toBe('Sun')
    expect(timeLabel(new Date(2026, 11, 1, 9, 0).getTime(), now)).toBe('Tue')
    expect(timeLabel(new Date(2026, 10, 20, 9, 0).getTime(), now)).toBe('Nov 20')
    expect(timeLabel(new Date(2025, 10, 20, 9, 0).getTime(), now)).toBe('Nov 20, 2025')
    expect(timeLabel(0, now)).toBe('')
  })

  it('fills the IMAP host for the big services and gives the next colour', () => {
    expect(hostFor('Me@Gmail.com')).toBe('imap.gmail.com')
    expect(hostFor('a@hotmail.com')).toBe('outlook.office365.com')
    expect(hostFor('a@mine.my')).toBe('')
    expect(hostFor('nothing')).toBe('')
    expect(nextColour([])).toBe('#8ab4ff')
    expect(nextColour([work, shop])).toBe('#f29ad8')
  })
})

// The screen and the room compile, and the room shows the Mailbox tab with its badge.
describe('MAILBOX screen', () => {
  const compile = (url) => {
    const source = readFileSync(url, 'utf8')
    const { descriptor, errors } = parse(source)
    expect(errors).toEqual([])
    const script = compileScript(descriptor, { id: 'x', inlineTemplate: true })
    expect(script.content.length).toBeGreaterThan(0)
    const template = compileTemplate({ source: descriptor.template.content, id: 'x', filename: 'x.vue' })
    expect(template.errors).toEqual([])
    return source
  }

  it('compiles the panel, which never uses a browser dialog', () => {
    const panel = compile(new URL('./MailboxPanel.vue', import.meta.url))
    expect(panel).not.toMatch(/window\.(confirm|alert|prompt)|\balert\(|\bconfirm\(/)
    expect(panel).toContain('type="password"')
    expect(panel).toContain('inboxClean(')
    expect(panel).toContain('Undo all')
  })

  it('compiles the room, with the Mailbox tab, its badge and a 15 minute refresh', () => {
    const room = compile(new URL('../MessagingView.vue', import.meta.url))
    expect(room).toContain("import MailboxPanel from './messaging/MailboxPanel.vue'")
    expect(room).toContain('inboxUnread')
    expect(room).toContain('15 * 60 * 1000')
  })
})
