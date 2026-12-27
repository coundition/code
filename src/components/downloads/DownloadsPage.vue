<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownToLine } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useLibrary } from '../../composables/useLibrary'
import { useSessions } from '../../composables/useSessions'
import { statusOf } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import { bytes, day } from '../../lib/format'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import CancelDownload from '../game/CancelDownload.vue'
import GameButton from '../game/GameButton.vue'
import ActiveDownload from './ActiveDownload.vue'
import DiskMeter from './DiskMeter.vue'
import GameRow from './GameRow.vue'

const { downloads, waiting, finished, jobs, activeId, percentOf } = useDownloads()
const { find, installed } = useLibrary()
const { place } = useView()
const { sessions } = useSessions()

const gamesOf = (ids: string[]) => ids.map(find).filter((game): game is Game => !!game)
const inState = (state: string) => gamesOf(Object.keys(downloads.value).filter((id) => downloads.value[id].state === state))
const active = computed(() => find(activeId.value ?? ''))
const queued = computed(() => inState('queued'))
const paused = computed(() => inState('paused').filter((game) => !waiting.value.includes(game.id)))
const offline = computed(() => gamesOf(waiting.value))
const done = computed(() => gamesOf(finished.value).filter((game) => game.installed))
const bySize = computed(() => [...installed.value].sort((a, b) => b.installed!.size - a.installed!.size))

function progressNote({ id }: Game) {
  const job = jobs.value[id]
  return job?.size ? `${Math.floor(percentOf(id))}% done, ${bytes(job.size - job.done)} to go` : 'Not started yet'
}

const doneNote = (game: Game) => `${bytes(game.installed!.size)}, ${sessions.value[game.id] ? statusOf(game).toLowerCase() : 'ready to play'}`

function playedNote(game: Game) {
  if (sessions.value[game.id]) return statusOf(game)
  return game.played ? `Last played ${day(game.played.last)}` : 'Never played'
}

const groups = computed(() =>
  [
    { title: 'Up next', games: queued.value, note: (_: Game, index: number) => (index ? `Number ${index + 1} in line` : 'Starts after the current download') },
    { title: 'Waiting for internet', games: offline.value, note: progressNote },
    { title: 'Paused', games: paused.value, note: progressNote },
    { title: 'Finished', games: done.value, note: doneNote },
  ].filter((group) => group.games.length),
)
</script>

<template>
  <div class="page">
    <div class="column">
      <ActiveDownload v-if="active" :key="active.id" :game="active" />
      <div v-else-if="!queued.length && !paused.length && !offline.length" class="none">
        <ArrowDownToLine :size="20" />
        <div>
          <h2>Nothing is downloading</h2>
          <p>Pick a game and press Install. Its progress shows up here.</p>
        </div>
        <button class="btn" @click="place = 'all'">Browse games</button>
      </div>

      <section v-for="group in groups" :key="group.title">
        <h2>{{ group.title }}</h2>
        <GameRow v-for="(game, index) in group.games" :key="game.id" :game="game" :note="group.note(game, index)">
          <GameButton :game="game" />
          <CancelDownload v-if="downloads[game.id]" :game="game" />
        </GameRow>
      </section>
    </div>

    <section class="storage">
      <h2>Storage</h2>
      <DiskMeter />
      <GameRow v-for="game in bySize" :key="game.id" :game="game" :note="playedNote(game)" @contextmenu.prevent="openGameMenu(game, $event)">
        <b>{{ bytes(game.installed!.size) }}</b>
        <button class="btn" @click="openGameMenu(game, $event)">Manage</button>
      </GameRow>
    </section>
  </div>
</template>

<style scoped>
.page {
  display: grid;
  flex: 1;
  align-content: start;
  grid-template-columns: minmax(0, 1fr);
  gap: 28px;
  min-height: 0;
  overflow-y: scroll;
  padding: 4px 10px 28px 20px;
}

.column {
  display: grid;
  align-content: start;
  gap: 28px;
  min-width: 0;
}

@media (min-width: 1300px) {
  .page {
    grid-template-columns: minmax(0, 1fr) 400px;
    gap: 20px;
  }

  .storage {
    align-self: start;
    padding: 16px;
    border-radius: 8px;
    background: var(--side);
  }
}

h2 {
  margin-bottom: 6px;
}

.none {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 20px;
  border-radius: 8px;
  background: var(--side);
}

.none h2 {
  margin: 0;
}

.none div {
  flex: 1;
}

.none p,
.none svg {
  color: var(--dim);
}

b {
  margin-right: 8px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}
</style>
