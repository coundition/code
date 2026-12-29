<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useDownloads } from '../../composables/useDownloads'
import { useInstallSizes } from '../../composables/useInstallSizes'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import { bytes, sized } from '../../lib/format'
import type { Game, Leftovers } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import LoadingText from '../ui/LoadingText.vue'
import ModalShell from '../ui/ModalShell.vue'
import ToggleSwitch from '../ui/ToggleSwitch.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()

const { install, discard, leaving } = useDownloads()
const { sizes, check } = useInstallSizes()
const { fail } = useNotice()
const { online } = useNetwork()
const folder = ref('')
const free = ref<number | null>(null)
const size = computed(() => sizes.value[props.game.id])
const shortcut = ref(localStorage.getItem('shortcut') !== 'false')
const problem = ref<string | null>(null)
const found = ref<Leftovers | null>(null)
const there = ref<Leftovers | null>(null)
const here = computed(() => (found.value?.place === folder.value ? found.value : null))
const tooSmall = computed(() => !!size.value && free.value !== null && size.value.disk - ((here.value ?? there.value)?.size ?? 0) > free.value)

async function useFolder(path: string) {
  there.value = await backend.alreadyThere(props.game.id, path)
  path = there.value?.place ?? path
  folder.value = path
  free.value = (await backend.diskSpace(path))?.free ?? null
}

async function choose() {
  const picked = await open({ directory: true, defaultPath: folder.value })
  if (picked) await useFolder(picked)
}

function start() {
  localStorage.setItem('shortcut', String(shortcut.value))
  install(props.game.id, folder.value, shortcut.value)
  emit('close')
}

async function look() {
  found.value = await backend.leftovers(props.game.id)
  await useFolder(found.value?.place ?? (await backend.settings()).install_folder)
}

watch(() => leaving.value[props.game.id], (now) => now || look().catch(fail))
onMounted(() => {
  look().catch(fail)
  check(props.game.id).catch((error) => (problem.value = String(error)))
})
</script>

<template>
  <ModalShell class="install" :class="{ bare: !game.cover }" :title="`Install ${game.title}`" @close="emit('close')">
    <template #header><img v-if="game.cover" :src="sized(game.cover, 360)" alt="" draggable="false" /></template>
    <div class="body">
      <h2>Install {{ game.title }}</h2>
      <p v-if="problem" class="bad">{{ problem }}</p>
      <div v-else>
        <strong v-if="size">{{ there && !here ? 'Up to ' : '' }}{{ bytes(size.download) }} download</strong>
        <LoadingText v-else>Checking the size</LoadingText>
        <p v-if="size">Needs {{ bytes(size.disk) }} on disk</p>
      </div>

      <div class="row">
        <div>
          <span>{{ folder }}</span>
          <p v-if="free !== null" :class="{ bad: tooSmall }">{{ bytes(free) }} free</p>
        </div>
        <BaseButton @click="choose">Change</BaseButton>
      </div>

      <div v-if="here" class="row">
        <p>{{ bytes(here.size) }} already downloaded, the download picks up from there</p>
        <BaseButton look="danger" :disabled="!!leaving[game.id]" @click="discard(game.id)">{{ leaving[game.id] ?? 'Delete files' }}</BaseButton>
      </div>
      <p v-else-if="there">{{ bytes(there.size) }} already in this folder. Only files that are missing or different get downloaded.</p>

      <div class="row shortcut"><ToggleSwitch v-model="shortcut" label="Add a shortcut" />Shortcut on the desktop and in the app menu</div>
      <p v-if="tooSmall" class="bad">Not enough space here. Free some up or choose another folder.</p>
      <p v-if="!online" class="bad">You're offline. You can install this game once you're back online.</p>
    </div>

    <template #footer>
      <BaseButton @click="emit('close')">Cancel</BaseButton>
      <BaseButton look="main" :disabled="!folder || tooSmall || !online || !!leaving[game.id]" @click="start">Install</BaseButton>
    </template>
  </ModalShell>
</template>

<style scoped>
.install {
  overflow: hidden;
  width: 580px;
  padding-left: 240px;
}

.install.bare {
  width: 380px;
  padding-left: 20px;
}

img {
  position: absolute;
  inset: 0 auto 0 0;
  width: 220px;
  height: 100%;
  object-fit: cover;
}

.body {
  display: grid;
  align-content: start;
  gap: 16px;
  min-height: 210px;
}

h2,
strong {
  font-size: 17px;
}

h2 {
  overflow-wrap: anywhere;
}

strong {
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.row {
  justify-content: space-between;
  gap: 16px;
}

.row > div {
  min-width: 0;
  overflow-wrap: anywhere;
}

.row.shortcut {
  justify-content: flex-start;
  gap: 12px;
}

p {
  color: var(--dim);
}

p.bad {
  color: var(--bad);
}
</style>
