<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import type { Usage } from '../../types/game'
import SettingRow from './SettingRow.vue'

const { say, fail } = useNotice()
const usage = ref<Usage | null>(null)

const measure = () => backend.storageUsage().then((found) => (usage.value = found)).catch(fail)

async function deleteLogs() {
  try {
    await backend.deleteLogs()
    say('Logs deleted')
    await measure()
  } catch (error) {
    fail(error)
  }
}

onMounted(measure)
</script>

<template>
  <section>
    <h2>App data</h2>
    <div class="card">
      <SettingRow title="Proton data" note="The Windows files each game runs in, and the libraries GOG games share. Some games keep their saves here too.">
        <b>{{ usage ? bytes(usage.prefixes) : '' }}</b>
      </SettingRow>
      <SettingRow title="Library data" note="Your game list, sign-in, and install records.">
        <b>{{ usage ? bytes(usage.library) : '' }}</b>
      </SettingRow>
      <SettingRow title="Logs" note="What Proton and the last download of each game reported.">
        <b>{{ usage ? bytes(usage.logs) : '' }}</b>
        <button class="btn" :disabled="!usage?.logs" @click="deleteLogs">Delete logs</button>
      </SettingRow>
      <SettingRow title="Data folder" note="Everything above, in one place.">
        <button class="btn" @click="backend.openDataFolder().catch(fail)">Open folder</button>
      </SettingRow>
    </div>
  </section>
</template>
