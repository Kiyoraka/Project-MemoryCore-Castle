// Work that lives only in the page (an open picture, a song, a document) is said to busy.js while it is
// unsaved, so "Update by itself" waits for it and "Update now" asks first. The flag goes with the room:
// a room taken down has nothing left to lose.
import { getCurrentInstance, onBeforeUnmount, watch } from 'vue'
import { reportBusy } from '../components/busy.js'

/** `room`: the name the member reads (UNSAVED_ROOMS in busy.js); `unsaved`: a ref or a getter. */
export function useUnsaved(room, unsaved) {
  const key = `unsaved:${room}`
  watch(unsaved, (on) => reportBusy(key, !!on), { immediate: true, flush: 'sync' })
  if (getCurrentInstance()) onBeforeUnmount(() => reportBusy(key, false))
}
