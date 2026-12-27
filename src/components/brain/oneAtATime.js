import { ref } from 'vue'

/** One press at a time: `now` names the one at work ('' when none), `run` is true when its work went well. A press
 *  while another works does nothing; a failure's words go to `say`. */
export function oneAtATime(say) {
  const now = ref('')
  async function run(what, work) {
    if (now.value) return false
    now.value = what
    say('')
    try {
      await work()
      return true
    } catch (reason) {
      say(String(reason))
      return false
    } finally {
      now.value = ''
    }
  }
  return { now, run }
}
