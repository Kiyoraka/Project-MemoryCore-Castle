// MAILBOX's pure side: the listing from cmd_inbox.rs turned into the three folders, the To clean groups,
// the ticks and the words. Nothing here talks to Rust.

// The To clean groups in the order the screen shows them. Unsure comes last and starts unticked.
export const GROUPS = [
  { id: 'promotion', title: 'Promotions', tag: 'promo' },
  { id: 'newsletter', title: 'Newsletters', tag: 'newsletter' },
  { id: 'social', title: 'Social', tag: 'social' },
  { id: 'spam-like', title: 'Spam-like', tag: 'spam-like' },
  { id: 'notification', title: 'Notifications', tag: 'notification' },
  { id: 'unsure', title: 'Unsure', tag: 'unsure' },
]

const BULK = new Set(GROUPS.map((g) => g.id).filter((id) => id !== 'unsure'))

// Settings' mailbox colours in the order Rust hands them out (inbox.rs COLOURS, next_colour).
const COLOURS = ['#8ab4ff', '#7ee0a1', '#f29ad8', '#ffd27a', '#b49cff', '#7fd6e6']

// The group a judged mail sits in, or '' when it stays in the Inbox. A "clean" of a kind that is not
// plainly bulk goes to Unsure, so it is never ticked for the member.
export function groupOf(verdict) {
  if (!verdict) return ''
  if (verdict.verdict === 'unsure') return 'unsure'
  if (verdict.verdict !== 'clean') return ''
  return BULK.has(verdict.kind) ? verdict.kind : 'unsure'
}

function sender(mail) {
  return (mail.fromName || '').trim() || mail.fromAddress || '(no sender)'
}

function boxesOf(listing, only) {
  return (listing?.boxes ?? []).filter((b) => !only || b.mailbox.id === only)
}

// Every mail read, one row each, newest first; `only` keeps one mailbox's.
export function mailRows(listing, only = '') {
  const rows = []
  for (const box of boxesOf(listing, only)) {
    for (const mail of box.mails ?? []) {
      rows.push({
        key: mail.key,
        mailbox: box.mailbox.id,
        mailboxName: box.mailbox.name,
        colour: box.mailbox.colour,
        gmail: box.mailbox.host === 'imap.gmail.com',
        uid: mail.uid,
        messageId: mail.messageId,
        from: sender(mail),
        subject: mail.subject || '(no subject)',
        reason: mail.verdict?.reason || '',
        verdict: mail.verdict?.verdict || '',
        group: groupOf(mail.verdict),
        unread: !!mail.unread,
        at: mail.at || 0,
      })
    }
  }
  return rows.sort((a, b) => b.at - a.at)
}

export const toCleanRows = (listing, only = '') => mailRows(listing, only).filter((r) => r.group)
export const inboxRows = (listing, only = '') => mailRows(listing, only).filter((r) => !r.group)

// The cleaned mail of the last 30 days, newest first, each with its mailbox's dot.
export function cleanedRows(listing, only = '') {
  const boxes = new Map((listing?.boxes ?? []).map((b) => [b.mailbox.id, b.mailbox]))
  return (listing?.cleaned ?? [])
    .filter((c) => !only || c.mailbox === only)
    .map((c) => ({ ...c, from: c.from || '(no sender)', subject: c.subject || '(no subject)', colour: boxes.get(c.mailbox)?.colour ?? 'var(--text-dim)' }))
    .sort((a, b) => b.at - a.at)
}

// The To clean rows in their groups, empty groups left out.
export function groupRows(rows) {
  return GROUPS.map((g) => ({ ...g, rows: rows.filter((r) => r.group === g.id) })).filter((g) => g.rows.length)
}

export const tagOf = (group) => GROUPS.find((g) => g.id === group)?.tag ?? group

// The ticks for these rows: a row already ticked or unticked keeps the member's choice, a new one is
// ticked unless it is Unsure.
export function ticksFor(rows, prior = {}) {
  const ticks = {}
  for (const r of rows) ticks[r.key] = r.key in prior ? !!prior[r.key] : r.group !== 'unsure'
  return ticks
}

export const tickedRows = (rows, ticks) => rows.filter((r) => ticks[r.key])

// What inbox_clean needs for each ticked mail.
export function cleanItems(rows, ticks) {
  return tickedRows(rows, ticks).map((r) => ({ mailbox: r.mailbox, uid: r.uid, messageId: r.messageId, key: r.key, from: r.from, subject: r.subject }))
}

export function folderCounts(listing, only = '') {
  const rows = mailRows(listing, only)
  const toClean = rows.filter((r) => r.group).length
  return { inbox: rows.length - toClean, toClean, cleaned: cleanedRows(listing, only).length }
}

// One line for each mailbox that could not be read or sorted; the others are shown all the same.
export function boxProblems(listing, only = '') {
  return boxesOf(listing, only)
    .filter((b) => b.error)
    .map((b) => ({ id: b.mailbox.id, line: b.error.startsWith('Sorting stopped') ? `${b.mailbox.name} mailbox: ${b.error}` : `${b.mailbox.name} mailbox could not be read: ${b.error}` }))
}

const plural = (n, one, many) => `${n} ${n === 1 ? one : many}`

export const emails = (n) => plural(n, 'email', 'emails')
export const cleanLabel = (n) => `Clean ${emails(n)}`
export const cleanedLine = (n) => `${emails(n)} moved to Trash`
export const restoredLine = (n) => `${emails(n)} brought back to the inbox`

// The tab's badge: nothing at 0, 99+ past 99.
export function unreadBadge(n) {
  const count = Number(n) || 0
  if (count <= 0) return ''
  return count > 99 ? '99+' : String(count)
}

const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat']
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']

// A row's time: the hour today, the day name this past week, the date before that.
export function timeLabel(ms, now = Date.now()) {
  if (!ms) return ''
  const when = new Date(ms)
  const today = new Date(now)
  if (when.toDateString() === today.toDateString()) {
    const h = when.getHours()
    return `${h % 12 || 12}:${String(when.getMinutes()).padStart(2, '0')} ${h < 12 ? 'AM' : 'PM'}`
  }
  const startOfToday = new Date(today.getFullYear(), today.getMonth(), today.getDate()).getTime()
  if (ms < startOfToday && ms >= startOfToday - 6 * 24 * 60 * 60 * 1000) return DAYS[when.getDay()]
  const date = `${MONTHS[when.getMonth()]} ${when.getDate()}`
  return when.getFullYear() === today.getFullYear() ? date : `${date}, ${when.getFullYear()}`
}

// The IMAP host the Add form fills in for the big free-mail services (inbox.rs host_for); '' otherwise.
export function hostFor(address) {
  const domain = String(address).trim().toLowerCase().split('@')[1] ?? ''
  if (domain === 'gmail.com' || domain === 'googlemail.com') return 'imap.gmail.com'
  if (domain === 'outlook.com' || domain === 'hotmail.com' || domain === 'live.com') return 'outlook.office365.com'
  if (domain === 'yahoo.com' || domain === 'ymail.com') return 'imap.mail.yahoo.com'
  return ''
}

// The colour the next mailbox wears; Rust gives it the same one.
export const nextColour = (mailboxes) => COLOURS[(mailboxes?.length ?? 0) % COLOURS.length]
