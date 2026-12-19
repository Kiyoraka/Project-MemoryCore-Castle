// A session's transcript as a conversation. Pure: no DOM, importable under node (see ../tests.mjs).
//
// The node serves the record as raw bytes from an offset; LineReader turns the pieces into whole JSON lines,
// and Conversation turns the lines into what the chat shows: what was said by whom, and one quiet line per
// tool she used.

/** Raw pieces in, parsed lines out. A line cut in two (or a character cut in two) waits for the next piece. */
export class LineReader {
  #decoder = new TextDecoder('utf-8');
  #held = '';
  /** The offset to ask the node for next. */
  offset = 0;

  feed(bytes) {
    this.offset += bytes.length;
    this.#held += this.#decoder.decode(bytes, { stream: true });
    const lines = this.#held.split('\n');
    this.#held = lines.pop();
    const out = [];
    for (const line of lines) {
      if (!line.trim()) continue;
      try { out.push(JSON.parse(line)); } catch { /* a line that is not JSON is skipped */ }
    }
    return out;
  }
}

/** Text the CLI writes into the record for itself, not something the person said. */
function isMachineText(text) {
  const t = text.trimStart();
  return t.startsWith('<') || t.startsWith('Caveat:') || t.startsWith('[Request interrupted');
}

const BRIEF_KEYS = ['command', 'file_path', 'path', 'pattern', 'query', 'url', 'description', 'prompt', 'skill'];

/** One quiet line for a tool she used: its name and the most telling input, on one line. */
export function stepText(name, input) {
  let brief = '';
  if (input && typeof input === 'object') {
    for (const key of BRIEF_KEYS) {
      if (typeof input[key] === 'string' && input[key]) { brief = input[key]; break; }
    }
  }
  brief = brief.replace(/\s+/g, ' ').trim();
  if (brief.length > 120) brief = brief.slice(0, 117) + '...';
  return brief ? `${name}: ${brief}` : String(name);
}

export class Conversation {
  /** { kind: 'me' | 'her' | 'step', text } in order. */
  items = [];
  /** True while she has been asked something and has not finished her turn. */
  working = false;
  /** The title the CLI gave the conversation, when it has. */
  title = null;

  /** Takes parsed lines; returns the items added by them. */
  add(lines) {
    const before = this.items.length;
    for (const line of lines) this.#one(line);
    return this.items.slice(before);
  }

  #one(entry) {
    if (!entry || typeof entry !== 'object') return;
    if (entry.type === 'ai-title' || entry.type === 'custom-title') {
      const title = entry.aiTitle ?? entry.customTitle ?? entry.title;
      if (typeof title === 'string' && title.trim()) this.title = title.trim();
      return;
    }
    if (entry.isSidechain || entry.isMeta || entry.isCompactSummary) return;
    const message = entry.message;
    if (!message) return;
    if (entry.type === 'user') {
      const parts = typeof message.content === 'string' ? [{ type: 'text', text: message.content }] : (message.content ?? []);
      for (const part of parts) {
        if (part.type === 'tool_result') { this.working = true; continue; }
        if (part.type !== 'text' || typeof part.text !== 'string' || isMachineText(part.text)) continue;
        const text = part.text.trim();
        if (!text) continue;
        this.items.push({ kind: 'me', text });
        this.working = true;
      }
    } else if (entry.type === 'assistant') {
      for (const part of message.content ?? []) {
        if (part.type === 'text' && typeof part.text === 'string' && part.text.trim()) {
          this.items.push({ kind: 'her', text: part.text.trim() });
        } else if (part.type === 'tool_use') {
          this.items.push({ kind: 'step', text: stepText(part.name ?? 'tool', part.input) });
        }
      }
      // Her turn is over when the model stopped by itself; a stop for a tool means more is coming.
      const reason = message.stop_reason;
      this.working = !(reason === 'end_turn' || reason === 'stop_sequence' || reason === 'refusal' || reason === 'max_tokens');
    }
  }
}

/** Text as spans { text, code?, bold? }: only `inline code` and **bold** are read. */
function spansOf(plain) {
  const spans = [];
  const pattern = /`([^`\n]+)`|\*\*([^*\n]+)\*\*/g;
  let at = 0;
  let found;
  while ((found = pattern.exec(plain))) {
    if (found.index > at) spans.push({ text: plain.slice(at, found.index) });
    spans.push(found[1] !== undefined ? { text: found[1], code: true } : { text: found[2], bold: true });
    at = found.index + found[0].length;
  }
  if (at < plain.length) spans.push({ text: plain.slice(at) });
  return spans;
}

const ROW = /^\s*\|.*\|\s*$/;
const RULE = /^\s*\|?(\s*:?-{3,}:?\s*\|)+\s*(:?-{3,}:?\s*)?$/;

/** One table line's cells, as spans; a \| inside a cell stays a bar. */
function cellsOf(line) {
  const inner = line.trim().replace(/^\|/, '').replace(/\|$/, '');
  return inner.split(/(?<!\\)\|/).map((cell) => spansOf(cell.trim().replace(/\\\|/g, '|')));
}

const ITEM = /^(\s*)([-*+]|\d{1,3}[.)])\s+(.*)$/;
const HEADING = /^\s{0,3}(#{1,6})\s+(.+?)\s*#*\s*$/;
// Claude Code's insight box: a `★ Insight ─────` line, the text, then a `─────` line.
const BOX_TOP = /^\s*`?\s*★\s*(.*?)\s*[─━-]{3,}\s*`?\s*$/;
const BOX_END = /^\s*`?\s*[─━]{5,}\s*`?\s*$/;

/**
 * A message's text as blocks:
 *   { code: true, text }                         a fenced block
 *   { table: true, head, rows }                  a markdown table (each cell a list of spans)
 *   { list: true, ordered, items }               consecutive list lines; an item is { depth, spans }
 *   { heading: 1..6, spans }                     a # line
 *   { box: true, title, blocks }                 Claude Code's ★ insight box, its inside as blocks
 *   { code: false, spans }                       everything else, as written
 * A span is { text, code?, bold? }. Only these, `inline code` and **bold** are read.
 */
export function blocks(text) {
  const out = [];
  const para = (lines) => {
    const plain = lines.join('\n').replace(/^\n+|\n+$/g, '');
    if (!plain.trim()) return;
    const spans = spansOf(plain);
    if (spans.length) out.push({ code: false, spans });
  };
  const prose = (lines) => {
    let held = [];
    let list = null;
    const endList = () => {
      if (list) out.push(list);
      list = null;
    };
    for (const line of lines) {
      const item = ITEM.exec(line);
      const heading = HEADING.exec(line);
      if (item) {
        const ordered = /\d/.test(item[2]);
        if (list && list.ordered !== ordered && item[1].length === 0) endList();
        if (!list) {
          para(held);
          held = [];
          list = { list: true, ordered, items: [] };
        }
        list.items.push({ depth: Math.min(3, Math.floor(item[1].replace(/\t/g, '  ').length / 2)), spans: spansOf(item[3]) });
      } else if (list && line.trim() && /^\s+\S/.test(line)) {
        // an indented line under an item carries on that item
        const last = list.items[list.items.length - 1];
        last.spans.push({ text: ' ' }, ...spansOf(line.trim()));
      } else if (heading) {
        endList();
        para(held);
        held = [];
        out.push({ heading: heading[1].length, spans: spansOf(heading[2]) });
      } else {
        if (list && !line.trim()) continue; // a blank line inside a list does not end it yet
        endList();
        held.push(line);
      }
    }
    endList();
    para(held);
  };
  const pieces = text.split(/```[^\n]*\n?/);
  pieces.forEach((piece, n) => {
    if (n % 2 === 1) {
      out.push({ code: true, text: piece.replace(/\n$/, '') });
      return;
    }
    if (!piece.trim()) return;
    const lines = piece.split('\n');
    let held = [];
    for (let i = 0; i < lines.length; i += 1) {
      const top = BOX_TOP.exec(lines[i]);
      if (top) {
        const close = lines.findIndex((line, at) => at > i && BOX_END.test(line));
        if (close > 0) {
          prose(held);
          held = [];
          out.push({ box: true, title: top[1] || 'Insight', blocks: blocks(lines.slice(i + 1, close).join('\n')) });
          i = close;
          continue;
        }
      }
      if (ROW.test(lines[i]) && RULE.test(lines[i + 1] ?? '')) {
        prose(held);
        held = [];
        const head = cellsOf(lines[i]);
        const rows = [];
        i += 2;
        while (i < lines.length && ROW.test(lines[i])) {
          rows.push(cellsOf(lines[i]));
          i += 1;
        }
        out.push({ table: true, head, rows });
        i -= 1;
        continue;
      }
      held.push(lines[i]);
    }
    prose(held);
  });
  return out;
}

/** What to type into the terminal for a chat message: the text as one paste (so its new lines do not send it), then Enter apart. */
export function typed(text) {
  return { paste: `\x1b[200~${text.replace(/\r\n?/g, '\n')}\x1b[201~`, enter: '\r' };
}

/** Enter sends; Shift+Enter (or Enter while composing with an input method) is left to the box as a new line. */
export function sendsOn(event) {
  return event.key === 'Enter' && !event.shiftKey && !event.ctrlKey && !event.altKey && !event.metaKey && !event.isComposing;
}

/** Remembers how much of a session's screen the page has (contract 4.3), so it can attach again from there. */
export class OffsetTracker {
  generation = null;
  next = 0;

  reset() { this.generation = null; this.next = 0; }

  accept(generation, offset, length) {
    let clear = false;
    if (this.generation !== generation) {
      clear = this.generation !== null;
      this.generation = generation;
      this.next = offset;
    }
    const end = offset + length;
    if (end <= this.next) return { clear, skip: length, write: false };
    const skip = Math.max(0, this.next - offset);
    this.next = end;
    return { clear, skip, write: true };
  }
}

export function bytesToBase64(bytes) {
  let s = '';
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(s);
}

export function base64ToBytes(b64) {
  const s = atob(b64);
  const out = new Uint8Array(s.length);
  for (let i = 0; i < s.length; i++) out[i] = s.charCodeAt(i);
  return out;
}

/** Text as UTF-8 pieces of at most maxBytes, never cutting a character. */
export function inputPieces(text, maxBytes = 48 * 1024) {
  const all = new TextEncoder().encode(text);
  const pieces = [];
  let start = 0;
  while (start < all.length) {
    let end = Math.min(start + maxBytes, all.length);
    while (end < all.length && end > start && (all[end] & 0xc0) === 0x80) end--;
    pieces.push(all.subarray(start, end));
    start = end;
  }
  return pieces;
}
