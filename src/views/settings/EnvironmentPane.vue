<script setup>
// Settings > Data > Environment: this computer's environment variables, yours and the machine's,
// as the system keeps them. Names only, until you press Show on one; Hide forgets it again, and
// leaving the page forgets them all. Reading only.
import { computed, onMounted, ref } from 'vue'
import SettingGroup from '../../components/settings/SettingGroup.vue'
import { envLists, envValue } from '../../api/castle.js'
import { filterNames, listSeparator, shownLines } from './environment.js'

const lists = ref(null)
const problem = ref('')
const query = ref('')
// "user:Path" -> the value, only while shown
const shown = ref({})

async function load() {
  problem.value = ''
  shown.value = {}
  try {
    lists.value = await envLists()
  } catch (reason) {
    problem.value = String(reason)
  }
}
onMounted(load)

const separator = computed(() => listSeparator(String(lists.value?.userSource ?? '').startsWith('HKEY_')))
const scopes = computed(() => [
  { id: 'user', title: 'Yours', source: lists.value?.userSource ?? '', names: filterNames(lists.value?.user ?? [], query.value) },
  { id: 'system', title: 'This computer', source: lists.value?.systemSource ?? '', names: filterNames(lists.value?.system ?? [], query.value) },
])

async function toggle(scope, name) {
  const key = `${scope}:${name}`
  if (key in shown.value) {
    const { [key]: _gone, ...rest } = shown.value
    shown.value = rest
    return
  }
  try {
    shown.value = { ...shown.value, [key]: await envValue(scope, name) }
  } catch (reason) {
    problem.value = String(reason)
  }
}
</script>

<template>
  <template v-if="lists && !lists.supported">
    <SettingGroup id="environment" title="Where variables live" free>
      <p class="env-note">A Mac keeps no single list of variables to show here. Where they come from:</p>
      <ul class="env-note">
        <li>Terminal and the programs it starts: your shell's start file, <code>~/.zprofile</code> (or <code>~/.zshrc</code>).</li>
        <li>Apps opened from the Dock or Finder: <code>launchctl setenv NAME value</code> (until you sign out); <code>launchctl getenv NAME</code> reads one.</li>
        <li>Extra folders on everyone's PATH: the files in <code>/etc/paths.d</code>.</li>
      </ul>
    </SettingGroup>
  </template>

  <template v-else>
    <div class="env-tools">
      <input v-model="query" type="search" aria-label="Find a variable" placeholder="Find a variable" autocomplete="off" />
      <button @click="load">Check again</button>
    </div>
    <p v-if="problem" class="warn">{{ problem }}</p>
    <SettingGroup v-for="scope in scopes" :id="`environment-${scope.id}`" :key="scope.id" :title="scope.title" free>
      <p class="env-source">Kept in <code>{{ scope.source }}</code></p>
      <p v-if="lists && !scope.names.length" class="env-note">{{ query.trim() ? 'No variable with that in its name.' : 'None.' }}</p>
      <ul class="env-list">
        <li v-for="name in scope.names" :key="name">
          <div class="env-row">
            <code class="env-name">{{ name }}</code>
            <span v-if="!(`${scope.id}:${name}` in shown)" class="env-masked" aria-hidden="true">••••••</span>
            <button :aria-label="`${`${scope.id}:${name}` in shown ? 'Hide' : 'Show'} ${name}`" @click="toggle(scope.id, name)">{{ `${scope.id}:${name}` in shown ? 'Hide' : 'Show' }}</button>
          </div>
          <div v-if="`${scope.id}:${name}` in shown" class="env-value">
            <code v-for="(line, i) in shownLines(name, shown[`${scope.id}:${name}`], separator)" :key="i">{{ line || ' ' }}</code>
          </div>
        </li>
      </ul>
    </SettingGroup>
  </template>
</template>

<style scoped src="./settings-page.css"></style>
<style scoped>
.env-tools {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
}
.env-tools input {
  flex: 1;
  min-width: 180px;
}
.env-list {
  list-style: none;
  margin: 0;
  padding: 0;
}
.env-list > li {
  padding: 6px 0;
  border-top: 1px solid var(--line);
}
.env-list > li:first-child {
  border-top: none;
}
.env-row {
  display: flex;
  align-items: center;
  gap: 10px;
}
.env-name {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
.env-masked {
  opacity: 0.6;
  letter-spacing: 1px;
}
.env-value {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin-top: 6px;
  padding: 6px 8px;
  border-radius: 6px;
  background: rgba(0, 0, 0, 0.2);
}
.env-value code {
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}
.env-source {
  margin: 0 0 8px;
  font-size: 0.85em;
  opacity: 0.75;
  overflow-wrap: anywhere;
}
.env-note {
  margin: 0 0 8px;
  opacity: 0.85;
}
</style>
