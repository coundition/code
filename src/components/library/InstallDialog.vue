<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useDownloads } from '../../composables/useDownloads'
import { useInstallSizes } from '../../composables/useInstallSizes'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import type { Game } from '../../types/game'
import LoadingText from '../ui/LoadingText.vue'
import ModalShell from '../ui/ModalShell.vue'
import ToggleSwitch from '../ui/ToggleSwitch.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()

const { install } = useDownloads()
const { sizes, check } = useInstallSizes()
const { fail } = useNotice()
const { online } = useNetwork()
const folder = ref('')
const free = ref<number | null>(null)
const size = computed(() => sizes.value[props.game.id])
const shortcut = ref(localStorage.getItem('shortcut') !== 'false')
const problem = ref<string | null>(null)
const tooSmall = computed(() => !!size.value && free.value !== null && size.value.disk > free.value)

async function useFolder(path: string) {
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

onMounted(() => {
  backend.settings().then((settings) => useFolder(settings.install_folder)).catch(fail)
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
      <button class="btn" @click="choose">Change</button>
    </div>

    <p v-if="problem" class="bad">{{ problem }}</p>
    <dl v-else>
      <dt>Download</dt>
      <dd><template v-if="size">{{ bytes(size.download) }}</template><LoadingText v-else>Checking</LoadingText></dd>
      <dt>Needed on disk</dt>
      <dd><template v-if="size">{{ bytes(size.disk) }}</template><LoadingText v-else>Checking</LoadingText></dd>
      <dt>Free in this folder</dt>
      <dd :class="{ bad: tooSmall }">{{ free === null ? 'Unknown' : bytes(free) }}</dd>
    </dl>
    <div class="row">
      <div>
        <span>Add a shortcut</span>
        <small>On your desktop and in the app menu</small>
      </div>
      <ToggleSwitch v-model="shortcut" label="Add a shortcut" />
    </div>
    <p v-if="tooSmall" class="bad">Not enough space here. Free some up or choose another folder.</p>

    <p v-if="!online" class="bad">You're offline. You can install this game once you're back online.</p>

    <template #footer>
      <button class="btn" @click="emit('close')">Cancel</button>
      <button class="btn main" :disabled="!folder || tooSmall || !online" @click="start">Install</button>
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
  border-radius: 5px;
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
