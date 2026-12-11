// A special edition's company features: private, never in this repo. They live in their own private
// folder (core/ for the Rust side, page/ for the screens) and join a special edition's build, try or
// test only for that run: copied to src-tauri/src/company/ and src/company/ (both ignored by git),
// built with --features company, and taken out again whatever happens next.

import { cpSync, existsSync, rmSync } from 'node:fs'
import { join, resolve } from 'node:path'

export const CORE_DIR = 'src-tauri/src/company'
export const PAGE_DIR = 'src/company'

/** Why a company folder cannot be used, or '' when it can. Pure. */
export function companyProblem(folder, hasCore, hasPage) {
  if (!folder) return '--company needs the private company folder after it.'
  if (!hasCore) return `There is no core/ (the Rust side) in ${folder}.`
  if (!hasPage) return `There is no page/ (the screens) in ${folder}.`
  return ''
}

/** The tauri --features list with the company's added once. Pure. */
export function withCompany(features) {
  const list = String(features ?? '').split(',').map((f) => f.trim()).filter(Boolean)
  return [...new Set([...list, 'company'])].join(',')
}

/** Takes the company's parts out of Castle (an earlier run's too). */
export function takeCompanyOut(root) {
  for (const dir of [CORE_DIR, PAGE_DIR]) rmSync(join(root, dir), { recursive: true, force: true })
}

/** Brings the company's parts in for this run; exits with a sentence when the folder cannot be used. */
export function bringCompanyIn(root, folder) {
  const from = resolve(folder ?? '')
  const problem = companyProblem(folder, existsSync(join(from, 'core', 'mod.rs')), existsSync(join(from, 'page')))
  if (problem) {
    console.error(problem)
    process.exit(2)
  }
  takeCompanyOut(root)
  cpSync(join(from, 'core'), join(root, CORE_DIR), { recursive: true })
  cpSync(join(from, 'page'), join(root, PAGE_DIR), { recursive: true })
  return from
}
