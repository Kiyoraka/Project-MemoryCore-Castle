// The state of Reality's page (DreamTab.vue), apart from its looks so it can be tested.
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { onRealityWork, realityChanges, realityDecide, realityList, realitySaveAgain, realityStart, realityStop } from '../../api/castle.js'

// What belongs to a project and outlives the page: its draft, what is going on and its problem line.
const pages = new Map()
function pageOf(folder) {
  if (!pages.has(folder)) pages.set(folder, reactive({ task: '', busy: '', problem: '' }))
  return pages.get(folder)
}

export const STATE = { working: 'Working…', waiting: 'Done', nothing: 'Nothing to change', failed: 'Not finished', stopped: 'Stopped', unsaved: 'Not saved' }

// Merge goes into the branch checked out now (`into`). Today's core says neither that nor `base`.
export function mergeOffer(work) {
  const into = work?.into
  if (into === undefined) return { label: 'Merge', off: '', ask: '' }
  if (!into) return { label: 'Merge', off: 'Merge is off: no branch is checked out in this project. Check one out first.', ask: '' }
  const other = work.base && work.base !== into
  return { label: `Merge into ${into}`, off: '', ask: other ? `This work began from ${work.base}, but ${into} is checked out now. Press again to merge into ${into}.` : '' }
}

// A double-click never answers the question it only just asked.
export const READ_MS = 700

// The member comes back to the window: what is checked out may be another by now.
export function onReturn(look, win = window, doc = document) {
  const back = () => doc.visibilityState !== 'hidden' && look()
  win.addEventListener('focus', back)
  doc.addEventListener('visibilitychange', back)
  return () => {
    win.removeEventListener('focus', back)
    doc.removeEventListener('visibilitychange', back)
  }
}

export function useReality(folder, shown = () => true) {
  const page = computed(() => pageOf(folder()))
  const field = (key) => computed({ get: () => page.value[key], set: (value) => (page.value[key] = value) })
  const task = field('task')
  const busy = field('busy')
  const problem = field('problem')
  // the one on show: a branch, '' for a new task, null for not chosen yet. A kept draft is shown again.
  const first = () => (pageOf(folder()).task.trim() ? '' : null)
  const works = ref([])
  const branch = ref(first())
  const changes = ref(null)
  const asking = ref(false) // Drop asks once
  const diff = ref(null)
  const work = computed(() => works.value.find((w) => w.branch === branch.value) ?? null)
  const working = computed(() => work.value?.state === 'working')
  const offer = computed(() => mergeOffer(work.value))
  const pressed = ref('') // the question a first press of Merge asked
  let pressedAt = 0
  const question = () => `${branch.value} ${offer.value.ask}`
  const asked = computed(() => pressed.value === question())

  // an answer that comes late, for another project or behind a newer one, is not shown
  let listsAsked = 0
  let listShown = 0
  let changesAsked = 0

  async function read() {
    const at = folder()
    const mine = ++listsAsked
    try {
      const list = await realityList(at)
      if (at !== folder() || mine < listShown) return
      listShown = mine
      works.value = list
      if (branch.value === null || (branch.value && !list.some((w) => w.branch === branch.value))) branch.value = list.at(-1)?.branch ?? null
    } catch (reason) {
      if (at === folder()) pageOf(at).problem = String(reason)
    }
  }
  async function readChanges() {
    const at = folder()
    const mine = ++changesAsked
    changes.value = null
    asking.value = false
    pressed.value = ''
    diff.value = null
    if (work.value?.state !== 'waiting') return
    try {
      const answer = await realityChanges(at, branch.value)
      if (mine === changesAsked && at === folder()) changes.value = answer
    } catch (reason) {
      if (mine === changesAsked && at === folder()) pageOf(at).problem = String(reason)
    }
  }
  watch(folder, () => {
    works.value = []
    branch.value = first()
    changes.value = null
    asking.value = false
    pressed.value = ''
    diff.value = null
    read()
  }, { flush: 'sync' })
  watch(() => `${folder()} ${branch.value} ${work.value?.state} ${work.value?.base} ${work.value?.into}`, readChanges, { immediate: true })
  const look = () => shown() && read()
  watch(shown, look)
  let leave = null
  let stop = null
  let gone = false
  onMounted(async () => {
    read()
    leave = onReturn(look)
    const off = await onRealityWork(read).catch(() => null)
    if (gone) off?.()
    else stop = off
  })
  onBeforeUnmount(() => {
    gone = true
    stop?.()
    leave?.()
  })

  // one press at a time in each project; what it says stays with the project it was pressed in
  async function doing(what, run) {
    const at = folder()
    const mine = pageOf(at)
    if (mine.busy) return
    mine.busy = what
    mine.problem = ''
    try {
      await run(at, mine)
    } catch (reason) {
      mine.problem = String(reason)
    } finally {
      mine.busy = ''
    }
  }
  const start = () => doing('start', async (at, mine) => {
    const made = await realityStart(at, mine.task)
    mine.task = ''
    if (at !== folder()) return
    await read()
    if (at === folder()) branch.value = made.branch
  })
  function decide(merge) {
    if (merge && offer.value.off) return
    if (merge && offer.value.ask && !asked.value) {
      pressed.value = question()
      pressedAt = Date.now()
      return
    }
    if (merge && offer.value.ask && Date.now() - pressedAt < READ_MS) return
    const chosen = branch.value
    return doing(merge ? 'merge' : 'drop', async (at, mine) => {
      try {
        await realityDecide(at, chosen, merge, work.value?.into ?? '')
      } catch (reason) {
        // refused, perhaps because another branch is checked out by now: its words, then a fresh list
        mine.problem = String(reason)
        pressed.value = ''
        if (at === folder()) await read()
        return
      }
      if (at !== folder()) return
      // unless they opened something else while it ran
      if (branch.value === chosen) branch.value = null
      await read()
    })
  }
  // the brain finished but its work did not reach the project: the copy is kept and may be saved again
  const saveAgain = () => doing('save', async (at) => {
    try {
      await realitySaveAgain(at, branch.value)
    } finally {
      if (at === folder()) await read()
    }
  })
  const end = () => doing('stop', () => realityStop())

  return { works, branch, changes, task, busy, problem, asking, diff, work, working, offer, asked, STATE, read, start, decide, saveAgain, end }
}
