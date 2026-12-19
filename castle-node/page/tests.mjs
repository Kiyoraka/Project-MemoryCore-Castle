// The page's pure parts, run under node:  node --test page/tests.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { luminance, rgbOf, wearable } from './js/castle.js';
import { busyWords, hardwareLines, whyLines } from './js/machine.js';
import { blocks, Conversation, inputPieces, LineReader, OffsetTracker, sendsOn, stepText, typed } from './js/transcript.js';

const bytes = (text) => new TextEncoder().encode(text);
const line = (o) => JSON.stringify(o) + '\n';
const user = (content, extra = {}) => ({ type: 'user', message: { role: 'user', content }, ...extra });
const her = (content, stop_reason = 'end_turn') => ({ type: 'assistant', message: { role: 'assistant', content, stop_reason } });

test('lines cut anywhere come out whole, and the offset counts every byte', () => {
  const all = bytes(line({ a: 'héllo' }) + line({ b: 2 }) + '{"half":');
  const reader = new LineReader();
  const out = [];
  for (let at = 0; at < all.length; at += 3) out.push(...reader.feed(all.subarray(at, at + 3)));
  assert.deepEqual(out, [{ a: 'héllo' }, { b: 2 }]);
  assert.equal(reader.offset, all.length);
  assert.deepEqual(reader.feed(bytes('1}\nnot json\n')), [{ half: 1 }]);
});

test('a conversation is what was said, with one quiet line per tool', () => {
  const talk = new Conversation();
  const added = talk.add([
    { type: 'permission-mode' },
    user('What is 12 times 12?'),
    her([{ type: 'thinking', thinking: 'hm' }, { type: 'text', text: 'Let me check.' }], null),
    her([{ type: 'tool_use', name: 'Bash', input: { command: 'echo $((12*12))\n' } }], 'tool_use'),
    user([{ type: 'tool_result', content: '144' }]),
    her([{ type: 'text', text: '144' }]),
    { type: 'ai-title', aiTitle: '12 times 12' },
  ]);
  assert.deepEqual(added, [
    { kind: 'me', text: 'What is 12 times 12?' },
    { kind: 'her', text: 'Let me check.' },
    { kind: 'step', text: 'Bash: echo $((12*12))' },
    { kind: 'her', text: '144' },
  ]);
  assert.equal(talk.working, false);
  assert.equal(talk.title, '12 times 12');
});

test('what the CLI writes for itself is not shown as the person speaking', () => {
  const talk = new Conversation();
  talk.add([
    user('<command-name>/context</command-name>'),
    user('<system-reminder>note</system-reminder>'),
    user('real words', { isMeta: true }),
    user('a helper speaking', { isSidechain: true }),
    user([{ type: 'text', text: '<local-command-stdout>x</local-command-stdout>' }]),
    user('hello'),
  ]);
  assert.deepEqual(talk.items, [{ kind: 'me', text: 'hello' }]);
});

test('she is working from the question until her turn ends', () => {
  const talk = new Conversation();
  talk.add([user('do it')]);
  assert.equal(talk.working, true);
  talk.add([her([{ type: 'tool_use', name: 'Read', input: { file_path: '/a' } }], 'tool_use')]);
  assert.equal(talk.working, true);
  talk.add([user([{ type: 'tool_result', content: 'x' }]), her([{ type: 'text', text: 'done' }])]);
  assert.equal(talk.working, false);
});

test('a step is one short line', () => {
  assert.equal(stepText('Read', { file_path: '/home/node/a.md' }), 'Read: /home/node/a.md');
  assert.equal(stepText('Wait', {}), 'Wait');
  assert.equal(stepText('Bash', { command: 'x'.repeat(300) }).length, 'Bash: '.length + 120);
});

test('fences, inline code and bold are read; the rest stays as written', () => {
  assert.deepEqual(blocks('plain <b>text</b>'), [{ code: false, spans: [{ text: 'plain <b>text</b>' }] }]);
  assert.deepEqual(blocks('run `ls` **now**\n```sh\nls -l\n```\nafter'), [
    { code: false, spans: [{ text: 'run ' }, { text: 'ls', code: true }, { text: ' ' }, { text: 'now', bold: true }] },
    { code: true, text: 'ls -l' },
    { code: false, spans: [{ text: 'after' }] },
  ]);
});

test('a markdown table is read as a table, with the text around it kept', () => {
  const got = blocks('Room:\n\n| | Used | Free |\n|---|---:|---|\n| **RAM** | `5 GB` | 4.8 |\n| Disk | 9 GB |\n\nafter');
  assert.deepEqual(got, [
    { code: false, spans: [{ text: 'Room:' }] },
    {
      table: true,
      head: [[], [{ text: 'Used' }], [{ text: 'Free' }]],
      rows: [
        [[{ text: 'RAM', bold: true }], [{ text: '5 GB', code: true }], [{ text: '4.8' }]],
        [[{ text: 'Disk' }], [{ text: '9 GB' }]],
      ],
    },
    { code: false, spans: [{ text: 'after' }] },
  ]);
  // bars without a rule line under the first are not a table
  assert.deepEqual(blocks('| a | b |\n| c | d |'), [{ code: false, spans: [{ text: '| a | b |\n| c | d |' }] }]);
});

test('lists, headings and the insight box are read', () => {
  const text = '## Errors\nToday:\n- **204** from one mailbox\n  - since `Dec 13`\n- 1 other\n\n1. ask GOC\n2. check the host\n\n`★ Insight ─────────`\n- backoff is good\n`─────────────────`\nend';
  assert.deepEqual(blocks(text), [
    { heading: 2, spans: [{ text: 'Errors' }] },
    { code: false, spans: [{ text: 'Today:' }] },
    {
      list: true,
      ordered: false,
      items: [
        { depth: 0, spans: [{ text: '204', bold: true }, { text: ' from one mailbox' }] },
        { depth: 1, spans: [{ text: 'since ' }, { text: 'Dec 13', code: true }] },
        { depth: 0, spans: [{ text: '1 other' }] },
      ],
    },
    { list: true, ordered: true, items: [{ depth: 0, spans: [{ text: 'ask GOC' }] }, { depth: 0, spans: [{ text: 'check the host' }] }] },
    { box: true, title: 'Insight', blocks: [{ list: true, ordered: false, items: [{ depth: 0, spans: [{ text: 'backoff is good' }] }] }] },
    { code: false, spans: [{ text: 'end' }] },
  ]);
  // a box with no closing line is left as written
  assert.equal(blocks('`★ Insight ─────`\nno end').some((b) => b.box), false);
});

test('the hardware reads as short lines, and a card without its own memory says so', () => {
  const got = hardwareLines({
    processor: 'Intel Pentium N3700', cores: 4, physicalCores: 4, memoryTotalBytes: 8 * 1024 ** 3,
    gpus: [{ name: 'NVIDIA GeForce RTX 3060', vramBytes: 12 * 1024 ** 3 }, { name: 'Intel HD Graphics', vramBytes: null }],
    goodFor: 'Local pictures',
  });
  assert.equal(got.processor, 'Intel Pentium N3700 · 4 cores · 8.0 GB memory');
  assert.deepEqual(got.graphics, ['NVIDIA GeForce RTX 3060 · 12.0 GB', 'Intel HD Graphics · shares memory']);
  assert.equal(hardwareLines({ processor: 'x', cores: 16, physicalCores: 8, memoryTotalBytes: 0, gpus: [], goodFor: '' }).processor, 'x · 8 cores, 16 threads');
});

test('a busy program and the answer to why it runs read plainly', () => {
  assert.equal(busyWords({ cpuPercent: 42.4, memoryBytes: 300 * 1024 ** 2 }), '42% · 300 MB');
  assert.equal(busyWords({ cpuPercent: 1.25, memoryBytes: 1024 }), '1.3% · 1.0 KB');
  assert.equal(busyWords({ cpuPercent: null, memoryBytes: 2048 }), '2.0 KB');
  const lines = whyLines({
    name: 'w3wp.exe', service: null, iisPool: 'iDexPool', memoryBytes: 1024 ** 2, exe: 'C:\\w3wp.exe',
    startedUtc: '2026-12-19T13:05:09.123+00:00',
    chain: [{ name: 'svchost.exe', service: 'WAS, W3SVC' }, { name: 'services.exe', service: null }],
  });
  assert.deepEqual(lines, [
    ['IIS app pool', 'iDexPool'],
    ['Started by', 'services.exe → svchost.exe (WAS, W3SVC) → w3wp.exe'],
    ['Running since', '2026-12-19 13:05:09 UTC'],
    ['Program', 'C:\\w3wp.exe'],
    ['Memory', '1.0 MB'],
  ]);
});

test('a message is typed as one paste, with Enter apart', () => {
  assert.deepEqual(typed('one\r\ntwo'), { paste: '\x1b[200~one\ntwo\x1b[201~', enter: '\r' });
});

test('Enter sends; Shift+Enter and composing do not', () => {
  assert.equal(sendsOn({ key: 'Enter' }), true);
  assert.equal(sendsOn({ key: 'Enter', shiftKey: true }), false);
  assert.equal(sendsOn({ key: 'Enter', isComposing: true }), false);
  assert.equal(sendsOn({ key: 'a' }), false);
});

test('the screen offset is followed across pieces and a new generation', () => {
  const t = new OffsetTracker();
  assert.deepEqual(t.accept(1, 0, 10), { clear: false, skip: 0, write: true });
  assert.deepEqual(t.accept(1, 5, 10), { clear: false, skip: 5, write: true });
  assert.deepEqual(t.accept(1, 0, 15), { clear: false, skip: 15, write: false });
  assert.deepEqual(t.accept(2, 0, 4), { clear: true, skip: 0, write: true });
  assert.equal(t.next, 4);
});

test('long input goes in pieces that never cut a character', () => {
  const pieces = inputPieces('é'.repeat(10), 5);
  assert.equal(new TextDecoder().decode(Uint8Array.from(pieces.flatMap((p) => [...p]))), 'é'.repeat(10));
  assert.ok(pieces.every((p) => p.length <= 5 && p.length % 2 === 0));
});

test('a Castle theme is worn with its own variables, an ink for its accent, and light or dark told apart', () => {
  const dark = wearable({ colors: { '--background': '#050b1f', '--text': '#eef3ff', '--accent': '#8fb8ff', '--line': 'rgba(150, 190, 255, 0.34)', '--glass-blur': '12px' } });
  assert.equal(dark.light, false);
  assert.equal(dark.vars['--line'], 'rgba(150, 190, 255, 0.34)');
  assert.equal(dark.vars['--accent-ink'], '#0b1020');           // a pale accent takes dark ink
  const light = wearable({ colors: { '--background': '#f4f1ea', '--text': '#222', '--accent': 'rgb(40, 60, 160)' } });
  assert.equal(light.light, true);
  assert.equal(light.vars['--accent-ink'], '#ffffff');          // a deep accent takes white ink
});

test('a theme without its three main colours is not worn, and an unsafe value is dropped', () => {
  assert.equal(wearable({ colors: { '--background': '#000', '--text': '#fff' } }), null);
  assert.equal(wearable(null), null);
  const worn = wearable({ colors: { '--background': '#000', '--text': '#fff', '--accent': '#f00', '--x': 'url(http://a/b)', 'plain': '#fff', '--y': 'red;}' } });
  assert.deepEqual(Object.keys(worn.vars).sort(), ['--accent', '--accent-ink', '--background', '--text']);
  assert.deepEqual(rgbOf('#abc'), [170, 187, 204]);
  assert.equal(rgbOf('var(--x)'), null);
  assert.ok(luminance([255, 255, 255]) > 0.99 && luminance([0, 0, 0]) === 0);
});
