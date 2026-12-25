// Who answers in HOME, read once and shared by the panel's tabs: the chat, the log and the BRAIN page.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { brainState, brainUse, onBrainChanged } from '../../api/castle.js'

export function useBrain() {
  const state = ref(null)
  const problem = ref('')
  let stop = null
  let gone = false

  async function read() {
    try {
      state.value = await brainState()
    } catch {
      state.value = null // a client's own Castle, or outside Castle's window: no BRAIN
    }
  }
  /** Who answers from now on; '' is the main companion. True when it is so. */
  async function use(kind) {
    problem.value = ''
    try {
      state.value = await brainUse(kind)
      return true
    } catch (reason) {
      problem.value = String(reason)
      return false
    }
  }
  onMounted(async () => {
    await read()
    const off = await onBrainChanged(read).catch(() => null)
    if (gone) off?.()
    else stop = off
  })
  onBeforeUnmount(() => {
    gone = true
    stop?.()
  })
  const answering = computed(() => state.value?.choice?.answering ?? '')
  const card = computed(() => state.value?.cards?.find((c) => c.kind === answering.value) ?? null)
  return { state, problem, answering, card, read, use }
}
