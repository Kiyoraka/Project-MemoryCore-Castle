// node scripts/company-test.mjs <company folder>
//
// Tests a special edition's company features (private, never in this repo): copies them in
// (scripts/company-overlay.mjs), runs their Rust tests with --features company in Castle's own test
// target folder and their page tests with vitest, then takes them out again whatever happened.

import { spawnSync } from 'node:child_process'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { bringCompanyIn, PAGE_DIR, takeCompanyOut } from './company-overlay.mjs'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const folder = process.argv[2]
if (!folder) {
  console.error('Usage: node scripts/company-test.mjs <company folder>')
  process.exit(2)
}

const shell = process.platform === 'win32'
const run = (command, list, cwd, env = {}) => spawnSync(command, list, { cwd, stdio: 'inherit', shell, env: { ...process.env, ...env } }).status ?? 1

process.on('exit', () => takeCompanyOut(root))
const from = bringCompanyIn(root, folder)
console.log(`Testing the company features from ${from}`)
const rust = run('cargo', ['test', '--lib', '--features', 'company', '--', 'company::'], join(root, 'src-tauri'), { CARGO_TARGET_DIR: 'target-test' })
const page = run('npx', ['vitest', 'run', PAGE_DIR], root)
console.log(`Rust ${rust === 0 ? 'passed' : 'FAILED'}, page ${page === 0 ? 'passed' : 'FAILED'}`)
process.exit(rust || page)
