<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Bug, CodeXml, ScrollText } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { useUpdater } from '../../composables/useUpdater'
import { backend } from '../../lib/backend'
import BaseButton from '../ui/BaseButton.vue'
import LoaderMark from '../ui/LoaderMark.vue'
import LogoMark from '../ui/LogoMark.vue'
import SettingRow from '../ui/SettingRow.vue'
import TileButton from '../ui/TileButton.vue'
import SettingGroup from './SettingGroup.vue'

const { say, fail } = useNotice()
const { online } = useNetwork()
const { version, kind, phase, offer, percent, checked, open, check } = useUpdater()
const system = ref('')

const status = computed(() => {
  if (!kind.value) return "You built this copy yourself, so it doesn't update on its own."
  if (phase.value === 'downloading') return `Downloading ${offer.value!.version}, ${Math.floor(percent.value)}%`
  if (phase.value === 'failed') return `Couldn't download ${offer.value!.version}.`
  if (phase.value === 'ready' || phase.value === 'installing') return `${offer.value!.version} is ready to install.`
  if (!checked.value) return undefined
  return `Up to date. Last checked at ${checked.value.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })}.`
})
const waiting = computed(() => !['idle', 'checking'].includes(phase.value))

const openPage = (page: 'home' | 'issue' | 'changelog') => backend.openProjectPage(page).catch(fail)

async function copy() {
  try {
    await navigator.clipboard.writeText(`Coundition ${version.value}\n${system.value}`)
    say('Copied. Paste it into your report.')
  } catch {
    fail("Couldn't copy the system details.")
  }
}

onMounted(() => backend.systemDetails().then((found) => (system.value = found)).catch(fail))
</script>

<template>
  <div class="app">
    <LogoMark />
    <SettingRow :title="`Coundition ${version}`" :note="status">
      <BaseButton v-if="waiting" look="main" @click="open = true">Show update</BaseButton>
      <BaseButton v-else-if="kind" :disabled="phase === 'checking' || !online" @click="check(true)">
        <LoaderMark v-if="phase === 'checking'" :size="14" />{{ phase === 'checking' ? 'Checking' : 'Check for updates' }}
      </BaseButton>
    </SettingRow>
  </div>
  <SettingGroup tiles>
    <TileButton :icon="ScrollText" label="Changelog" note="What changed in each version" @click="openPage('changelog')" />
    <TileButton :icon="Bug" label="Report a problem" note="Something not working?" @click="openPage('issue')" />
    <TileButton :icon="CodeXml" label="GitHub" note="The source of Coundition" @click="openPage('home')" />
  </SettingGroup>
  <SettingGroup>
    <SettingRow title="Your system" :note="system"><BaseButton :disabled="!system" @click="copy">Copy</BaseButton></SettingRow>
  </SettingGroup>
</template>

<style scoped>
.app {
  display: flex;
  align-items: center;
  gap: 16px;
}

.app > svg {
  flex: none;
  width: 48px;
}

.app > :last-child {
  flex: 1;
}
</style>
