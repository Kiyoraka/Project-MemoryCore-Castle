// Asking the companion from a room: the request goes into the main session exactly as if the
// member sent it in Chat (several lines go in as one paste, so nothing is sent early; it waits in
// the queue while a picture is drawn or the provider changes, and is refused while the companion
// asks something). Pictures never come this way: APPEARANCE and STUDIO queue them, and
// castle-look.mjs writes the prompt without an AI.
import { sendMessage, terminalState } from './castle.js'

export async function askCompanion(lines, companion = 'your companion') {
  const state = await terminalState().catch(() => null)
  if (!state?.running) throw new Error(`Wake ${companion} first, then ask again.`)
  await sendMessage(Array.isArray(lines) ? lines.filter(Boolean).join('\n') : String(lines))
}
