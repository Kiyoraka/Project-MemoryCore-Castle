// The reports as every part of the page shares them: the bug on the top bar, the writing page, the list and
// the cards that ask.
import { reactive } from 'vue'
import { getSettings, reportPicture, reportsAccount, reportsList, reportsLooked, reportsRefresh, saveSettings } from '../../api/castle.js'

export const store = reactive({
  // false in a client edition, and until it is known
  here: false,
  reports: [],
  today: 0,
  aDay: 5,
  mode: '',
  account: null,
  busy: false,
  problem: '',
  // what is open: the writing page, and the list with one report chosen
  writing: false,
  listing: false,
  chosen: '',
  // what is written and not sent yet stays while the page is closed
  draft: { kind: 'problem', happened: '', expected: '' },
  // the room as it was when the writing page opened, kept here until the member adds it
  picture: '',
})

export function take(view) {
  if (!view) return
  store.here = view.here
  store.reports = view.reports ?? []
  store.today = view.today ?? 0
  store.aDay = view.aDay ?? 5
}

/** Reads what this computer knows. */
export async function load() {
  try {
    take(await reportsList())
    store.mode = (await getSettings()).settings?.reportProblems ?? ''
  } catch {
    // outside Castle's window
  }
}

/** What waits goes, and GitHub is asked how the reports stand. */
export async function refresh() {
  if (store.busy) return
  store.busy = true
  store.problem = ''
  try {
    take(await reportsRefresh())
  } catch (reason) {
    store.problem = String(reason)
    await load()
  } finally {
    store.busy = false
  }
}

export async function readAccount() {
  store.account = null
  try {
    store.account = await reportsAccount()
  } catch (reason) {
    store.account = { program: true, name: null, why: String(reason) }
  }
}

export async function choose(mode) {
  const { settings } = await getSettings()
  store.mode = (await saveSettings({ ...settings, reportProblems: mode })).settings?.reportProblems ?? mode
}

const painted = () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))

/** Opens the writing page. The room is pictured first, while nothing covers it. */
export async function openWriter() {
  await painted()
  store.picture = await Promise.race([reportPicture().catch(() => ''), new Promise((done) => setTimeout(() => done(''), 2500))])
  store.listing = false
  store.writing = true
}

/** Opens the list, on one report when named. */
export function openReports(id = '') {
  store.chosen = id
  store.writing = false
  store.listing = true
}

export function looked() {
  if (!store.reports.some((r) => r.fresh)) return
  store.reports.forEach((r) => (r.fresh = false))
  reportsLooked().catch(() => {})
}
