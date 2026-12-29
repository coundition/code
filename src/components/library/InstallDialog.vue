<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useDownloads } from '../../composables/useDownloads'
import { useInstallSizes } from '../../composables/useInstallSizes'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import type { Game, Leftovers } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import LoadingText from '../ui/LoadingText.vue'
import ModalShell from '../ui/ModalShell.vue'
import SwitchRow from '../ui/SwitchRow.vue'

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
  <ModalShell :title="`Install ${game.title}`" @close="emit('close')">
    <div class="row">
      <div>
        <small>Folder</small>
        <span>{{ folder }}</span>
      </div>
      <BaseButton @click="choose">Change</BaseButton>
    </div>

    <div v-if="here" class="row">
      <div>
        <small>Already downloaded</small>
        <span>{{ bytes(here.size) }}, the download picks up from there</span>
      </div>
      <BaseButton look="danger" :disabled="!!leaving[game.id]" @click="discard(game.id)">{{ leaving[game.id] ?? 'Delete files' }}</BaseButton>
    </div>

    <div v-else-if="there" class="row">
      <div>
        <small>Already in this folder</small>
        <span>{{ bytes(there.size) }}. Only files that are missing or different get downloaded.</span>
      </div>
    </div>

    <p v-if="problem" class="bad">{{ problem }}</p>
    <dl v-else>
      <dt>Download</dt>
      <dd><template v-if="size">{{ there && !here ? 'Up to ' : '' }}{{ bytes(size.download) }}</template><LoadingText v-else>Checking</LoadingText></dd>
      <dt>Needed on disk</dt>
      <dd><template v-if="size">{{ bytes(size.disk) }}</template><LoadingText v-else>Checking</LoadingText></dd>
      <dt>Free in this folder</dt>
      <dd :class="{ bad: tooSmall }">{{ free === null ? 'Unknown' : bytes(free) }}</dd>
    </dl>
    <SwitchRow v-model="shortcut" title="Add a shortcut" note="On your desktop and in the app menu" />
    <p v-if="tooSmall" class="bad">Not enough space here. Free some up or choose another folder.</p>

    <p v-if="!online" class="bad">You're offline. You can install this game once you're back online.</p>

    <template #footer>
      <BaseButton @click="emit('close')">Cancel</BaseButton>
      <BaseButton look="main" :disabled="!folder || tooSmall || !online || !!leaving[game.id]" @click="start">Install</BaseButton>
    </template>
  </ModalShell>
</template>

<style scoped>
.row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.row div {
  display: grid;
  min-width: 0;
}

.row span {
  overflow-wrap: anywhere;
}

small,
dt {
  color: var(--dim);
}

dl {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 8px;
  margin: 0;
  padding: 12px 14px;
  border-radius: var(--round);
  background: var(--raised);
}

dd {
  margin: 0;
  text-align: right;
  font-variant-numeric: tabular-nums;
}

.bad {
  color: var(--bad);
}
</style>
