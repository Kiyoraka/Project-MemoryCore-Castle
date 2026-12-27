import { describe, expect, it, vi } from 'vitest'
import { createRenderer, nextTick, ssrContextKey } from 'vue'

const api = vi.hoisted(() => ({ SETUP_INSTALL_EVENT: 'x', clipboardCopy: vi.fn(), openUrl: vi.fn(), setupInstallCli: vi.fn(), setupSignIn: vi.fn(), setupSignInCancel: vi.fn(async () => {}) }))
vi.mock('../api/castle.js', () => api)
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}) }))
const { default: CliSetup } = await import('./CliSetup.vue')

// The component's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
function opened() {
  const busy = []
  const check = { cli: 'gemini', label: 'Gemini', installed: false, canInstall: true }
  const app = createApp({ ...CliSetup, render: () => null }, { check, account: 'Google', recheck: () => {}, onBusy: (on) => busy.push(on) })
  const page = app.provide(ssrContextKey, {}).mount({}).$.setupState
  return { app, busy, page }
}

describe('leaving the page while an app is made ready', () => {
  it.each(['install', 'signIn'])('tells the page it is no longer busy (%s)', async (what) => {
    api.setupInstallCli.mockReturnValue(new Promise(() => {}))
    api.setupSignIn.mockReturnValue(new Promise(() => {}))
    const { app, busy, page } = opened()
    page[what]()
    await nextTick()
    expect(busy).toEqual([true])
    app.unmount()
    expect(busy).toEqual([true, false])
  })

  it('says nothing when nothing was under way', () => {
    const { app, busy } = opened()
    app.unmount()
    expect(busy).toEqual([])
  })
})
