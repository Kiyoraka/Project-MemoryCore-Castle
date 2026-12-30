// A Mac's web engine has no switch that mutes a whole page, so while Castle is silent the page quiets
// its own players here: every <audio>, <video> and `new Audio()`, and everything played through Web Audio.
// It works at the players' own root, so a room does not need to know about it, and a room or a member
// who mutes one player meanwhile is remembered: each comes back exactly as it was left.
//
// What this cannot reach, and what keeps its sound on a Mac: the sites open in BROWSER, a pack's or a
// project's page shown in a frame (each is a page of its own), and every other program. Castle's alert
// sounds are not the page's; the core keeps those quiet itself (src-tauri/src/sound.rs).

function descriptor(proto, name) {
  for (let at = proto; at; at = Object.getPrototypeOf(at)) {
    const found = Object.getOwnPropertyDescriptor(at, name)
    if (found) return found
  }
  return null
}

/** Takes the players of `win` in hand. -> a function that silences them all, or lets them be heard. */
export function quietPlayers(win) {
  let silent = false
  // held weakly: a player the page is done with goes, as it would without this
  const players = new Set()
  const gates = new Set()
  const each = (refs, act) => {
    for (const ref of refs) {
      const it = ref.deref()
      if (it) act(it)
      else refs.delete(ref)
    }
  }

  const Media = win.HTMLMediaElement
  const muted = Media && descriptor(Media.prototype, 'muted')
  const own = new WeakMap() // each player's own mute, as its room or the member left it
  const put = (player) => muted.set.call(player, silent || own.get(player))
  function meet(player) {
    if (own.has(player)) return
    own.set(player, muted.get.call(player))
    players.add(new WeakRef(player))
    // the speaker in a video's own controls does not go through `muted` below
    player.addEventListener('volumechange', () => {
      const real = muted.get.call(player)
      if (!silent) own.set(player, real)
      else if (!real) put(player)
    })
  }
  if (muted) {
    Object.defineProperty(Media.prototype, 'muted', {
      configurable: true,
      enumerable: true,
      get() {
        return own.has(this) ? own.get(this) : muted.get.call(this)
      },
      set(on) {
        meet(this)
        own.set(this, !!on)
        put(this)
      },
    })
    const play = Media.prototype.play
    Media.prototype.play = function (...args) {
      meet(this)
      put(this)
      return play.apply(this, args)
    }
    // one started by its own controls or by `autoplay` never calls play()
    win.document?.addEventListener(
      'play',
      (event) => {
        if (!(event.target instanceof Media)) return
        meet(event.target)
        put(event.target)
      },
      true,
    )
  }

  // Web Audio: a gate stands between each context's sounds and the speakers
  const Context = win.AudioContext
  const speakers = Context && descriptor(Context.prototype, 'destination')
  if (speakers) {
    const gateOf = new WeakMap()
    Object.defineProperty(Context.prototype, 'destination', {
      configurable: true,
      enumerable: true,
      get() {
        let gate = gateOf.get(this)
        if (!gate) {
          gate = this.createGain()
          gate.gain.value = silent ? 0 : 1
          gate.connect(speakers.get.call(this))
          gateOf.set(this, gate)
          gates.add(new WeakRef(gate))
        }
        return gate
      },
    })
  }

  return (on) => {
    silent = !!on
    each(players, put)
    each(gates, (gate) => (gate.gain.value = silent ? 0 : 1))
  }
}
