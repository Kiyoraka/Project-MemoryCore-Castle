<script setup>
// What stands between the member and GitHub, one step at a time: its program, an account, the sign-in (the
// same one the backup uses). Nothing shows once they are signed in, but their name.
import { computed, onMounted, ref } from 'vue'
import { backupSignIn, openUrl } from '../../api/castle.js'
import { doorOf } from './reports.js'
import { readAccount, store } from './store.js'

const door = computed(() => doorOf(store.account))
const problem = ref('')
async function signIn() {
  problem.value = ''
  try {
    await backupSignIn()
  } catch (reason) {
    problem.value = String(reason)
  }
}
onMounted(() => {
  if (!store.account?.name) readAccount()
})
</script>

<template>
  <p v-if="!store.account" class="quiet door-line">Looking for your GitHub name…</p>
  <p v-else-if="store.account.name" class="quiet door-line">It goes out under your GitHub name, <strong>{{ store.account.name }}</strong>.</p>
  <section v-else class="door" aria-label="Sign in to GitHub">
    <p><strong>Reports go to GitHub under your own name,</strong> so we can answer you there. What you write is kept here until then.</p>
    <div class="row">
      <template v-if="door === 'program'">
        <button type="button" class="primary" @click="openUrl('https://cli.github.com/')">Get GitHub's program</button>
      </template>
      <template v-else>
        <button type="button" class="primary" @click="signIn">Sign in to GitHub</button>
        <button type="button" @click="openUrl('https://github.com/signup')">Make an account</button>
      </template>
      <button type="button" @click="readAccount">Check again</button>
    </div>
    <p v-if="problem || (door === 'signin' && store.account.why)" class="quiet">{{ problem || store.account.why }}</p>
  </section>
</template>

<style scoped>
.door-line {
  margin: 0;
}
.door {
  padding: 14px 16px;
  border: 1px solid var(--line);
  border-radius: 12px;
}
.door p {
  margin: 0;
}
.row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin: 12px 0 8px;
}
</style>
