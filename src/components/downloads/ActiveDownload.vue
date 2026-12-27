<script setup lang="ts">
import { computed } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useView } from '../../composables/useView'
import { bytes, sized, timeLeft } from '../../lib/format'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import CancelDownload from '../game/CancelDownload.vue'
import GameButton from '../game/GameButton.vue'
import LoadingText from '../ui/LoadingText.vue'
import SpeedChart from './SpeedChart.vue'

const props = defineProps<{ game: Game }>()
const { downloads, jobs, samples, percentOf } = useDownloads()
const { showGame } = useView()

const networks = { fastly: 'Fastly', akamai: 'Akamai', cloudfront: 'CloudFront', cloudflare: 'Cloudflare' }
const serverName = (host: string) => Object.entries(networks).find(([key]) => host.includes(key))?.[1] ?? host

const progress = computed(() => {
  const download = downloads.value[props.game.id]
  return download?.state === 'downloading' ? download : null
})
const stalled = computed(() => {
  const last = samples.value.slice(-4)
  return last.length === 4 && last.every((sample) => !sample.network && !sample.disk)
})
const job = computed(() => jobs.value[props.game.id])
const art = computed(() => props.game.hero ?? props.game.cover)
</script>

<template>
  <article @contextmenu.prevent="openGameMenu(game, $event)">
    <header>
      <img v-if="art" :src="sized(art, 480)" alt="" draggable="false" />
      <div class="about">
        <button v-tip.cut="game.title" class="name" @click="showGame(game)">{{ game.title }}</button>
        <p v-if="!progress"><LoadingText>Getting ready</LoadingText></p>
        <p v-else-if="stalled">No data coming in. Still trying.</p>
        <p v-else>Downloading{{ progress.server ? ` from ${serverName(progress.server)}` : '' }}</p>
      </div>
      <GameButton :game="game" />
      <CancelDownload :game="game" />
    </header>

    <div class="numbers">
      <strong>{{ Math.floor(percentOf(game.id)) }}%</strong>
      <span v-if="job?.size">{{ bytes(job.done) }} of {{ bytes(job.size) }}</span>
      <span v-if="progress && !stalled" class="left">{{ bytes(progress.bytes_per_second) }}/s, {{ timeLeft(progress.eta_seconds) }}</span>
    </div>
    <div class="bar"><i :style="{ width: `${percentOf(game.id)}%` }" /></div>

    <SpeedChart v-if="progress" :samples="samples" />
  </article>
</template>

<style scoped>
article {
  display: grid;
  gap: 16px;
  padding: 16px;
  border-radius: var(--large);
  background: var(--side);
}

header {
  display: flex;
  align-items: center;
  gap: 8px;
}

img {
  width: 128px;
  aspect-ratio: 16 / 9;
  margin-right: 8px;
  border-radius: var(--round);
  object-fit: cover;
}

.about {
  flex: 1;
  min-width: 0;
}

.name {
  display: block;
  overflow: hidden;
  max-width: 100%;
  padding: 0;
  font-size: 17px;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.name:hover {
  text-decoration: underline;
}

.name:active,
p,
.numbers span {
  color: var(--dim);
}

.numbers {
  display: flex;
  align-items: baseline;
  gap: 12px;
  margin-bottom: -8px;
  font-variant-numeric: tabular-nums;
}

.numbers strong {
  font-size: 15px;
  font-weight: 600;
}

.left {
  margin-left: auto;
}

.bar {
  overflow: hidden;
  height: 6px;
  margin-bottom: 8px;
  border-radius: var(--small);
  background: var(--raised);
}

.bar i {
  display: block;
  height: 100%;
  border-radius: var(--small);
  background: var(--load);
}
</style>
