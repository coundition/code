<script setup lang="ts">
import { ref, watch } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { useSettings } from '../../composables/useSettings'
import { useSetup } from '../../composables/useSetup'
import { useView } from '../../composables/useView'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import { connectable } from '../../lib/stores'
import type { Disk } from '../../types/game'
import SignIn from '../connectors/SignIn.vue'
import StoreBanner from '../connectors/StoreBanner.vue'
import StoreCovers from '../connectors/StoreCovers.vue'
import BaseButton from '../ui/BaseButton.vue'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SettingRow from '../ui/SettingRow.vue'

const { accounts, connected } = useAccounts()
const { settings, chooseFolder } = useSettings()
const { finish } = useSetup()
const { layout } = useView()
const disk = ref<Disk | null>(null)

const layouts = [
  { value: 'covers' as const, label: 'Covers' },
  { value: 'table' as const, label: 'List' },
]

watch(
  () => settings.value!.install_folder,
  async (folder) => (disk.value = await backend.diskSpace(folder).catch(() => null)),
  { immediate: true },
)
</script>

<template>
  <div class="setup">
    <h1>Add your stores</h1>
    <div class="stores">
      <StoreBanner v-for="store in connectable" :key="store" :store="store" :notes="accounts[store] ? [`Signed in as ${accounts[store]}`] : []">
        <StoreCovers v-if="accounts[store]" still :store="store" />
        <SignIn v-else :store="store" />
      </StoreBanner>
    </div>
    <div class="choices">
      <SettingRow title="Install games in">
        <span class="folder">{{ settings!.install_folder }}</span>
        <BaseButton @click="chooseFolder">Change</BaseButton>
        <span v-if="disk" class="free">{{ bytes(disk.free) }} free</span>
      </SettingRow>
      <SettingRow title="Show games as"><ChoiceGroup v-model="layout" label="Library look" :choices="layouts" /></SettingRow>
    </div>
    <BaseButton look="main" :disabled="!connected.length" @click="finish">Open library</BaseButton>
  </div>
</template>

<style scoped>
.setup {
  display: grid;
  flex: 1;
  grid-template-columns: minmax(0, 1fr);
  align-content: safe center;
  justify-items: start;
  gap: 24px;
  overflow-y: auto;
  min-height: 0;
  padding: 0 clamp(24px, 8vw, 160px) 52px;
}

h1 {
  font-size: 24px;
  font-weight: 500;
}

.stores {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 8px;
  width: 100%;
}

.choices {
  display: grid;
  gap: 12px;
  width: 100%;
}

.folder {
  min-width: 0;
  overflow-wrap: anywhere;
}

.free {
  flex: none;
  color: var(--dim);
}
</style>
