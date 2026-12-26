import { describe, expect, it } from 'vitest'
import { besidePreview, focusKeys, newestForm, previewFrame, readChoices, readKeyPrompt, withRecord } from './choices.js'

describe('readChoices', () => {
  it('reads a permission prompt inside a box', () => {
    const screen = [
      '╭────────────────────────────────────────────╮',
      '│ Bash command                               │',
      '│   cargo test                               │',
      '│ Do you want to proceed?                    │',
      '│ ❯ 1. Yes                                   │',
      "│   2. Yes, and don't ask again for cargo    │",
      '│   3. No, and tell Claude what to do (esc)  │',
      '╰────────────────────────────────────────────╯',
      '',
    ]
    expect(readChoices(screen)).toEqual({
      question: 'Do you want to proceed?',
      context: 'Bash command · cargo test',
      options: [
        { number: 1, label: 'Yes' },
        { number: 2, label: "Yes, and don't ask again for cargo" },
        { number: 3, label: 'No, and tell Claude what to do', tell: true },
      ],
    })
  })

  it("marks the plan card's free-text option, and only that one", () => {
    const screen = ['Would you like to proceed?', '❯ 1. Yes, and use auto mode', '  2. Yes, manually approve edits', '  3. Tell Claude what to change']
    const menu = readChoices(screen)
    expect(menu.options.map((o) => !!o.tell)).toEqual([false, false, true])
    const form = readChoices(['Which one?', '❯ 1. Plan it with me now', '  2. Later', '  3. Type something.'])
    expect(form.options.map((o) => !!o.tell)).toEqual([false, false, true])
  })

  it('reads a question menu without a box, the marker on any line', () => {
    const screen = ['Which layout should the first theme use?', '  1. The Watch', '❯ 2. Beside Her', '  3. The Night Sky']
    const menu = readChoices(screen)
    expect(menu.question).toBe('Which layout should the first theme use?')
    expect(menu.options.map((o) => o.number)).toEqual([1, 2, 3])
  })

  it('ignores her ordinary numbered list, which has no marker', () => {
    const screen = ['Three things wait:', '1. The installer', '2. The walk', '3. The Pair screen', '', '> ']
    expect(readChoices(screen)).toBeNull()
  })

  it('ignores a menu that has scrolled far above the bottom', () => {
    const screen = ['Do you want to proceed?', '❯ 1. Yes', '  2. No', ...Array.from({ length: 12 }, (_, i) => `line ${i}`)]
    expect(readChoices(screen)).toBeNull()
  })

  it('needs options counted from one', () => {
    expect(readChoices(['Pick?', '❯ 2. Yes', '  3. No'])).toBeNull()
  })

  it('reads a question form with descriptions under the options and a divider (Nov 7 11:31 PM)', () => {
    const screen = [
      '  ← ☒ GitHub  ☐ Crypto AI  ✓ Submit  →',
      '',
      '│ "Finish the system" for Crypto AI Trading: nothing of that name exists yet',
      '│ anywhere on this PC (the Crypto Trading Management System is a different,',
      '│ finished project). To build it I need its shape. Which is it?',
      '',
      '  1. Plan it with me now',
      '     I open plan mode: scope, stack (FastAPI + Vue 3 like the Crypto TMS, or',
      '     Python bot only), exchange and paper-first rule.',
      '  2. You have a brief somewhere',
      '     Tell me where (a chat, a file, a terminal) and I read it first, then plan',
      '     from it.',
      '  3. Scaffold + plan only tonight',
      '     I write the plan and the project doc now; the build waits for the next',
      '     session.',
      '❯ 4. just put in the weekly board',
      '────────────────────────────────────────────────────────────',
      '  5. Chat about this',
      '',
      '  Enter to select · Tab/Arrow keys to navigate · ctrl+g to edit in Notepad · Esc',
      '  to cancel',
      '──────────────────────────────────────── fantasy-gate-visual-novel ─',
    ]
    const menu = readChoices(screen)
    expect(menu.question).toBe('Which is it?')
    expect(menu.options.map((o) => o.label)).toEqual([
      'Plan it with me now',
      'You have a brief somewhere',
      'Scaffold + plan only tonight',
      'just put in the weekly board',
      'Chat about this',
    ])
    expect(menu.options[0].hint).toMatch(/^I open plan mode/)
    expect(menu.options[4].hint).toBeUndefined()
  })

  it('keeps a question whose paragraph ends in a parenthesis, its context, the descriptions and the tabs (Nov 11 7:40 AM)', () => {
    const screen = [
      '❯ btw i already start mysql',
      '────────────────────────────────────────────────────────────────────────────',
      'Planning: C:\\Users\\User\\.claude\\plans\\buzzing-tumbling-newt.md',
      '────────────────────────────────────────────────────────────────────────────',
      '←  □ Diary backup  □ Old lead text  ✓ Submit  →',
      '',
      "Once the diary's text is in the database and the markdown is deleted, where",
      "should its safety copy live? (Last night you chose 'production is the backup,",
      "no dump'. Since then the push to the Portfolio stopped twice at 2026-11-05",
      "with an error, and today's second entry is still not there.)",
      '',
      '❯ 1. Day files by the door (Recommended)',
      '     The diary door rewrites one plain text file per day at every save and git',
      '     commits it, exactly like my memory\'s shadow files.',
      '  2. Production only',
      '     Your decision from last night: the Portfolio is the backup, nothing kept',
      '     locally besides the rows.',
      '  3. One SQL dump in git',
      '     Diary rows join the committed database dump as one insert line per entry.',
      '  4. Type something.',
      '────────────────────────────────────────────────────────────────────────────',
      '  5. Chat about this',
      '',
      'Enter to select · Tab/Arrow keys to navigate · Esc to cancel',
    ]
    const menu = readChoices(screen)
    expect(menu.question).toBe("Once the diary's text is in the database and the markdown is deleted, where should its safety copy live?")
    expect(menu.context).toMatch(/^\(Last night you chose 'production is the backup, no dump'\. .* still not there\.\)$/)
    expect(menu.tabs).toEqual([
      { name: 'Diary backup', done: false },
      { name: 'Old lead text', done: false },
    ])
    expect(menu.options.map((o) => o.number)).toEqual([1, 2, 3, 4, 5])
    expect(menu.options[0].hint).toMatch(/^The diary door rewrites one plain text file/)
    expect(menu.options[3].tell).toBe(true)
  })

  it('marks an answered tab', () => {
    const menu = readChoices(['← ☒ GitHub  ☐ Crypto AI  ✓ Submit →', '', 'Which one?', '❯ 1. Yes', '  2. No'])
    expect(menu.tabs).toEqual([
      { name: 'GitHub', done: true },
      { name: 'Crypto AI', done: false },
    ])
    expect(menu.question).toBe('Which one?')
  })

  it('gives the whole paragraph as context when it asks no question', () => {
    const menu = readChoices(['Pick the layout for the first theme', '❯ 1. The Watch', '  2. Beside Her'])
    expect(menu.question).toBe('')
    expect(menu.context).toBe('Pick the layout for the first theme')
  })

  it('reads nothing from an empty screen', () => {
    expect(readChoices([])).toBeNull()
    expect(readChoices(['', '   '])).toBeNull()
  })

  it('reads the folder-trust question, whose options carry no numbers', () => {
    const screen = [
      '────────────────────────────────────────',
      'Accessing workspace:',
      '',
      'D:\\Work\\Project-Bus-Management-System',
      '',
      "Quick safety check: Is this a project you created or one you trust? (Like your own code, a well-known open source project, or work from your team). If not, take a moment to review what's in this folder first.",
      '',
      "Claude Code'll be able to read, edit, and execute files here.",
      '',
      'Security guide',
      '',
      '  No, exit',
      '❯ Yes, I trust this folder',
      '',
      'Enter to confirm · Esc to cancel',
    ]
    const menu = readChoices(screen)
    expect(menu.question).toBe('Quick safety check: Is this a project you created or one you trust?')
    expect(menu.context).toBe('D:\\Work\\Project-Bus-Management-System')
    expect(menu.options).toEqual([
      { number: 1, label: 'No, exit', keys: '\x1b[A\r' },
      { number: 2, label: 'Yes, I trust this folder', keys: '\r' },
    ])
    expect(menu.trust).toBe(true)
    // Claude Code since Dec 2026: a folder inside a repository asks for the whole repository, "No" marked first
    const wider = readChoices([' Trust this repository and your home folder?', ' C:/Users/Rin', ' Opened from C:\\Users\\Rin\\memory', '', ' Files here can run code without asking. Learn more: https://code.claude.com/docs/en/permissions', '', ' ❯ No, exit', '   Yes, I trust this repository and my home folder', '', ' enter to confirm · esc to cancel', '', ''])
    expect(wider.question).toBe('Trust this repository and your home folder?')
    expect(wider.context).toBe('C:/Users/Rin')
    expect(wider.options.map((o) => [o.label, o.keys])).toEqual([['No, exit', '\r'], ['Yes, I trust this repository and my home folder', '\x1b[B\r']])
    // a plain unnumbered list is still no card
    expect(readChoices(['Yes, I think so', 'No, not today'])).toBeNull()
  })

  it("reads Claude Code's bypass warning, its first question each time a DEV tab starts in that mode (Dec 26 2026)", () => {
    const menu = readChoices([
      '────────────────────────────────────────',
      '  WARNING: Claude Code running in Bypass Permissions mode',
      '',
      '  In Bypass Permissions mode, Claude Code will not ask for your approval before running potentially dangerous',
      '  commands.',
      '  This mode should only be used in a sandboxed container/VM that has restricted internet access and can easily be',
      '  restored if damaged.',
      '',
      '  By proceeding, you accept all responsibility for actions taken while running in Bypass Permissions mode.',
      '',
      '  https://code.claude.com/docs/en/security',
      '',
      '  ❯ No, exit',
      '    Yes, I accept',
      '',
      '  enter to confirm · esc to cancel',
    ])
    expect(menu.trust).toBe(true)
    expect(menu.question).toBe('Run in Bypass Permissions mode?')
    expect(menu.context).toBe('Claude Code will not ask before it runs commands that may do harm. It is meant for a sandbox with limited internet access. By accepting, you take responsibility for what it does. More: https://code.claude.com/docs/en/security')
    expect(menu.options.map((o) => [o.label, o.keys])).toEqual([['No, exit', '\r'], ['Yes, I accept', '\x1b[B\r']])
    // a narrow Log wraps the warning
    expect(readChoices(['WARNING: Claude Code running in', 'Bypass Permissions mode', '', '❯ No, exit', '  Yes, I accept'])?.trust).toBe(true)
    // the same words in a talk, with no warning above them, are no card
    expect(readChoices(['Shall we?', '❯ No, exit', '  Yes, I accept'])).toBeNull()
  })

  it('gives a question of several answers its Submit row: the next tab in a form (Nov 19 2026)', () => {
    const screen = [
      '←  ☒ Who joins  ☒ Join does  ☒ Lyra tells  ✔ Submit  →',
      '',
      'Which notifications should Lyra give you for a class?',
      '',
      '❯ 1. [✓] Someone joined (Recommended)',
      "     A phone push in Lyra's voice the moment someone takes a seat.",
      '  2. [✓] Before class starts',
      '     The normal calendar reminders (15/30 min before) for a Class.',
      '  3. [✓] Someone left',
      '     A push when someone gives back their seat.',
      '  4. [ ] Type something',
      '     Submit',
      '────────────────────────────────────────',
      '  5. Chat about this',
      '',
      'Enter to select · Tab/Arrow keys to navigate · Esc to cancel',
    ]
    const menu = readChoices(screen)
    expect(menu.question).toBe('Which notifications should Lyra give you for a class?')
    expect(menu.tabs.map((t) => t.name)).toEqual(['Who joins', 'Join does', 'Lyra tells'])
    expect(menu.options.map((o) => o.number)).toEqual([1, 2, 3, 4, 5])
    expect(menu.options[3].hint).toBeUndefined()
    expect(menu.submit).toEqual({ label: 'Next →', keys: '\x1b[C' })
  })

  it('walks a lone question of several answers down to its Submit row and presses it', () => {
    const screen = [
      'Which ones?',
      '',
      '  1. [ ] Red',
      '❯ 2. [✓] Blue',
      '  3. [ ] Type something',
      '     Submit',
      '────────',
      '  4. Chat about this',
    ]
    const menu = readChoices(screen)
    expect(menu.tabs).toBeUndefined()
    expect(menu.submit).toEqual({ label: 'Submit', keys: '\x1b[B\x1b[B\r' })
    expect(readChoices(['Pick?', '❯ 1. Yes', '  2. No']).submit).toBeUndefined()
  })
})

describe('a question with pictures', () => {
  // a real screen: the pictures sit beside the options, on the same rows
  const screen = [
    'On the phone, how should the Lyra House look? (The desktop gets the 2x2 tile grid from design 3 either way.)',
    '',
    '❯ 1. Stacked list                +------------------------+',
    '     (Recommended)               | [rook] CASTLE          |',
    '  2. Mini 2x2 grid               | [home] HOME            |',
    '                                 +--- 12 lines hidden ----+',
    '  3. Type something.',
    '',
    '  4. Chat about this',
    'Enter to select · ↑/↓ to navigate · n to add notes · Tab to switch questions · Esc to cancel',
  ]

  it('keeps the picture out of the labels', () => {
    const menu = readChoices(screen)
    expect(menu.options.map((o) => o.label)).toEqual(['Stacked list', 'Mini 2x2 grid', 'Type something.', 'Chat about this'])
    expect(menu.options[0].hint).toBe('(Recommended)')
    expect(menu.options[0].marked).toBe(true)
    expect(menu.options[1].hint).toBeUndefined()
    expect(besidePreview('Stacked list      +-----+')).toBe('Stacked list')
    expect(besidePreview('| [rook] CASTLE     |')).toBe('')
    expect(besidePreview('+--- 12 lines hidden ---+')).toBe('')
    expect(besidePreview('Yes | no')).toBe('Yes | no')
  })

  it('shows each option whole from the record, matched by number', () => {
    const form = [
      {
        question: 'On the phone, how should the Lyra House look?',
        header: 'Phone',
        options: [
          { label: 'Stacked list (Recommended)', description: 'One column, each house a row', preview: '+----+\n| CASTLE |\n| HOME |\n| one |\n| two |\n+----+' },
          { label: 'Mini 2x2 grid', description: 'Four tiles', preview: '| a | b |\n| c | d |' },
        ],
      },
    ]
    const menu = withRecord(readChoices(screen), form)
    expect(menu.options[0].label).toBe('Stacked list (Recommended)')
    expect(menu.options[0].hint).toBe('One column, each house a row')
    expect(menu.options[0].preview.split('\n')).toHaveLength(6)
    expect(menu.options[1].preview).toBe('| a | b |\n| c | d |')
    // the extra rows Claude Code adds stay as the screen gave them
    expect(menu.options[2].label).toBe('Type something.')
    expect(menu.options[2].preview).toBeUndefined()
    expect(menu.question).toBe('On the phone, how should the Lyra House look?')
  })

  it('leaves the card as the screen gave it when the record does not fit', () => {
    const menu = readChoices(screen)
    expect(withRecord(menu, null)).toBe(menu)
    expect(withRecord(menu, [{ question: 'Other?', options: [{ label: 'Red' }, { label: 'Blue' }] }])).toBe(menu)
    expect(withRecord(null, [])).toBe(null)
  })

  it('finds the newest form in the record', () => {
    const entries = [
      { role: 'question', text: '[{"question":"old?","options":[]}]' },
      { role: 'companion', text: 'hello' },
      { role: 'question', text: '[{"question":"new?","options":[]}]' },
    ]
    expect(newestForm(entries)[0].question).toBe('new?')
    expect(newestForm([{ role: 'question', text: 'not json' }])).toBe(null)
    expect(newestForm([])).toBe(null)
  })
})


// a real Log: the focused option's picture framed beside the options, the record not written yet
const FRAMED = [
  ' ☐ Screens',
  '',
  "Driver-App's brief asks Central to only record events for now, with operator screens 'later'. From the screenshots, where should operators see driving events in THIS plan?",
  '',
  '❯ 1. Trip view + Live Map          ┌────────────────────────────────┐',
  '     (Recommended)                 │ TRIPS > View (trail card)      │',
  '  2. Also Dashboard + Rules        │ +---------------------------+  │',
  '  3. Record only                   │ | 412 points  22:22 - 04:10 |  │',
  '                                   │ | Driving events  7         |  │',
  '                                   │ | 03:40 Idling 6 min        |  │',
  '                                   └──── ✂ 6 lines hidden ─────────┘',
  '',
  '                                   Notes: press n to add notes',
  '  ──────────────────────────────────────────',
  '  Chat about this',
  '',
  'Enter to select · ↑/↓ to navigate · n to add notes · Esc to cancel',
]

describe('a waiting question\'s framed picture, read from the screen', () => {
  it('finds the frame and keeps only what is inside it', () => {
    const frame = previewFrame(FRAMED)
    expect(frame.top).toBe(4)
    expect(frame.bottom).toBe(10)
    expect(frame.text.split('\n')).toEqual([
      'TRIPS > View (trail card)',
      '+---------------------------+',
      '| 412 points  22:22 - 04:10 |',
      '| Driving events  7         |',
      '| 03:40 Idling 6 min        |',
      '…',
    ])
    expect(previewFrame(['  1. Yes', '❯ 2. No'])).toBeNull()
    expect(previewFrame([])).toBeNull()
  })

  it('reads clean labels, gives the focused option its picture and marks the menu as pictured', () => {
    const menu = readChoices(FRAMED)
    expect(menu.question).toBe('From the screenshots, where should operators see driving events in THIS plan?')
    expect(menu.options.map((o) => o.label)).toEqual(['Trip view + Live Map', 'Also Dashboard + Rules', 'Record only'])
    expect(menu.options[0].hint).toBe('(Recommended)')
    expect(menu.options[0].marked).toBe(true)
    expect(menu.options[0].preview).toMatch(/^TRIPS > View \(trail card\)\n\+---/)
    expect(menu.options[1].preview).toBeUndefined()
    expect(menu.pictured).toBe(true)
    expect(menu.markedNumber).toBe(1)
  })

  it('lets the record win once it lands: the whole label, the description and the whole picture', () => {
    const form = [{ question: 'From the screenshots?', options: [
      { label: 'Trip view + Live Map (Recommended)', description: 'Trips > View: event pins', preview: 'TRIPS > View (trail card)\nwhole' },
      { label: 'Also Dashboard + Rules', description: 'Everything in the first', preview: 'DASHBOARD' },
      { label: 'Record only', description: 'Only the backend' },
    ] }]
    const merged = withRecord(readChoices(FRAMED), form)
    expect(merged.options[0]).toMatchObject({ label: 'Trip view + Live Map (Recommended)', hint: 'Trips > View: event pins', preview: 'TRIPS > View (trail card)\nwhole', marked: true })
    expect(merged.options[1].preview).toBe('DASHBOARD')
    expect(merged.pictured).toBe(true)
  })

  it('reads the focused option two rows down when the cursor moved there', () => {
    const moved = FRAMED.map((row) => row.replace('❯ 1.', '  1.').replace('  2. Also', '❯ 2. Also'))
    const menu = readChoices(moved)
    expect(menu.markedNumber).toBe(2)
    expect(menu.options[1].preview).toMatch(/TRIPS/)
    expect(menu.options[0].preview).toBeUndefined()
  })
})

describe('show picture moves the cursor, never chooses', () => {
  it('walks down or up from the focused option with arrows only', () => {
    expect(focusKeys({ markedNumber: 1 }, 3)).toBe('\x1b[B\x1b[B')
    expect(focusKeys({ markedNumber: 3 }, 1)).toBe('\x1b[A\x1b[A')
    expect(focusKeys({ markedNumber: 2 }, 2)).toBe('')
    expect(focusKeys({}, 2)).toBe('\x1b[B')
    expect(focusKeys({ markedNumber: 1 }, 'x')).toBe('')
    for (const keys of [focusKeys({ markedNumber: 1 }, 3), focusKeys({ markedNumber: 3 }, 1)]) expect(keys).not.toMatch(/\r/)
  })
})

describe("Claude Code's one-key prompts", () => {
  it('reads the session survey of a real screen, its Learn more as context, each answer its own key', () => {
    const menu = readChoices([
      '● The plan is walked, and the caption is flagged for the next round.',
      '',
      '✻ Crunched for 1m 9s · done 1:54 · 1 shell still running',
      '',
      '● Can Anthropic look at your session transcript to help us improve Claude Code?',
      '  Learn more: https://code.claude.com/docs/en/data-usage#session-quality-surveys',
      '  y Tab: Yes   n: No   d: Don\'t ask again',
      '',
      '──────────────────────────────────────────────── asmr-room-phase-79 ─',
      '❯ ',
      '────────────────────────────────────────────────',
      '  Lyra * +46°F | 36% | 361.4k tokens',
      '  ⏵⏵ auto mode on · 1 shell · ← 1 agent · ↓ to manage',
    ])
    expect(menu.question).toBe('Can Anthropic look at your session transcript to help us improve Claude Code?')
    expect(menu.context).toBe('Learn more: https://code.claude.com/docs/en/data-usage#session-quality-surveys')
    expect(menu.options).toEqual([
      { number: 1, label: 'Yes', keys: 'y' },
      { number: 2, label: 'No', keys: 'n' },
      { number: 3, label: "Don't ask again", keys: 'd' },
    ])
    for (const o of menu.options) expect(o.keys).not.toMatch(/\r/)
  })

  it('reads the quick rating by its number keys', () => {
    const menu = readKeyPrompt(['● How is Claude doing this session? (optional)?', '  1: Bad    2: Fine   3: Good   0: Dismiss'])
    expect(menu.options.map((o) => o.keys)).toEqual(['1', '2', '3', '0'])
    expect(menu.options.map((o) => o.label)).toEqual(['Bad', 'Fine', 'Good', 'Dismiss'])
  })

  it("never makes a card of the companion's own words", () => {
    expect(readKeyPrompt(['Note: the build is done'])).toBeNull()
    expect(readKeyPrompt(['Here is the list', '  a: apples   b: bananas'])).toBeNull()
    expect(readKeyPrompt(['Which?', 'a: one only'])).toBeNull()
  })
})
