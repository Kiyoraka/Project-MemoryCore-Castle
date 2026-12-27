/** Where files dropped on HOME go: 'chat', 'log', 'brain' (its chat is on show) or '' (nothing on show takes them). */
export function dropGoes({ brain, view, terminal }) {
  if (view === 'log') return brain && !terminal ? '' : 'log'
  if (view !== 'chat') return ''
  return brain ? 'brain' : 'chat'
}
