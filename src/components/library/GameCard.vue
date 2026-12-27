<script setup lang="ts">
import { computed } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { hasUpdate } from '../../composables/useLibrary'
import { useSessions } from '../../composables/useSessions'
import { statusOf } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import StoreIcon from '../ui/StoreIcon.vue'
import Cover from './Cover.vue'

const props = defineProps<{ game: Game; selected: boolean }>()
const { downloads, leaving, waiting, percentOf } = useDownloads()
const { sessions } = useSessions()
const { stores, place, coverSize } = useView()

const mixed = computed(() => stores.value.length > 1 && place.value !== props.game.store)

const status = computed(() => {
  const download = downloads.value[props.game.id]
  if (download?.state === 'downloading' && !leaving.value[props.game.id]) return `${Math.floor(percentOf(props.game.id))}%`
  if (waiting.value.includes(props.game.id)) return 'Waiting'
  if (download || sessions.value[props.game.id]) return statusOf(props.game)
  if (hasUpdate(props.game)) return 'Update'
  return props.game.installed ? 'Installed' : null
})
</script>

<template>
  <button :aria-label="`${game.title}, ${storeNames[game.store]}, ${statusOf(game)}`" :aria-pressed="selected">
    <Cover :game="game" />
    <span v-tip.cut="game.title" class="title">{{ game.title }}</span>
    <span class="line">
      <span v-if="mixed" v-tip="coverSize === 'small' && storeNames[game.store]" class="store"><StoreIcon :store="game.store" :size="14" /> <template v-if="coverSize !== 'small'">{{ storeNames[game.store] }}</template></span>
      <span v-else-if="!downloads[game.id] || downloads[game.id].state === 'downloading'" class="maker">{{ game.developer }}</span>
      <span v-if="status" class="status" :class="{ live: game.installed }">{{ status }}</span>
    </span>
  </button>
</template>

<style scoped>
button {
  display: block;
  min-width: 0;
  padding: 8px;
  border-radius: 7px;
  text-align: left;
}

button:hover {
  background: var(--hover);
}

button:active {
  background: var(--press);
}

button[aria-pressed='true'] {
  background: var(--on);
}

.title {
  display: block;
  overflow: hidden;
  margin-top: 8px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.line {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  color: var(--dim);
  font-size: 12px;
  white-space: nowrap;
  min-height: 18px;
  line-height: 18px;
}

.store {
  display: flex;
  align-items: center;
  gap: 5px;
}

.maker {
  overflow: hidden;
  text-overflow: ellipsis;
}

.status {
  flex: none;
  margin-left: auto;
  font-variant-numeric: tabular-nums;
}

.live {
  color: var(--live);
}
</style>
