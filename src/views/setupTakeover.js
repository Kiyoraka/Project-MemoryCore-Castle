// A client edition's setup offers to bring the public Castle across (takeover.rs, docs/editions.md):
// the card's one line, the look for the old Castle, and the bring itself, which ends the way Finish
// does: the settings saved with setup done.
import { getSettings, saveSettings, takeoverBring, takeoverFound } from '../api/castle.js'

/** The old Castle when there is one to bring, else null (the public Castle, or outside Castle's window). */
export async function findOldCastle() {
  try {
    const found = await takeoverFound()
    return found?.found ? found : null
  } catch {
    return null
  }
}

/** The card's line: memory folder · N keys · database · theme. `themeName` turns a theme's id into its name. Pure. */
export function foundLine(found, themeName = (id) => id) {
  const parts = []
  if (found?.memoryFolder) parts.push(found.memoryFolder)
  if (found?.keyCount) parts.push(`${found.keyCount} ${found.keyCount === 1 ? 'key' : 'keys'}`)
  if (found?.hasDatabase) parts.push('database')
  if (found?.theme) parts.push(themeName(found.theme) || found.theme)
  return parts.join(' · ')
}

/** What came across, in one line for the notes box. Pure. */
export function reportLine(report) {
  const parts = []
  if (report?.copiedFiles) parts.push(`${report.copiedFiles} ${report.copiedFiles === 1 ? 'file' : 'files'}`)
  if (report?.keys) parts.push(`${report.keys} ${report.keys === 1 ? 'key' : 'keys'}`)
  if (report?.movedFolders?.length) parts.push(report.movedFolders.join(', '))
  return parts.length ? `Brought across: ${parts.join(' · ')}.` : 'Nothing new needed bringing across.'
}

/**
 * Brings the old Castle across, then saves the settings it brought with setup done, as Finish saves
 * them (start-up with Windows and the memory folder take effect there). -> { report, settings };
 * settings is null when the old Castle named no memory folder, so the member chooses one, or when
 * its database stayed behind (`report.databaseLeft`): setup stays open and offers it again next time.
 */
export async function bringAcross() {
  const report = await takeoverBring()
  if (report?.databaseLeft) return { report, settings: null }
  const view = await getSettings()
  const brought = view?.settings
  if (!brought?.memoryFolder) return { report, settings: null }
  const saved = await saveSettings({ ...brought, setupDone: true })
  return { report, settings: saved?.settings ?? { ...brought, setupDone: true } }
}
