<script setup>
// A client edition's door (entitlement.rs): before its rooms open, the member signs in with the
// Library card, the same Google sign-in members use in the public Castle. The Portfolio then says
// which rooms this account may open; an account of another edition is turned away. The public
// Castle never shows this.
// An edition with its own database (edition_db.rs) has two doors on this card: its people sign in
// with their email and password there, its CEO with Google and then (once per PC) the CEO key. A
// first password is changed here before anything opens.
import { computed, ref } from 'vue'
import { editionDbCeoSignIn, editionDbChangePassword, editionDbSignIn, editionUnlock, memberSignIn, memberSignInCancel, memberSignOut } from '../api/castle.js'
import { edition, editionColours, hasDatabaseDoor } from './edition.js'
import { needsCeoKey, passwordProblem, stepAfter } from './editionGate.js'

const props = defineProps({
  // why the gate is shut, when the core said (another edition, a card not active)
  problem: { type: String, default: '' },
})
const emit = defineEmits(['opened'])

const waiting = ref(false)
const failed = ref('')
const colours = computed(() => editionColours(edition.value))
const style = computed(() => (colours.value ? { '--gate-ground': colours.value.ground, '--gate-accent': colours.value.accent ?? 'var(--accent)' } : {}))

async function signIn() {
  failed.value = ''
  waiting.value = true
  try {
    await memberSignIn()
    emit('opened')
  } catch (e) {
    failed.value = String(e?.message ?? e)
  } finally {
    waiting.value = false
  }
}

async function cancel() {
  try { await memberSignInCancel() } catch {}
}

// another account: sign this one out and start again
async function another() {
  try { await memberSignOut() } catch {}
  emit('opened')
}

// ---- an edition with its own database ----
const database = computed(() => hasDatabaseDoor(edition.value))
// 'signin' (email and password, or Google for the CEO) | 'key' (the CEO key, once per PC) | 'change' (a first password)
const step = ref('signin')
const email = ref('')
const password = ref('')
const ceoKey = ref('')
const chosen = ref('')
const again = ref('')
const signedName = ref('')
const changeProblem = computed(() => passwordProblem(signedName.value, chosen.value, again.value))

function landed(answer) {
  signedName.value = answer?.member?.signIn ?? ''
  if (stepAfter(answer) === 'change') {
    step.value = 'change'
  } else {
    emit('opened')
  }
}

async function run(work) {
  failed.value = ''
  waiting.value = true
  try {
    landed(await work())
  } catch (e) {
    if (needsCeoKey(e)) step.value = 'key'
    else failed.value = String(e?.message ?? e)
  } finally {
    waiting.value = false
  }
}

const signInByEmail = () => run(() => editionDbSignIn(email.value, password.value).finally(() => { password.value = '' }))
// the CEO: Google first (the Portfolio says this account is the CEO), then the key this PC keeps
const signInAsCeo = () => run(async () => { await memberSignIn(); return editionDbCeoSignIn() })
const useCeoKey = () => run(() => editionDbCeoSignIn(ceoKey.value).finally(() => { ceoKey.value = '' }))
const changePassword = () => run(() => editionDbChangePassword(chosen.value).finally(() => { chosen.value = ''; again.value = '' }))

// the founder's unlock: Google first (the Portfolio must say founder), then the database's admin login
// once; the CEO key is shown here once, to hand to the CEO
const unlock = ref({ adminUser: 'doadmin', adminPassword: '', ceoEmail: '', ceoName: '', ceoShortName: '', recover: false })
const madeKey = ref('')
const copied = ref(false)
async function runUnlock() {
  failed.value = ''
  waiting.value = true
  try {
    await memberSignIn()
    const done = await editionUnlock(unlock.value)
    madeKey.value = done.ceoKey
    step.value = 'made'
  } catch (e) {
    failed.value = String(e?.message ?? e)
  } finally {
    unlock.value.adminPassword = ''
    waiting.value = false
  }
}
async function copyKey() {
  try { await navigator.clipboard.writeText(madeKey.value); copied.value = true } catch {}
}
function doneWithKey() {
  madeKey.value = ''
  copied.value = false
  step.value = 'signin'
}
</script>

<template>
  <div class="edition-gate" :style="style" role="dialog" aria-modal="true" :aria-label="`Sign in to ${edition.name}`">
    <div class="card">
      <p class="gem" aria-hidden="true">◆</p>
      <h1>{{ edition.name }}</h1>
      <template v-if="database">
        <form v-if="step === 'signin'" class="form" @submit.prevent="signInByEmail">
          <p class="lead">Sign in with the email your CEO gave you.</p>
          <input v-model="email" type="text" autocomplete="username" placeholder="Email" aria-label="Email" :disabled="waiting" />
          <input v-model="password" type="password" autocomplete="current-password" placeholder="Password" aria-label="Password" :disabled="waiting" />
          <button class="primary" type="submit" :disabled="waiting || !email || !password">{{ waiting ? 'Signing in…' : 'Sign in' }}</button>
          <p class="or">or, for the CEO</p>
          <button class="ghost" type="button" :disabled="waiting" @click="signInAsCeo">Sign in with Google</button>
          <button v-if="waiting" class="link" type="button" @click="cancel">Cancel</button>
          <button class="link quiet" type="button" @click="step = 'unlock'">Unlock (Castle's founder)</button>
        </form>
        <form v-else-if="step === 'unlock'" class="form" @submit.prevent="runUnlock">
          <p class="lead">For Castle's founder: sign in with Google, then the database's admin login once. It is never kept.</p>
          <input v-model="unlock.adminUser" type="text" autocomplete="off" placeholder="Admin user" aria-label="Admin user" :disabled="waiting" />
          <input v-model="unlock.adminPassword" type="password" autocomplete="off" placeholder="Admin password" aria-label="Admin password" :disabled="waiting" />
          <label class="check"><input v-model="unlock.recover" type="checkbox" :disabled="waiting" /> Recover: give the CEO a new key</label>
          <template v-if="!unlock.recover">
            <input v-model="unlock.ceoName" type="text" autocomplete="off" placeholder="CEO's full name" aria-label="CEO's full name" :disabled="waiting" />
            <input v-model="unlock.ceoEmail" type="text" autocomplete="off" placeholder="CEO's email" aria-label="CEO's email" :disabled="waiting" />
            <input v-model="unlock.ceoShortName" type="text" autocomplete="off" placeholder="Short sign-in name (only if the email is over 32 characters)" aria-label="Short sign-in name" :disabled="waiting" />
          </template>
          <button class="primary" type="submit" :disabled="waiting || !unlock.adminUser || !unlock.adminPassword || (!unlock.recover && (!unlock.ceoName || !unlock.ceoEmail))">{{ waiting ? 'Unlocking…' : unlock.recover ? 'Give a new key' : 'Unlock' }}</button>
          <button class="link" type="button" @click="step = 'signin'">Back</button>
        </form>
        <div v-else-if="step === 'made'" class="form">
          <p class="lead">The CEO key, shown this once. Hand it to the CEO: they sign in with Google and type it once on each PC.</p>
          <code class="key">{{ madeKey }}</code>
          <button class="primary" type="button" @click="copyKey">{{ copied ? 'Copied' : 'Copy the key' }}</button>
          <button class="link" type="button" @click="doneWithKey">Done</button>
        </div>
        <form v-else-if="step === 'key'" class="form" @submit.prevent="useCeoKey">
          <p class="lead">This PC does not know your CEO key yet. Type it once; Windows keeps it for next time.</p>
          <input v-model="ceoKey" type="password" autocomplete="off" placeholder="CEO key (name#…)" aria-label="CEO key" :disabled="waiting" />
          <button class="primary" type="submit" :disabled="waiting || !ceoKey">{{ waiting ? 'Opening…' : 'Open' }}</button>
          <button class="link" type="button" @click="step = 'signin'">Back</button>
        </form>
        <form v-else class="form" @submit.prevent="changePassword">
          <p class="lead">Choose your own password before your rooms open.</p>
          <input v-model="chosen" type="password" autocomplete="new-password" placeholder="New password" aria-label="New password" :disabled="waiting" />
          <input v-model="again" type="password" autocomplete="new-password" placeholder="The same again" aria-label="The same password again" :disabled="waiting" />
          <p v-if="chosen && changeProblem" class="hint">{{ changeProblem }}</p>
          <button class="primary" type="submit" :disabled="waiting || !!changeProblem">{{ waiting ? 'Saving…' : 'Save and open' }}</button>
        </form>
        <p v-if="failed" class="problem" role="alert">{{ failed }}</p>
      </template>
      <template v-else>
      <p class="lead">Sign in with your Library card to open your rooms.</p>
      <button class="primary" :disabled="waiting" @click="signIn">{{ waiting ? 'Waiting for the browser…' : 'Sign in with Google' }}</button>
      <button v-if="waiting" class="link" @click="cancel">Cancel</button>
      <p class="hint">Castle opens the Library in your browser; sign in there with Google, then come back here.</p>
      <!-- the earlier reason waits while a new sign-in is under way -->
      <p v-if="props.problem && !waiting" class="problem" role="alert">{{ props.problem }}</p>
      <button v-if="props.problem && !waiting" class="link" @click="another">Use another account</button>
      <p v-if="failed" class="problem" role="alert">{{ failed }}</p>
      </template>
    </div>
  </div>
</template>

<style scoped>
.edition-gate {
  position: fixed;
  inset: 0;
  z-index: 1000;
  display: grid;
  place-items: center;
  background: var(--gate-ground, var(--bg, #111));
}
.card {
  width: min(420px, 90vw);
  padding: 32px 28px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: color-mix(in srgb, var(--panel, #1b1b1b) 92%, transparent);
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
}
.gem {
  margin: 0;
  font-size: 28px;
  color: var(--gate-accent, var(--accent));
}
h1 {
  margin: 0;
  font-size: 20px;
  letter-spacing: 0.04em;
  color: var(--text);
}
.lead {
  margin: 0;
  color: var(--text-dim);
}
.primary {
  padding: 8px 18px;
  border-radius: 999px;
  border: 1px solid var(--gate-accent, var(--accent));
  background: color-mix(in srgb, var(--gate-accent, var(--accent)) 24%, transparent);
  color: var(--text);
  font-size: 14px;
  cursor: pointer;
}
.primary:disabled {
  opacity: 0.6;
  cursor: default;
}
.link {
  border: none;
  background: none;
  color: var(--text-dim);
  text-decoration: underline;
  cursor: pointer;
  font-size: 12px;
}
.hint {
  margin: 0;
  font-size: 12px;
  color: var(--text-dim);
}
.problem {
  margin: 0;
  color: var(--warn);
  font-size: 13px;
}
.form {
  width: 100%;
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: 10px;
}
.form input {
  padding: 9px 12px;
  border-radius: 10px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--bg, #111) 70%, transparent);
  color: var(--text);
  font-size: 14px;
}
.form input:focus {
  outline: none;
  border-color: var(--gate-accent, var(--accent));
}
.form .primary {
  align-self: center;
}
.or {
  margin: 6px 0 0;
  font-size: 11px;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--text-dim);
}
.ghost {
  align-self: center;
  padding: 7px 16px;
  border-radius: 999px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--text);
  font-size: 13px;
  cursor: pointer;
}
.ghost:disabled {
  opacity: 0.6;
  cursor: default;
}
.quiet {
  opacity: 0.6;
  font-size: 11px;
}
.check {
  display: flex;
  gap: 8px;
  align-items: center;
  font-size: 13px;
  color: var(--text-dim);
}
.key {
  padding: 10px;
  border-radius: 10px;
  border: 1px dashed var(--gate-accent, var(--accent));
  word-break: break-all;
  font-size: 13px;
  color: var(--text);
  user-select: all;
}
</style>
