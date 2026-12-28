// Where the member is in the Log, after every scroll and every new line. `away`: scrolled up from the
// newest line. `unseen`: lines arrived while away. `base` is xterm's baseY, how many lines have gone
// up out of the screen.
export function logScroll(before, { viewportY, baseY }) {
  const away = viewportY < baseY - 1
  return { away, unseen: away && (before.unseen || (before.away && baseY > before.base)), base: baseY }
}
