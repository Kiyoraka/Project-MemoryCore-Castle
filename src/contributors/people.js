// Settings > About's contributors wall, the hand-written half: the names people asked for and what
// they built, and a special thanks for help that is not code (`thanks`: what for, and their page). The
// counts and avatars beside this file come from `npm run contributors` (run by `npm run bump`), the
// private reports from reports.js; this file is never written by a script.

// The founder: the first circle on the wall, marked Founder instead of a count (he commits straight
// to main, so he has no merged pull requests). His avatar is packed by the same script.
export const FOUNDER = {
  login: 'Kiyoraka',
  name: 'Kiyoraka',
  built: [
    'Created MemoryCore and MemoryCore Castle',
    'The companion, its memory and its heart',
    'WORLD, the STORY stage and CHAT',
    'The DEV tab, MARKET, STUDIO and the Sentinel',
    'Every release since 0.2.0',
  ],
}

export const PEOPLE = {
  'Brian-C69': {
    name: 'Bernard Choong',
    built: [
      'The Alerts page and its sounds',
      'The start-up screen',
      'The Weather widget and the USAGE card',
      'The graphics-card gauges',
      "MARKET's chart history",
      "CHAT's profiles and picture viewer",
      'The local VoiceStudio voice',
      'The theme carousel and the top-bar clock',
      'Music on every tab',
      'A great many fixes',
    ],
  },
  OneNonly148: {
    name: 'OneNonly148',
    built: [
      'Castle on macOS beside Windows',
      'Pausing, archiving and deleting projects',
      'The microphone for voice mode on the Mac',
      'TODAY reminders that wrap',
    ],
  },
  NecroSlav: {
    name: 'NecroSlav',
    built: [
      'STUDIO pictures with your own ComfyUI',
      'The database download that carries on where it stopped',
      "The database install's progress kept when Settings reopens",
      'Long project statuses moving into the database',
    ],
  },
  ashranhelmi: {
    name: 'Ashran Helmi',
    thanks: { for: 'The Deep Space world', url: 'https://ashranhelmi.com' },
  },
  AmirWilayah: {
    name: 'AmirWilayah (ADGepuk Research)',
    built: ['Went through Castle looking for security problems, and told us in private', 'Files outside the memory folder stay untouched', 'Files made to crash SCRIPTORIUM are refused'],
    thanks: { for: 'Security research', url: 'https://github.com/AmirWilayah' },
  },
}
