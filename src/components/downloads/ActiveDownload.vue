<script setup lang="ts">
import { computed } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useView } from '../../composables/useView'
import { bytes, sized, timeLeft } from '../../lib/format'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import CancelDownload from '../game/CancelDownload.vue'
import GameButton from '../game/GameButton.vue'
import ProgressBar from '../ui/ProgressBar.vue'
import TextButton from '../ui/TextButton.vue'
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
const checking = computed(() => downloads.value[props.game.id]?.state === 'checking')
const stalled = computed(() => {
  const last = samples.value.slice(-4)
  return last.length === 4 && last.every((sample) => !sample.network && !sample.disk)
})
const job = computed(() => jobs.value[props.game.id])
const art = computed(() => props.game.hero ?? props.game.cover)
const stats = computed<[string, string][]>(() => {
  if (!progress.value) return []
  const { bytes_per_second, disk_per_second, parts_done, parts } = progress.value
  const list: [string, string][] = [
    ['Download', `${bytes(bytes_per_second)}/s`],
    ['Peak', `${bytes(Math.max(...samples.value.map((sample) => sample.network)))}/s`],
    ['Disk write', `${bytes(disk_per_second)}/s`],
  ]
  if (parts) list.push([props.game.store === 'gog' ? 'Files done' : 'Parts done', `${parts_done.toLocaleString('en')} of ${parts.toLocaleString('en')}`])
  return list
})
</script>

<template>
  <article @contextmenu.prevent="openGameMenu(game, $event)">
    <div class="top">
      <img v-if="art" :src="sized(art, 640)" alt="" draggable="false" />
      <div class="job">
        <header>
          <div class="about">
            <TextButton v-tip.cut="game.title" class="name" @click="showGame(game)">{{ game.title }}</TextButton>
            <p v-if="stalled && progress">No data coming in. Still trying.</p>
            <p v-else-if="checking">Checking the files that are already there</p>
            <p v-else-if="progress">{{ game.installed ? 'Updating' : 'Downloading' }}{{ progress.server ? ` from ${serverName(progress.server)}` : '' }}</p>
          </div>
          <GameButton :game="game" />
          <CancelDownload :game="game" />
        </header>
        <div class="numbers">
          <strong>{{ Math.floor(percentOf(game.id)) }}%</strong>
          <span v-if="job?.size && !checking">{{ bytes(job.done) }} of {{ bytes(job.size) }}</span>
          <span v-if="progress && !stalled" class="left">{{ timeLeft(progress.eta_seconds) }}</span>
        </div>
        <ProgressBar :percent="percentOf(game.id)" />
      </div>
    </div>

    <div v-if="progress" class="speed">
      <SpeedChart :samples="samples" />
      <dl>
        <div v-for="[label, value] in stats" :key="label">
          <dt>{{ label }}</dt>
          <dd>{{ value }}</dd>
        </div>
      </dl>
    </div>
  </article>
</template>

<style scoped>
article {
  display: grid;
  gap: 24px;
  padding: 16px;
  border-radius: var(--large);
  background: var(--side);
}

.top {
  display: flex;
  gap: 16px;
}

.job {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
}

header {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  margin-bottom: auto;
}

img {
  flex: none;
  width: clamp(200px, 24vw, 320px);
  aspect-ratio: 16 / 9;
  border-radius: var(--round);
  object-fit: cover;
}

.about {
  flex: 1;
  min-width: 0;
}

p,
.numbers span,
dt {
  color: var(--dim);
}

.numbers {
  display: flex;
  align-items: baseline;
  gap: 12px;
  font-variant-numeric: tabular-nums;
}

.numbers strong {
  font-size: 15px;
  font-weight: 600;
}

.left {
  margin-left: auto;
}

.speed {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 200px;
  gap: 24px;
}

dl {
  display: grid;
  align-content: space-between;
  height: 104px;
  margin: 0;
}

dl div {
  display: flex;
  justify-content: space-between;
  gap: 8px;
}

dd {
  margin: 0;
  font-weight: 600;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.name {
  font-size: 17px;
  font-weight: 600;
}
</style>
