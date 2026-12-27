<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import LogoMark from '../ui/LogoMark.vue'
import SettingRow from './SettingRow.vue'

const { say, fail } = useNotice()
const version = ref('')
const system = ref('')

const openPage = (newIssue: boolean) => backend.openProjectPage(newIssue).catch(fail)

async function copy() {
  try {
    await navigator.clipboard.writeText(`Coundition ${version.value}\n${system.value}`)
    say('Copied. Paste it into your report.')
  } catch {
    fail("Couldn't copy the system details.")
  }
}

onMounted(async () => {
  try {
    ;[version.value, system.value] = await Promise.all([getVersion(), backend.systemDetails()])
  } catch (error) {
    fail(error)
  }
})
</script>

<template>
  <section>
    <h2>Coundition</h2>
    <div class="card">
      <SettingRow title="Coundition" :note="`Version ${version}`">
        <template #icon><LogoMark class="mark" /></template>
        <button class="btn" @click="openPage(false)">View on GitHub</button>
      </SettingRow>
    </div>
  </section>
  <section>
    <h2>Help</h2>
    <div class="card">
      <SettingRow title="Report a problem" note="Tell us which game it was and what happened. You need a GitHub account.">
        <button class="btn" @click="openPage(true)">Report</button>
      </SettingRow>
      <SettingRow title="Your system" :note="system">
        <button class="btn" :disabled="!system" @click="copy">Copy</button>
      </SettingRow>
    </div>
  </section>
</template>

<style scoped>
.mark {
  width: 24px;
}
</style>
