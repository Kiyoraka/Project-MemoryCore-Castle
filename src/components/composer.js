// The message box's own small rules, pure and tested.

/** A line that did not go in, put back in front of whatever was typed since. */
export function restoreDraft(failed, typed) {
  const since = String(typed ?? '')
  return since.trim() ? `${failed}\n${since}` : failed
}
