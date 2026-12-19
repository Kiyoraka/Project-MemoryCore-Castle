// What the machine panel says about the hardware (Mei's Kondate) and the busy programs (Mei's Sojō).
// Pure words from the node's answers, so they can be tested without a page.

export function size(bytes) {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let n = Number(bytes) || 0, u = 0;
  while (n >= 1024 && u < units.length - 1) { n /= 1024; u++; }
  return `${n >= 100 || u === 0 ? Math.round(n) : n.toFixed(1)} ${units[u]}`;
}

/** The hardware as short lines: the processor, each graphics card, and what the machine is good for. */
export function hardwareLines(hw) {
  if (!hw) return null;
  const threads = hw.cores ? `${hw.cores} thread${hw.cores === 1 ? '' : 's'}` : '';
  const cores = hw.physicalCores && hw.physicalCores !== hw.cores ? `${hw.physicalCores} cores, ${threads}` : threads.replace('thread', 'core');
  const processor = [hw.processor, cores].filter(Boolean).join(' · ');
  const memory = hw.memoryTotalBytes ? `${size(hw.memoryTotalBytes)} memory` : '';
  const graphics = (hw.gpus ?? []).map((g) => (g.vramBytes ? `${g.name} · ${size(g.vramBytes)}` : `${g.name} · shares memory`));
  return { processor: [processor, memory].filter(Boolean).join(' · '), graphics, goodFor: hw.goodFor ?? '' };
}

/** One busy program's figures: processor share (when measured) and memory. */
export function busyWords(b) {
  const cpu = b.cpuPercent === null || b.cpuPercent === undefined ? null : b.cpuPercent >= 10 ? Math.round(b.cpuPercent) : b.cpuPercent.toFixed(1);
  return [cpu === null ? null : `${cpu}%`, size(b.memoryBytes)].filter(Boolean).join(' · ');
}

/** Sojō's answer as lines to show under the summary. */
export function whyLines(w) {
  const lines = [];
  if (w.service) lines.push(['Service', w.service]);
  if (w.iisPool) lines.push(['IIS app pool', w.iisPool]);
  if (w.chain?.length) {
    const path = [...w.chain].reverse().map((l) => (l.service ? `${l.name} (${l.service})` : l.name));
    lines.push(['Started by', [...path, w.name].join(' → ')]);
  }
  if (w.startedUtc) lines.push(['Running since', w.startedUtc.replace('T', ' ').replace(/\.\d+/, '').replace('+00:00', ' UTC')]);
  if (w.exe) lines.push(['Program', w.exe]);
  lines.push(['Memory', size(w.memoryBytes)]);
  return lines;
}
