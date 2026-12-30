// index.html holds no inline <style> or <script>. Tauri puts a hash of each one into the page's
// security policy when it builds, and once style-src holds a hash the browser no longer listens to
// 'unsafe-inline'. The <style> xterm adds while it runs is then blocked, without an error on the
// page, and the Log loses its font, its colours and its grid.
import { existsSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'

const root = fileURLToPath(new URL('../..', import.meta.url))
const page = readFileSync(`${root}index.html`, 'utf8')

describe('index.html leaves the Log its styles', () => {
  it('holds no inline <style>', () => {
    expect(page).not.toMatch(/<style[\s>]/i)
  })
  it('holds no inline <script>', () => {
    const scripts = [...page.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/gi)]
    expect(scripts.filter(([, attributes, body]) => !/\bsrc=/.test(attributes) || body.trim())).toEqual([])
  })
  it('links the start-up screen from a file that is there', () => {
    expect(page).toContain('href="/loader/loader.css"')
    expect(existsSync(`${root}public/loader/loader.css`)).toBe(true)
  })
  it("still allows the styles xterm adds ('unsafe-inline' in style-src)", () => {
    const { csp } = JSON.parse(readFileSync(`${root}src-tauri/tauri.conf.json`, 'utf8')).app.security
    expect(csp).toMatch(/style-src[^;]*'unsafe-inline'/)
  })
})
