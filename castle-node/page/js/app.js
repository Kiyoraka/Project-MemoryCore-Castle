// The node's page: a conversation with the session, drawn from its transcript, with the terminal one click away.
// All data comes from the node's routes with the rig key the person types; the key lives in sessionStorage only.
import { base64ToBytes, blocks, bytesToBase64, Conversation, inputPieces, LineReader, OffsetTracker, sendsOn, typed } from './transcript.js';
import { wearable } from './castle.js';
import { busyWords, hardwareLines, size, whyLines } from './machine.js';

const $ = (id) => document.getElementById(id);
const KEY_NAME = 'castle-node.rigKey';
const POLL_MS = 1000;
const LIST_MS = 5000;
let hardware = null;   // the machine's hardware, read once from /hardware
const THEME_MS = 15000;     // how often the node is asked whether Castle changed its theme
const HINT_AFTER_MS = 20000;
// How long after a send a missing record means the CLI lost the conversation's id.
const LOST_AFTER_MS = 30000;

// ---- the key and the node's routes ------------------------------------------------------------------------------

let memoryKey = null;
const getKey = () => { try { return sessionStorage.getItem(KEY_NAME) ?? memoryKey; } catch { return memoryKey; } };
const setKey = (key) => { memoryKey = key; try { sessionStorage.setItem(KEY_NAME, key); } catch { /* this page only */ } };
const clearKey = () => { memoryKey = null; try { sessionStorage.removeItem(KEY_NAME); } catch { /* nothing kept */ } };

class Refused extends Error {
  constructor(status, message) { super(message); this.status = status; }
}

async function ask(method, path, body) {
  const init = { method, headers: { Authorization: `Bearer ${getKey() ?? ''}` } };
  if (body !== undefined) {
    init.headers['Content-Type'] = 'application/json';
    init.body = JSON.stringify(body);
  }
  let res;
  try { res = await fetch(path, init); } catch { throw new Refused(0, 'The node cannot be reached.'); }
  if (res.status === 401) {
    showGate('The node did not accept that key.');
    throw new Refused(401, 'The node did not accept that key.');
  }
  return res;
}

async function json(method, path, body) {
  const res = await ask(method, path, body);
  const text = await res.text();
  if (!res.ok) {
    let words = text;
    try { words = JSON.parse(text).error ?? text; } catch { /* plain words */ }
    throw new Refused(res.status, words || `The node answered ${res.status}.`);
  }
  return text ? JSON.parse(text) : null;
}

// ---- state ------------------------------------------------------------------------------------------------------

let sessions = [];
let open = null;           // the open session's id
let reader = new LineReader();
let talk = new Conversation();
let pollTimer = null;
let listTimer = null;
let themeTimer = null;
let sentAt = 0;            // when the person last sent something that has had no answer yet
let asked = null;          // the question her terminal is asking now (GET /sessions/{id} "asking"), if any
let askedKey = '';         // what the drawn question card shows, so it is not redrawn on every poll
let recordFound = null;    // whether the conversation's record exists yet (GET /sessions/{id} "recordFound")
let stream = null;         // the WebSocket
let streamUp = false;
let calls = 0;
let terminal = null;       // { term, fit, tracker }, made the first time the terminal is shown
let showingTerminal = false;

// ---- the key prompt ---------------------------------------------------------------------------------------------

function showGate(problem = '') {
  clearKey();
  stopEverything();
  $('app').hidden = true;
  $('gate').hidden = false;
  $('gate-problem').textContent = problem;
  $('gate-key').value = '';
  $('gate-key').focus();
}

$('gate').addEventListener('submit', async (event) => {
  event.preventDefault();
  const key = $('gate-key').value.trim();
  if (!key) return;
  setKey(key);
  await enter();
});

$('leave').addEventListener('click', () => showGate());

async function enter() {
  let status;
  try { status = await json('GET', '/status'); } catch (e) {
    if (e.status !== 401) $('gate-problem').textContent = e.message;
    if (e.status !== 401) { $('gate').hidden = false; $('app').hidden = true; }
    return;
  }
  $('gate').hidden = true;
  $('app').hidden = false;
  $('node-name').textContent = location.hostname;
  $('node-state').textContent = `node ${status.version}`;
  connectStream();
  readCastleTheme();
  readLook();
  themeTimer = setInterval(() => { readCastleTheme(); readLook(); }, THEME_MS);
  await refreshLists();
  listTimer = setInterval(() => { refreshLists(); readVitals(); }, LIST_MS);
  readVitals();
  const wanted = location.hash.slice(1);
  if (wanted && sessions.some((s) => s.id === wanted)) openSession(wanted);
}

function stopEverything() {
  clearInterval(listTimer);
  clearInterval(themeTimer);
  clearTimeout(pollTimer);
  listTimer = pollTimer = null;
  open = null;
  if (stream) { stream.onclose = null; stream.close(); stream = null; streamUp = false; }
}

// ---- problems ---------------------------------------------------------------------------------------------------

let problemTimer = null;
function problem(words) {
  $('problem').textContent = words;
  $('problem').hidden = !words;
  clearTimeout(problemTimer);
  if (words) problemTimer = setTimeout(() => { $('problem').hidden = true; }, 8000);
}

// ---- the lists on the left --------------------------------------------------------------------------------------

function row(className, lead, title, small, onClick) {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = `row ${className}`;
  const mark = document.createElement('span');
  mark.className = lead.className;
  mark.textContent = lead.text ?? '';
  const name = document.createElement('span');
  name.textContent = title;
  b.append(mark, name);
  if (small) {
    const s = document.createElement('small');
    s.textContent = small;
    b.append(s);
  }
  b.addEventListener('click', onClick);
  return b;
}

function none(words) {
  const p = document.createElement('p');
  p.className = 'none';
  p.textContent = words;
  return p;
}

function when(iso) {
  const t = new Date(iso);
  if (Number.isNaN(t.getTime())) return '';
  const sameDay = t.toDateString() === new Date().toDateString();
  return sameDay ? t.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }) : t.toLocaleString([], { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
}

const titles = new Map(); // session id -> the conversation's title, once its transcript gave one

async function refreshLists() {
  let projects;
  try { [projects, sessions] = await Promise.all([json('GET', '/projects'), json('GET', '/sessions')]); } catch (e) {
    if (e.status !== 401) problem(e.message);
    return;
  }
  $('projects').replaceChildren(...(projects.length
    ? projects.map((p) => row('', { className: 'plus', text: '+' }, p.name, p.folder, () => startSession(p.name)))
    : [none('No project yet. Add one to projects.json on the node.')]));
  $('sessions').replaceChildren(...(sessions.length
    ? sessions.map((s) => row(s.id === open ? 'open' : '', { className: s.running ? 'dot on' : 'dot' },
      titles.get(s.id) ?? s.project, `${s.running ? 'awake' : 'ended'} · ${when(s.startedAtUtc)}`, () => openSession(s.id)))
    : [none('None yet.')]));
  drawHead();
}

// ---- this machine: processor, memory, disk ---------------------------------------------------------------------

function lasted(seconds) {
  const d = Math.floor(seconds / 86400), h = Math.floor((seconds % 86400) / 3600), m = Math.floor((seconds % 3600) / 60);
  return d ? `${d} d ${h} h` : h ? `${h} h ${m} min` : `${m} min`;
}

function meter(id, share, words) {
  const el = $(id);
  el.hidden = share === null;
  if (share === null) return;
  const percent = Math.max(0, Math.min(100, share * 100));
  el.querySelector('.value').textContent = words;
  el.querySelector('b').style.width = `${percent}%`;
  el.classList.toggle('hot', percent >= 85);
}

async function readVitals() {
  if (document.hidden || !getKey()) return;
  let v;
  try { v = await json('GET', '/vitals'); } catch { $('vitals').hidden = true; return; }   // an older node has none
  $('vitals').hidden = false;
  const cores = v.cores ? `${v.cores} core${v.cores === 1 ? '' : 's'}` : '';
  meter('v-cpu', v.cpuPercent === null ? 0 : v.cpuPercent / 100, v.cpuPercent === null ? `measuring · ${cores}` : `${Math.round(v.cpuPercent)}% · ${cores}`);
  meter('v-memory', v.memoryTotalBytes ? v.memoryUsedBytes / v.memoryTotalBytes : null, `${size(v.memoryUsedBytes)} of ${size(v.memoryTotalBytes)}`);
  meter('v-swap', v.swapTotalBytes ? v.swapUsedBytes / v.swapTotalBytes : null, `${size(v.swapUsedBytes)} of ${size(v.swapTotalBytes)}`);
  meter('v-disk', v.disk?.totalBytes ? 1 - v.disk.freeBytes / v.disk.totalBytes : null, v.disk ? `${size(v.disk.freeBytes)} free of ${size(v.disk.totalBytes)}` : '');
  const foot = [];
  if (v.sessionsProcesses) foot.push(`Conversations hold ${size(v.sessionsMemoryBytes)}`);
  if (v.nodeMemoryBytes) foot.push(`the node ${size(v.nodeMemoryBytes)}`);
  if (v.load) foot.push(`load ${v.load.map((l) => l.toFixed(2)).join(' ')}`);
  if (v.uptimeSeconds) foot.push(`up ${lasted(v.uptimeSeconds)}`);
  $('v-foot').textContent = foot.join(' · ');
  $('vitals').title = [v.host, v.os, v.processor].filter(Boolean).join('\n');
  drawBusy(v.busy);
  if (!hardware) readHardware();
}

// ---- this machine: what it is (Kondate) and who is busy (Sojō) ------------------------------------------------

async function readHardware() {
  try { hardware = await json('GET', '/hardware'); } catch { return; }   // an older node has none
  const lines = hardwareLines(hardware);
  $('hw').hidden = false;
  $('hw-cpu').textContent = lines.processor;
  $('hw-gpus').replaceChildren(...lines.graphics.map((g) => { const p = document.createElement('p'); p.textContent = g; return p; }));
  $('hw-good').textContent = lines.goodFor;
  $('hw-good').title = 'What this machine can do well, by its graphics memory (guidance, not a promise)';
}

function drawBusy(busy) {
  $('busy-box').hidden = !busy?.length;
  if (!busy?.length) return;
  $('busy').replaceChildren(...busy.map((b) => {
    const row = document.createElement('button');
    row.type = 'button';
    row.className = 'busy-row';
    row.title = `Why is ${b.name} running?`;
    const name = document.createElement('span');
    name.textContent = b.name;
    const figures = document.createElement('small');
    figures.textContent = busyWords(b);
    row.append(name, figures);
    row.addEventListener('click', () => explain(b.pid, b.name));
    return row;
  }));
}

async function explain(pid, name) {
  $('why').hidden = false;
  $('why-name').textContent = name;
  $('why-summary').textContent = 'Tracing it back…';
  $('why-lines').replaceChildren();
  let w;
  try { w = await json('GET', `/processes/${pid}`); } catch (e) {
    $('why-summary').textContent = e.status === 404 ? `${name} has ended.` : 'The node could not say.';
    return;
  }
  $('why-summary').textContent = w.summary;
  $('why-lines').replaceChildren(...whyLines(w).flatMap(([term, text]) => {
    const dt = document.createElement('dt'); dt.textContent = term;
    const dd = document.createElement('dd'); dd.textContent = text;
    return [dt, dd];
  }));
}

$('why-close').addEventListener('click', () => { $('why').hidden = true; });

async function startSession(project, resume) {
  try {
    const started = await json('POST', '/sessions', resume ? { project, resume } : { project });
    await refreshLists();
    openSession(started.id);
  } catch (e) { if (e.status !== 401) problem(e.message); }
}

// ---- the open conversation --------------------------------------------------------------------------------------

function current() { return sessions.find((s) => s.id === open) ?? null; }

function drawHead() {
  const s = current();
  $('room-title').textContent = s ? (titles.get(s.id) ?? s.project) : 'No conversation open';
  $('room-state').textContent = s ? (s.running ? `awake · ${s.project}` : `ended · ${s.project}`) : '';
  $('stop').hidden = !s?.running;
  $('resume').hidden = !s || s.running;
  $('toggle').hidden = !s;
  $('composer').hidden = !s?.running;
  // The Log is shown when it is wanted and there is a conversation to show.
  const logShown = showingTerminal && Boolean(s);
  $('terminal').hidden = !logShown;
  $('app').classList.toggle('with-log', logShown);
  if (logShown && !terminal) {
    terminal = makeTerminal();
    if (terminal) { try { terminal.fit.fit(); } catch { /* no size yet */ } attachTerminal(); }
  }
  $('empty').hidden = Boolean(s);
  drawWorking();
}

function drawWorking() {
  const s = current();
  const asking = Boolean(s?.running) && Boolean(asked);
  // The record missing well after a send: the CLI did not keep the id, so the chat would wait for ever.
  const lost = Boolean(s?.running) && !asking && recordFound === false && sentAt > 0 && Date.now() - sentAt > LOST_AFTER_MS;
  const waiting = Boolean(s?.running) && !asking && !lost && (talk.working || sentAt > 0);
  $('working').hidden = !waiting;
  // Nothing in the record a while after a send (or after a fresh start): she may be asking something in the terminal.
  const quiet = Boolean(s?.running) && !asking && !lost && sentAt > 0 && Date.now() - sentAt > HINT_AFTER_MS;
  $('hint').hidden = !quiet || showingTerminal;
  $('lost').hidden = !lost;
  drawQuestion(asking ? asked : null);
}

// ---- a question her terminal asks: shown in the chat, answered by the person -----------------------------------

function drawQuestion(question) {
  const card = $('question');
  // While a question waits, the message box would type into it: hold it until the question is answered.
  const box = $('box');
  box.disabled = Boolean(question);
  $('send').disabled = Boolean(question);
  box.placeholder = question ? 'Answer the question above first.' : `Write to ${her.name}. Enter sends, Shift+Enter is a new line.`;
  if (!question) { card.hidden = true; askedKey = ''; return; }
  const key = JSON.stringify(question);
  card.hidden = false;
  if (key === askedKey) return;
  askedKey = key;
  $('q-lines').replaceChildren(...question.lines.map((line) => { const p = document.createElement('p'); p.textContent = line; return p; }));
  $('q-choices').replaceChildren(...question.choices.map((choice) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = `${choice.number}. ${choice.text}`;
    if (choice.selected) b.classList.add('marked');
    b.addEventListener('click', () => answer(choice.number));
    return b;
  }));
  const chat = $('chat');
  chat.scrollTop = chat.scrollHeight;
}

async function answer(number) {
  const id = open;
  for (const b of $('q-choices').children) b.disabled = true;
  try {
    const res = await ask('POST', `/sessions/${id}/answer`, { choice: number });
    if (!res.ok) throw new Refused(res.status, await res.text());
  } catch (e) {
    if (e.status !== 401) problem(e.message);
    for (const b of $('q-choices').children) b.disabled = false;
    return;
  }
  // The screen changes as the CLI takes the answer; read it again shortly.
  askedKey = '';
  setTimeout(readState, 600);
}

async function readState() {
  const id = open;
  if (!id || !current()?.running) { asked = null; recordFound = null; drawWorking(); return; }
  try {
    const s = await json('GET', `/sessions/${id}`);
    if (id !== open) return;
    asked = s.asking ?? null;
    recordFound = typeof s.recordFound === 'boolean' ? s.recordFound : null;
    if (!s.running) refreshLists();
  } catch { /* an older node has no such route: no question card */ }
  drawWorking();
}

function openSession(id) {
  open = id;
  reader = new LineReader();
  talk = new Conversation();
  sentAt = 0;
  asked = null;
  askedKey = '';
  recordFound = null;
  $('messages').replaceChildren();
  history.replaceState(null, '', `#${id}`);
  $('side').classList.remove('shown');
  if (terminal) { terminal.tracker.reset(); terminal.term.reset(); }
  if (showingTerminal) attachTerminal();
  for (const b of $('sessions').children) b.classList.remove('open');
  drawHead();
  refreshLists();
  clearTimeout(pollTimer);
  readTranscript();
  if (current()?.running && !showingTerminal) $('box').focus();
}

async function readTranscript() {
  const id = open;
  if (!id) return;
  try {
    // Pieces of at most 4 MB: keep asking until the record's end is reached.
    for (;;) {
      const res = await ask('GET', `/sessions/${id}/transcript?offset=${reader.offset}`);
      if (!res.ok) throw new Refused(res.status, await res.text());
      const bytes = new Uint8Array(await res.arrayBuffer());
      if (id !== open) return;
      const size = Number(res.headers.get('X-Transcript-Size') ?? 0);
      if (bytes.length) draw(talk.add(reader.feed(bytes)));
      if (!bytes.length || reader.offset >= size) break;
    }
  } catch (e) {
    if (e.status === 401) return;
    problem(e.message);
  }
  if (id !== open) return;
  if (talk.title && titles.get(id) !== talk.title) { titles.set(id, talk.title); refreshLists(); }
  await readState();
  pollTimer = setTimeout(readTranscript, document.hidden ? POLL_MS * 5 : POLL_MS);
}

function draw(items) {
  if (!items.length) return;
  const chat = $('chat');
  const atEnd = chat.scrollHeight - chat.scrollTop - chat.clientHeight < 80;
  for (const item of items) {
    if (item.kind === 'her' || item.kind === 'step') sentAt = 0; // she answered, or is at work
    $('messages').append(item.kind === 'step' ? step(item.text) : bubble(item));
  }
  if (atEnd) chat.scrollTop = chat.scrollHeight;
}

function step(text) {
  const p = document.createElement('div');
  p.className = 'step';
  p.textContent = `⚙ ${text}`;
  p.title = text;
  return p;
}

function bubble(item) {
  const turn = document.createElement('div');
  turn.className = `turn ${item.kind}`;
  if (item.kind === 'her') {
    const avatar = document.createElement('span');
    avatar.className = 'avatar';
    avatar.textContent = initial(her.name);
    avatar.title = her.name;
    turn.append(avatar);
  }
  const div = document.createElement('div');
  div.className = 'msg';
  turn.append(div);
  drawBlocks(div, blocks(item.text));
  return turn;
}

function drawBlocks(into, list) {
  for (const block of list) {
    if (block.code) {
      const pre = document.createElement('pre');
      pre.textContent = block.text;
      into.append(pre);
    } else if (block.table) {
      into.append(table(block));
    } else if (block.list) {
      into.append(listOf(block));
    } else if (block.heading) {
      const h = document.createElement('p');
      h.className = `h h${block.heading}`;
      appendSpans(h, block.spans);
      into.append(h);
    } else if (block.box) {
      const box = document.createElement('aside');
      box.className = 'box';
      const title = document.createElement('p');
      title.className = 'box-title';
      title.textContent = `★ ${block.title}`;
      box.append(title);
      drawBlocks(box, block.blocks);
      into.append(box);
    } else {
      const p = document.createElement('p');
      p.className = 'para';
      appendSpans(p, block.spans);
      into.append(p);
    }
  }
}

/** A list, its items nested by their depth. */
function listOf(block) {
  const tag = block.ordered ? 'ol' : 'ul';
  const root = document.createElement(tag);
  const open = [root];
  for (const item of block.items) {
    while (open.length - 1 < item.depth) {
      const parent = open[open.length - 1];
      let host = parent.lastElementChild;
      if (!host) {
        host = document.createElement('li');
        parent.append(host);
      }
      const inner = document.createElement(tag);
      host.append(inner);
      open.push(inner);
    }
    while (open.length - 1 > item.depth) open.pop();
    const li = document.createElement('li');
    appendSpans(li, item.spans);
    open[open.length - 1].append(li);
  }
  return root;
}

function appendSpans(into, spans) {
  for (const span of spans) {
    const node = span.code ? document.createElement('code') : span.bold ? document.createElement('strong') : document.createTextNode(span.text);
    if (node.nodeType === Node.ELEMENT_NODE) node.textContent = span.text;
    into.append(node);
  }
}

/** A markdown table as a real one, in a box that scrolls sideways when it is wider than the bubble. */
function table(block) {
  const wrap = document.createElement('div');
  wrap.className = 'table';
  const t = document.createElement('table');
  const width = Math.max(block.head.length, ...block.rows.map((row) => row.length));
  const line = (cells, tag) => {
    const tr = document.createElement('tr');
    for (let c = 0; c < width; c += 1) {
      const cell = document.createElement(tag);
      appendSpans(cell, cells[c] ?? []);
      tr.append(cell);
    }
    return tr;
  };
  const thead = document.createElement('thead');
  thead.append(line(block.head, 'th'));
  const tbody = document.createElement('tbody');
  for (const row of block.rows) tbody.append(line(row, 'td'));
  t.append(thead, tbody);
  wrap.append(t);
  return wrap;
}

// ---- the composer: Enter sends, Shift+Enter is a new line -------------------------------------------------------

const box = $('box');

function grow() {
  box.style.height = 'auto';
  // +2 for the box's own border; the scroll bar shows only once the box has reached its tallest.
  box.style.height = `${Math.min(box.scrollHeight + 2, 180)}px`;
  box.style.overflowY = box.scrollHeight + 2 > 180 ? 'auto' : 'hidden';
}
box.addEventListener('input', grow);
box.addEventListener('keydown', (event) => {
  if (!sendsOn(event)) return;
  event.preventDefault();
  $('composer').requestSubmit();
});

$('composer').addEventListener('submit', async (event) => {
  event.preventDefault();
  const text = box.value.replace(/\s+$/, '');
  if (!text || !open) return;
  if (!streamUp) { problem('The live connection to the node is down; it is being tried again.'); return; }
  const id = open;
  const { paste, enter } = typed(text);
  $('send').disabled = true;
  try {
    for (const piece of inputPieces(paste)) await call({ call: 'input', session: id, base64: bytesToBase64(piece) });
    // Enter apart, a moment later, so the terminal has taken the paste as text first.
    await new Promise((done) => setTimeout(done, 250));
    await call({ call: 'input', session: id, base64: bytesToBase64(new TextEncoder().encode(enter)) });
    box.value = '';
    grow();
    sentAt = Date.now();
    drawWorking();
    $('chat').scrollTop = $('chat').scrollHeight;
  } catch (e) { problem(e.message); }
  $('send').disabled = false;
  box.focus();
});

// ---- the live connection (see STREAM.md) ------------------------------------------------------------------------

const waiting = new Map(); // call id -> { done, failed }
let retry = 0;

function connectStream() {
  const scheme = location.protocol === 'https:' ? 'wss' : 'ws';
  const socket = new WebSocket(`${scheme}://${location.host}/hub?access_token=${encodeURIComponent(getKey() ?? '')}`);
  stream = socket;
  socket.onopen = () => {
    streamUp = true;
    retry = 0;
    if (showingTerminal) attachTerminal();
  };
  socket.onmessage = (event) => {
    let m;
    try { m = JSON.parse(event.data); } catch { return; }
    if ('done' in m) {
      const w = waiting.get(m.done);
      waiting.delete(m.done);
      if (w) (m.error ? w.failed(new Error(m.error)) : w.done());
      return;
    }
    if (m.session !== open || !terminal) return;
    if (m.event === 'output') {
      const bytes = base64ToBytes(m.base64);
      const r = terminal.tracker.accept(m.generation, m.offset, bytes.length);
      if (r.clear) terminal.term.reset();
      if (r.write) terminal.term.write(r.skip ? bytes.subarray(r.skip) : bytes);
    } else if (m.event === 'exited') {
      refreshLists();
    } else if (m.event === 'lagged') {
      attachTerminal();
    }
  };
  socket.onclose = () => {
    streamUp = false;
    for (const w of waiting.values()) w.failed(new Error('The live connection to the node closed.'));
    waiting.clear();
    if (stream !== socket) return;
    // 1, 2, 4, 8 s, then every 15 s. A key the node no longer accepts shows at the next list refresh.
    setTimeout(() => { if (stream === socket && getKey()) connectStream(); }, Math.min(1000 * 2 ** retry++, 15000));
  };
}

function call(message) {
  return new Promise((done, failed) => {
    if (!streamUp) { failed(new Error('The live connection to the node is down.')); return; }
    const id = ++calls;
    waiting.set(id, { done, failed });
    stream.send(JSON.stringify({ ...message, id }));
  });
}

// ---- the terminal, one click away -------------------------------------------------------------------------------

function makeTerminal() {
  const TerminalClass = window.Terminal?.Terminal ?? window.Terminal;
  const FitClass = window.FitAddon?.FitAddon ?? window.FitAddon;
  if (!TerminalClass || !FitClass) { problem('The terminal could not be loaded.'); return null; }
  const term = new TerminalClass({
    convertEol: false, cursorBlink: true, scrollback: 5000, fontSize: 14,
    fontFamily: "'Cascadia Mono', Consolas, 'DejaVu Sans Mono', monospace",
  });
  const fit = new FitClass();
  term.loadAddon(fit);
  term.open($('screen'));
  const send = (text) => {
    const id = open;
    if (!id) return;
    for (const piece of inputPieces(text)) call({ call: 'input', session: id, base64: bytesToBase64(piece) }).catch((e) => problem(e.message));
  };
  term.onData(send);
  // A terminal sends the same carriage return for Enter and Shift+Enter; a line feed is what the CLI reads as "new line".
  term.attachCustomKeyEventHandler((event) => {
    if (event.key !== 'Enter' || !event.shiftKey || event.ctrlKey || event.altKey || event.metaKey) return true;
    if (event.type === 'keydown' && !event.isComposing) send('\n');
    return false;
  });
  term.onResize(({ cols, rows }) => { if (open && streamUp && showingTerminal) call({ call: 'resize', session: open, cols, rows }).catch(() => {}); });
  new ResizeObserver(() => { if (showingTerminal) { try { fit.fit(); } catch { /* no size yet */ } } }).observe($('screen'));
  return { term, fit, tracker: new OffsetTracker() };
}

function attachTerminal() {
  if (!open || !streamUp || !terminal) return;
  const id = open;
  call({ call: 'attach', session: id, fromOffset: terminal.tracker.next })
    .then(() => call({ call: 'resize', session: id, cols: terminal.term.cols, rows: terminal.term.rows }))
    .catch((e) => problem(e.message));
}

function showTerminal(show) {
  showingTerminal = show;
  $('toggle').setAttribute('aria-pressed', String(show));
  try { localStorage.setItem('castle-node.log', show ? 'open' : 'closed'); } catch { /* this visit only */ }
  drawHead();
  if (show && terminal) {
    try { terminal.fit.fit(); } catch { /* no size yet */ }
    attachTerminal();
  }
  if (!show && current()?.running) box.focus();
}

$('toggle').addEventListener('click', () => showTerminal(!showingTerminal));
$('hint-open').addEventListener('click', () => { showTerminal(true); terminal?.term.focus(); });
$('q-log').addEventListener('click', () => showTerminal(true));
$('lost-log').addEventListener('click', () => showTerminal(true));
$('lost-end').addEventListener('click', () => $('stop').click());
$('log-close').addEventListener('click', () => showTerminal(false));
$('menu').addEventListener('click', () => $('side').classList.toggle('shown'));

$('stop').addEventListener('click', async () => {
  if (!open) return;
  try { await ask('DELETE', `/sessions/${open}`); } catch (e) { if (e.status !== 401) problem(e.message); }
  refreshLists();
});

$('resume').addEventListener('click', () => {
  const s = current();
  if (s) startSession(s.project, s.id);
});

// ---- themes -----------------------------------------------------------------------------------------------------

const root = document.documentElement;
let castle = null;          // { worn: { vars, light }, name, wallpaper } when this node has a Castle theme
let castleVars = [];        // the variable names set on the root for it, to take off again
try { castleVars = Object.keys(JSON.parse(localStorage.getItem('castle-node.castle') ?? 'null')?.vars ?? {}); } catch { /* none */ }

function drawThemes() {
  const now = root.dataset.theme;
  for (const b of $('themes').children) b.setAttribute('aria-pressed', String(b.dataset.theme === now));
}

function takeOffCastle() {
  for (const name of castleVars) root.style.removeProperty(name);
  castleVars = [];
  root.style.removeProperty('--wallpaper');
  root.style.removeProperty('--wallpaper-position');
  root.classList.remove('wall');
  delete root.dataset.light;
}

/** Puts a theme on: one of the page's own by name, or the node's Castle theme. */
function wear(name) {
  takeOffCastle();
  if (name === 'castle' && !castle) name = matchMedia('(prefers-color-scheme: light)').matches ? 'dawn' : 'night';
  root.dataset.theme = name;
  if (name === 'castle') {
    for (const [key, value] of Object.entries(castle.worn.vars)) root.style.setProperty(key, value);
    castleVars = Object.keys(castle.worn.vars);
    if (castle.worn.light) root.dataset.light = '';
    if (castle.wallpaper) {
      root.style.setProperty('--wallpaper', `url("${castle.wallpaper}")`);
      root.style.setProperty('--wallpaper-position', castle.position);
      root.classList.add('wall');
    }
  }
  drawThemes();
}

// Her name and face, as Castle has them (the node follows a Castle, or was sent the look).
const her = { name: 'Your companion', stamp: null };
const initial = (name) => (Array.from(name)[0] || 'M').toUpperCase();

function showName(name) {
  her.name = name;
  document.title = `${name} on this node`;
  for (const el of document.querySelectorAll('.her')) el.textContent = name;
  for (const el of document.querySelectorAll('.avatar')) { el.textContent = initial(name); el.title = name; }
  $('box').placeholder = `Write to ${name}. Enter sends, Shift+Enter is a new line.`;
  try { localStorage.setItem('castle-node.name', name); } catch { /* this visit only */ }
}

function dropFace() {
  her.stamp = null;
  root.classList.remove('face');
  root.style.removeProperty('--face');
}

async function readLook() {
  let look = null;
  try {
    const res = await ask('GET', '/look');
    if (res.ok) look = await res.json();
  } catch { return; }           // not reachable or no key: leave her as she is
  if (!look) return;
  if (look.name && look.name !== her.name) showName(look.name);
  if (!look.face) { dropFace(); return; }
  if (look.faceStamp === her.stamp) return;
  try {
    const res = await ask('GET', '/look/face');
    if (!res.ok) { dropFace(); return; }
    const blob = await res.blob();
    const url = await new Promise((done, fail) => {
      const reader = new FileReader();
      reader.onload = () => done(reader.result);
      reader.onerror = fail;
      reader.readAsDataURL(blob);
    });
    root.style.setProperty('--face', `url("${url}")`);
    root.classList.add('face');
    her.stamp = look.faceStamp;
  } catch { /* the letter stays */ }
}

try {
  const kept = localStorage.getItem('castle-node.name');
  if (kept && kept.length <= 40) showName(kept);
} catch { /* the default name */ }

/** Asks the node for its Castle theme. With one, the Castle swatch shows, and it is worn unless the person chose another. */
async function readCastleTheme() {
  let theme = null;
  try {
    const res = await ask('GET', '/theme');
    if (res.ok) theme = await res.json();
  } catch { return; }           // not reachable or no key: leave the look as it is
  const worn = theme ? wearable(theme) : null;
  const swatch = $('castle-theme');
  if (!worn) {
    castle = null;
    swatch.hidden = true;
    try { localStorage.removeItem('castle-node.castle'); } catch { /* nothing kept */ }
    if (root.dataset.theme === 'castle') wear('castle');   // falls back to one of the page's own
    return;
  }
  // The same theme as at the last look stays as it is; another one is put on and its picture fetched anew.
  if (castle && castle.id === theme.id && JSON.stringify(castle.worn) === JSON.stringify(worn) && castle.hasWallpaper === Boolean(theme.wallpaper)) return;
  castle = { id: theme.id, worn, name: theme.name || 'Castle', wallpaper: null, hasWallpaper: Boolean(theme.wallpaper), position: theme.wallpaperPosition || 'center' };
  swatch.hidden = false;
  swatch.title = `Castle: ${castle.name}`;
  swatch.style.background = `linear-gradient(135deg, ${worn.vars['--accent']}, ${worn.vars['--background']})`;
  let chosen = null;
  try {
    localStorage.setItem('castle-node.castle', JSON.stringify(worn));
    chosen = localStorage.getItem('castle-node.theme');
  } catch { /* this visit only */ }
  if (chosen === null || chosen === 'castle') wear('castle');
  if (theme.wallpaper) {
    try {
      const res = await ask('GET', '/theme/wallpaper');
      if (res.ok) {
        const blob = await res.blob();
        castle.wallpaper = await new Promise((done, fail) => {
          const reader = new FileReader();
          reader.onload = () => done(reader.result);
          reader.onerror = fail;
          reader.readAsDataURL(blob);
        });
        if (root.dataset.theme === 'castle') wear('castle');
      }
    } catch { /* the colours alone */ }
  } else castle.wallpaper = null;
}

$('themes').addEventListener('click', (event) => {
  const name = event.target.dataset?.theme;
  if (!name) return;
  try { localStorage.setItem('castle-node.theme', name); } catch { /* this visit only */ }
  wear(name);
});
drawThemes();

// ---- start ------------------------------------------------------------------------------------------------------

// The Log stays as it was left in this browser.
try { showingTerminal = localStorage.getItem('castle-node.log') === 'open'; } catch { /* closed */ }
$('toggle').setAttribute('aria-pressed', String(showingTerminal));

if (getKey()) enter(); else showGate();
