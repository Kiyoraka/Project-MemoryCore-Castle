// A question a companion's program asks on its own screen, which only the Log can answer: its first steps (a folder to
// trust, a colour, its maker's terms) or an approval. Chat then says so, and sends nothing: an Enter there would answer
// for the member, and terms are theirs alone to accept. Claude Code's questions are read whole by choices.js instead.

// Gemini's own words for the folder question, whole: "do you trust me?" in a reply is talk.
const FIRST_STEPS = {
  codex: /trust this folder\?/i,
  gemini: /welcome to antigravity cli|choose your color scheme|terms of service & data use|do you trust the contents of this project\?|yes, i trust this folder/i,
}
const APPROVAL = {
  codex: /allow command|approve|apply (these )?changes|yes, proceed|\(y\/n\)|\[y\/n\]/i,
}

/** 'first-steps', 'approval' or '' for the screen's last rows. Pure. */
export function asksInLog(cli, lines) {
  const rows = (Array.isArray(lines) ? lines : []).map((l) => String(l ?? ''))
  if (FIRST_STEPS[cli]?.test(rows.join('\n'))) return 'first-steps'
  // an approval stands at the bottom; the same words further up are talk
  return APPROVAL[cli]?.test(rows.slice(-15).join('\n')) ? 'approval' : ''
}
