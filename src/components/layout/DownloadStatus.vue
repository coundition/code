<script setup lang="ts">
import { computed } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useLibrary } from '../../composables/useLibrary'
import { statusOf, waitingFor } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import { bytes } from '../../lib/format'
import GameButton from '../game/GameButton.vue'
import Cover from '../library/Cover.vue'

const { downloads, waiting: offline, activeId, percentOf } = useDownloads()
const { find } = useLibrary()
const { place } = useView()

const game = computed(() => find(activeId.value ?? Object.keys(downloads.value)[0] ?? ''))
const download = computed(() => (game.value ? downloads.value[game.value.id] : undefined))
const paused = computed(() => download.value?.state === 'paused')
const waiting = computed(() => (game.value ? waitingFor(game.value) : null))
const line = computed(() => {
  if (!game.value) return ''
  if (offline.value.includes(game.value.id)) return 'No internet'
  if (waiting.value || download.value?.state !== 'downloading') return statusOf(game.value)
  return `${bytes(download.value.bytes_per_second)}/s`
})
</script>

<template>
  <div v-if="game && download && place !== 'downloads'" class="status">
    <button class="open" :aria-label="`Show downloads, ${game.title}`" @click="place = 'downloads'">
      <Cover small :game="game" />
      <span class="text">
        <span v-tip.cut="game.title" class="title">{{ game.title }}</span>
        <span class="line"><span>{{ line }}</span><span v-if="percentOf(game.id)">{{ Math.floor(percentOf(game.id)) }}%</span></span>
      </span>
    </button>
    <GameButton bare class="toggle" :game="game" />
    <span :key="game.id" class="bar"><i :class="{ paused }" :style="{ width: `${percentOf(game.id)}%` }" /></span>
  </div>
</template>

<style scoped>
.status {
  position: relative;
  display: flex;
  align-items: center;
  overflow: hidden;
  padding: 4px 6px 7px 4px;
  border-radius: var(--round);
  background: var(--raised);
}

button {
  padding: 0;
  border-radius: var(--small);
}

button:enabled:hover {
  background: var(--hover);
}

button:enabled:active {
  background: var(--press);
}

.open {
  display: flex;
  flex: 1;
  align-items: center;
  gap: 8px;
  min-width: 0;
  padding: 4px;
  text-align: left;
}

.open :deep(.cover) {
  width: 27px;
}

.text {
  flex: 1;
  min-width: 0;
}

.title {
  display: block;
  overflow: hidden;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.line {
  display: flex;
  justify-content: space-between;
  color: var(--dim);
  font-size: 12px;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.toggle {
  display: grid;
  flex: none;
  place-items: center;
  width: 26px;
  height: 26px;
  margin-left: 2px;
}

.bar {
  position: absolute;
  right: 0;
  bottom: 0;
  left: 0;
  height: 3px;
  background: var(--on);
}

i {
  display: block;
  height: 100%;
  background: var(--load);
}

.paused {
  background: var(--dim);
}
</style>
