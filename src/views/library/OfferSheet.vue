<script setup>
// The offer sheet (MY TECH, Stage 4): a ruler offers one of their own technologies - the price in US
// dollars (his share is added on top for the buyer), paid by money, points or either, for everyone or
// rulers only, a few words, one to three pictures - and sends it for Kiyo's review. The first paid
// offer asks once for the seller's own Stripe (the Marketplace's way). Sending waits for the
// Portfolio's shelf: until it opens, nothing is sent and the item stays private.
import { computed, onMounted, ref } from 'vue'
import { choosePicture, memberStatus, shopConnect, techOffer } from '../../api/castle.js'
import { AUDIENCE, PAID_BY, buyerPays, emptyOffer, offerProblem, priceCents } from '../../components/offer.js'

const props = defineProps({ item: { type: Object, required: true } })
const emit = defineEmits(['close', 'sent'])

const offer = ref(emptyOffer(props.item))
const connected = ref(true)
const note = ref('')
const sending = ref(false)
const problem = computed(() => offerProblem(offer.value))
const pays = computed(() => buyerPays(priceCents(offer.value.priceUsd)))
const needsStripe = computed(() => offer.value.paidBy !== 'points' && !connected.value)

onMounted(async () => {
  const me = await memberStatus().catch(() => null)
  connected.value = !!me?.marketplace?.connected
})

async function addPicture() {
  if (offer.value.pictures.length >= 3) return
  const path = await choosePicture('Choose a picture of it').catch(() => null)
  if (path && !offer.value.pictures.includes(path)) offer.value.pictures = [...offer.value.pictures, path]
}
function dropPicture(p) {
  offer.value.pictures = offer.value.pictures.filter((x) => x !== p)
}
async function connect() {
  note.value = ''
  await shopConnect().catch((e) => (note.value = String(e?.message ?? e)))
}
async function send() {
  if (problem.value || needsStripe.value) return
  sending.value = true
  note.value = ''
  try {
    const answer = await techOffer(offer.value)
    note.value = answer?.status === 'approved' ? 'Sent and approved. Switch it on in My tech to put it on sale.' : 'Sent for review. Once Kiyo approves it, switch it on in My tech to put it on sale.'
    emit('sent')
  } catch (e) {
    note.value = String(e?.message ?? e)
  } finally {
    sending.value = false
  }
}
const dollars = (cents) => (cents === null ? '' : `$${(cents / 100).toFixed(2)}`)
</script>

<template>
  <section class="offer" aria-label="Offer">
    <header>
      <h4>Offer {{ item.title }}</h4>
      <button class="link" @click="emit('close')">Close</button>
    </header>
    <label class="row">
      <span>Paid by</span>
      <span class="choices">
        <button v-for="p in PAID_BY" :key="p.value" :class="{ on: offer.paidBy === p.value }" @click="offer.paidBy = p.value">{{ p.label }}</button>
      </span>
    </label>
    <label class="row">
      <span>Price (US dollars)</span>
      <input v-model="offer.priceUsd" inputmode="decimal" placeholder="2.00" aria-label="Price in US dollars" />
      <span v-if="offer.paidBy === 'points' && priceCents(offer.priceUsd) !== null" class="dim">Paid in points: {{ (priceCents(offer.priceUsd)).toLocaleString('en-US') }} points, landing on your card.</span>
      <span v-else-if="pays !== null" class="dim">The buyer pays {{ dollars(pays) }} (Kiyo's 10 percent on top); you receive {{ dollars(priceCents(offer.priceUsd)) }}, less Stripe's fee.</span>
    </label>
    <label class="row">
      <span>For</span>
      <span class="choices">
        <button v-for="a in AUDIENCE" :key="a.value" :class="{ on: offer.audience === a.value }" @click="offer.audience = a.value">{{ a.label }}</button>
      </span>
    </label>
    <label class="row column">
      <span>What it does</span>
      <textarea v-model="offer.words" rows="3" maxlength="400" aria-label="What it does" />
    </label>
    <div class="row">
      <span>Pictures</span>
      <span class="pics">
        <button v-for="p in offer.pictures" :key="p" class="pic" :title="`${p} - click to take it off`" @click="dropPicture(p)">{{ p.split(/[\\/]/).pop() }} ×</button>
        <button v-if="offer.pictures.length < 3" @click="addPicture">Add a picture</button>
      </span>
    </div>
    <p v-if="needsStripe" class="dim">A paid offer needs your own Stripe account once. <button class="link" @click="connect">Connect Stripe</button></p>
    <p v-else-if="problem" class="dim">{{ problem }}</p>
    <div class="actions">
      <button class="research small" :disabled="!!problem || needsStripe || sending" @click="send">{{ sending ? 'Sending…' : 'Send for review' }}</button>
    </div>
    <p v-if="note" class="dim" role="status">{{ note }}</p>
  </section>
</template>

<style scoped>
.offer {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px;
  border: 1px solid var(--trace-lit, #f2c14e);
  border-radius: 12px;
  background: rgba(4, 17, 13, 0.95);
}
header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
h4 {
  margin: 0;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}
.row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}
.row.column {
  flex-direction: column;
  align-items: stretch;
}
.row > span:first-child {
  min-width: 140px;
  color: var(--text-dim);
  font-size: 13px;
}
input,
textarea {
  padding: 6px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
}
.choices,
.pics {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.choices button,
.pics button {
  padding: 4px 12px;
  border: 1px solid var(--line);
  border-radius: 99px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
.choices button.on {
  border-color: var(--ready, #36c8ff);
  background: color-mix(in srgb, var(--ready, #36c8ff) 22%, transparent);
}
.dim {
  margin: 0;
  color: var(--text-dim);
  font-size: 12px;
}
.link {
  border: 0;
  background: none;
  color: var(--accent);
  font: inherit;
  text-decoration: underline;
  cursor: pointer;
}
.actions {
  display: flex;
  justify-content: flex-end;
}
</style>
