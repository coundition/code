<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import LogoMark from '../ui/LogoMark.vue'
import SettingsSection from './SettingsSection.vue'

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
  <SettingsSection title="About">
    <div class="app"><LogoMark /> Coundition {{ version }}</div>
    <p>{{ system }}</p>
    <div class="actions">
      <button class="btn" @click="openPage(true)">Report a problem</button>
      <button class="btn" :disabled="!system" @click="copy">Copy system details</button>
      <button class="btn" @click="openPage(false)">View on GitHub</button>
    </div>
  </SettingsSection>
</template>

<style scoped>
.app,
.actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.app {
  gap: 10px;
  min-height: 32px;
}

svg {
  width: 26px;
}

p {
  color: var(--dim);
}
</style>
