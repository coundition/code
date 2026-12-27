<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import BaseButton from '../ui/BaseButton.vue'
import LogoMark from '../ui/LogoMark.vue'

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
  <div class="app"><LogoMark /> Coundition {{ version }}</div>
  <p>{{ system }}</p>
  <div class="actions">
    <BaseButton @click="openPage(true)">Report a problem</BaseButton>
    <BaseButton :disabled="!system" @click="copy">Copy system details</BaseButton>
    <BaseButton @click="openPage(false)">View on GitHub</BaseButton>
  </div>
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
  gap: 8px;
  min-height: 32px;
}

svg {
  width: 26px;
}

p {
  color: var(--dim);
}
</style>
