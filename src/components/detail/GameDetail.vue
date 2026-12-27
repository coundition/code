<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { PanelRightClose } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useInstallSizes } from '../../composables/useInstallSizes'
import { statusOf } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import { bytes, day, playTime, sized } from '../../lib/format'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import WindowControls from '../layout/WindowControls.vue'
import StoreIcon from '../ui/StoreIcon.vue'
import GameActions from './GameActions.vue'

const props = defineProps<{ game: Game }>()
const { select } = useView()
const { downloads } = useDownloads()
const { sizes, check } = useInstallSizes()
const CHECK_DELAY = 400
const broken = ref(false)
const unknown = ref(false)
const size = computed(() => sizes.value[props.game.id])
const installable = computed(() => !props.game.installed && !props.game.needs_launcher)
const idle = computed(() => installable.value && !downloads.value[props.game.id])
const art = computed(() => (broken.value ? null : (props.game.hero ?? props.game.cover)))
const about = computed(() => (props.game.description === props.game.title ? null : props.game.description))
const facts = computed(() => {
  const { installed, played, developer } = props.game
  const list: [string, string][] = [['Status', statusOf(props.game)]]
  if (installable.value && (size.value || idle.value)) {
    const missing = unknown.value ? 'Unknown' : 'Checking'
    list.push(['Download', size.value ? bytes(size.value.download) : missing], ['Disk space', size.value ? bytes(size.value.disk) : missing])
  }
  if (played) list.push(['Last played', day(played.last)], ['Play time', playTime(played.seconds)])
  if (installed) list.push(['Size', bytes(installed.size)], ['Version', installed.version])
  if (developer) list.push(['Developer', developer])
  return list
})

watch(() => props.game.id, () => (broken.value = false))
watch(
  [() => props.game.id, idle],
  ([id, wanted], _, onCleanup) => {
    unknown.value = false
    if (!wanted) return
    let current = true
    const timer = setTimeout(() => check(id).catch(() => (unknown.value ||= current)), CHECK_DELAY)
    onCleanup(() => {
      current = false
      clearTimeout(timer)
    })
  },
  { immediate: true },
)
</script>

<template>
  <aside :aria-label="game.title">
    <header data-tauri-drag-region>
      <button aria-label="Close details" @click="select(null)"><PanelRightClose :size="16" /></button>
      <WindowControls />
    </header>
    <div class="art">
      <img v-if="art" :key="art" :src="sized(art, 640)" alt="" draggable="false" @error="broken = true" />
    </div>
    <div class="body">
      <div>
        <h2>{{ game.title }}</h2>
        <span class="store"><StoreIcon :store="game.store" :size="13" /> {{ storeNames[game.store] }}</span>
      </div>
      <GameActions :game="game" />
      <dl>
        <template v-for="[label, value] in facts" :key="label">
          <dt>{{ label }}</dt>
          <dd :title="value">{{ value }}</dd>
        </template>
      </dl>
      <p v-if="about">{{ about }}</p>
    </div>
  </aside>
</template>

<style scoped>
aside {
  flex: none;
  overflow-y: auto;
  width: 316px;
  background: var(--side);
}

header {
  position: sticky;
  top: 0;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 52px;
  padding: 0 10px;
  background: var(--side);
}

header > button {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border-radius: 5px;
  color: var(--dim);
}

header > button:hover {
  background: var(--on);
  color: var(--fg);
}

header > button:active {
  background: var(--press);
}

.art {
  overflow: hidden;
  aspect-ratio: 16 / 9;
  margin: 0 16px;
  border-radius: 6px;
  background: var(--raised);
}

img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.store {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 4px;
  color: var(--dim);
}

.body {
  display: grid;
  gap: 14px;
  padding: 16px;
}

dl {
  display: grid;
  grid-template-columns: 84px 1fr;
  gap: 6px 12px;
  margin: 2px 0;
}

dt,
p {
  color: var(--dim);
}

dd {
  overflow: hidden;
  margin: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

p {
  overflow-wrap: anywhere;
  padding-top: 14px;
  border-top: 1px solid var(--line);
  line-height: 1.5;
}

@media (max-width: 1000px) {
  aside {
    width: 264px;
  }
}
</style>
