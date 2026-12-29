<script setup lang="ts">
import { computed } from 'vue'
import { HardDrive, Star } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { hasUpdate, isOnDisk } from '../../composables/useLibrary'
import { usePersonal } from '../../composables/usePersonal'
import { useSessions } from '../../composables/useSessions'
import { statusOf } from '../../composables/useStatus'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import PressArea from '../ui/PressArea.vue'
import Cover from './Cover.vue'
import StoreNames from './StoreNames.vue'

const props = defineProps<{ game: Game; selected: boolean }>()
const { downloads, leaving, waiting, percentOf } = useDownloads()
const { sessions } = useSessions()
const { showing, isUnsupported } = useSupport()
const { stores, place } = useView()
const { isFavourite } = usePersonal()

const mixed = computed(() => stores.value.length > 1 && place.value !== props.game.store)

const status = computed(() => {
  const download = downloads.value[props.game.id]
  if (download?.state === 'downloading' && !leaving.value[props.game.id]) return `${Math.floor(percentOf(props.game.id))}%`
  if (waiting.value.includes(props.game.id)) return 'Waiting'
  if (download || sessions.value[props.game.id]) return statusOf(props.game)
  if (hasUpdate(props.game)) return 'Update'
  if (showing.value === 'mixed' && isUnsupported(props.game)) return 'Unsupported'
  return props.game.installed ? 'Installed' : null
})
</script>

<template>
  <PressArea class="card" :aria-label="`${game.title}, ${storeNames[game.store]}, ${statusOf(game)}${isFavourite(game) ? ', favourite' : ''}`" :aria-pressed="selected">
    <span class="picture">
      <Cover :game="game" />
      <span v-if="isOnDisk(game) && !downloads[game.id]" class="disk"><HardDrive :size="12" />On disk</span>
    </span>
    <span class="head">
      <span v-tip.cut="game.title" class="title">{{ game.title }}</span>
      <Star v-if="isFavourite(game)" class="star" :size="13" fill="currentColor" />
    </span>
    <span class="line">
      <StoreNames v-if="mixed" short :game="game" />
      <span v-if="!downloads[game.id] || downloads[game.id].state === 'downloading'" class="maker">{{ game.developer }}</span>
      <span v-if="status" class="status" :class="{ live: game.installed }">{{ status }}</span>
    </span>
  </PressArea>
</template>

<style scoped>
.picture {
  position: relative;
  display: block;
}

.disk {
  position: absolute;
  inset: auto 0 0;
  display: flex;
  align-items: center;
  gap: 5px;
  padding: 22px 8px 7px;
  border-radius: 0 0 var(--small) var(--small);
  background: linear-gradient(transparent, color-mix(in srgb, var(--bg) 88%, transparent));
  color: var(--fg);
  font-size: 11px;
}

.head {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-top: 8px;
}

.star {
  flex: none;
}

.title {
  overflow: hidden;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.line {
  display: flex;
  gap: 8px;
  color: var(--dim);
  font-size: 12px;
  white-space: nowrap;
  min-height: 18px;
  line-height: 18px;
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

.card {
  display: block;
  min-width: 0;
  padding: 8px;
  border-radius: var(--large);
}
</style>
