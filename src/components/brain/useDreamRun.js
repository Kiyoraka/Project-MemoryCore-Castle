// STORY with a dream brain: its own run of one of the member's worlds (dream_room.rs). The page holds the run on stage
// and its newest beat; the beats themselves live in the brain's own house.
import { computed, ref } from 'vue'
import { realityStoryBeat, realityStoryPlay, realityStoryRuns } from '../../api/castle.js'
import { useBrain } from './useBrain.js'

/** tell(words) shows a problem ('' clears it). `teller` is the name of the brain that may play, or ''. */
export function useDreamRun(tell, brain = useBrain()) {
  const teller = computed(() => {
    const s = brain.state.value
    if (!s || s.notReady || !s.choice?.reality?.includes('codex')) return ''
    const card = s.cards?.find((c) => c.kind === 'codex')
    return card && !card.problem ? card.label : ''
  })
  const asking = ref(null) // { world, runs }: which run
  const run = ref(null) // { world, visit }: the one on stage
  const card = ref(null)
  const busy = ref(false)
  let refused = false // a new run was refused: its words go once the last beat is written
  let turn = 0 // a beat that arrives after the member left is kept in the house, never put on another stage

  async function ask(world) {
    tell('')
    try {
      asking.value = { world, runs: await realityStoryRuns(world.id) }
    } catch (reason) {
      tell(String(reason))
    }
  }

  /** False when the words were not taken: the say box gives them back. */
  async function next(words) {
    if (busy.value) {
      tell(`${teller.value} is still writing the last one.`)
      return false
    }
    const mine = turn
    busy.value = true
    tell('')
    try {
      const played = await realityStoryPlay(run.value.world.id, run.value.visit, words)
      if (mine !== turn) return true
      run.value = { ...run.value, visit: played.visit }
      card.value = played.card
      tell('') // "still writing", said to a second press, is over
      return true
    } catch (reason) {
      if (mine === turn) tell(String(reason))
      return false
    } finally {
      busy.value = false
      if (refused && mine !== turn) tell('')
      refused = false
    }
  }

  /** The run put on stage: the world to show, or null when it could not be opened. */
  async function open(world, visit) {
    // a new run needs its opening written now; a stage without one would stay empty
    if (!visit && busy.value) {
      refused = true
      tell(`${teller.value} is still writing the last one. Begin the new run when it is done.`)
      return null
    }
    const mine = ++turn
    card.value = null
    if (visit) {
      try {
        const newest = await realityStoryBeat(visit)
        if (mine !== turn) return null
        card.value = newest
      } catch (reason) {
        tell(String(reason))
        return null
      }
    }
    run.value = { world, visit }
    if (!visit) next('')
    // an id of its own: the stage starts afresh, and the shelf's own world is never swapped in for it
    return { ...world, id: `dream:${visit ?? 'new'}:${mine}` }
  }

  function leave() {
    turn += 1
    run.value = null
    card.value = null
  }

  return { teller, asking, run, card, busy, ask, open, say: next, leave }
}
