<script setup lang="ts">
import { computed } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { useLibrary } from '../../composables/useLibrary'
import { useNetwork } from '../../composables/useNetwork'
import { useSessions } from '../../composables/useSessions'
import { statusOf } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import { bytes, day } from '../../lib/format'
import type { Game } from '../../types/game'
import CancelDownload from '../game/CancelDownload.vue'
import GameButton from '../game/GameButton.vue'
import BaseButton from '../ui/BaseButton.vue'
import ActiveDownload from './ActiveDownload.vue'
import DiskMeter from './DiskMeter.vue'
import GameRow from './GameRow.vue'

const { downloads, waiting, finished, jobs, activeId, percentOf } = useDownloads()
const { find, installed, updates } = useLibrary()
const { update, removing } = useGameActions()
const { online } = useNetwork()
const { place } = useView()
const { sessions } = useSessions()

const gamesOf = (ids: string[]) => ids.map(find).filter((game): game is Game => !!game)
const inState = (state: string) => gamesOf(Object.keys(downloads.value).filter((id) => downloads.value[id].state === state))
const active = computed(() => find(activeId.value ?? ''))
const queued = computed(() => inState('queued'))
const paused = computed(() => inState('paused').filter((game) => !waiting.value.includes(game.id)))
const offline = computed(() => gamesOf(waiting.value))
const done = computed(() => gamesOf(finished.value).filter((game) => game.installed))
const outdated = computed(() => updates.value.filter((game) => !downloads.value[game.id]))
const canUpdate = (game: Game) => online.value && !sessions.value[game.id] && !removing.value.includes(game.id)
const ready = computed(() => outdated.value.filter(canUpdate))
const bySize = computed(() => [...installed.value].sort((a, b) => b.installed!.size - a.installed!.size))

function progressNote({ id }: Game) {
  const job = jobs.value[id]
  return job?.size ? `${Math.floor(percentOf(id))}% done, ${bytes(job.size - job.done)} to go` : 'Not started yet'
}

const doneNote = (game: Game) => `${bytes(game.installed!.size)}, ${sessions.value[game.id] ? statusOf(game).toLowerCase() : 'ready to play'}`

function playedNote(game: Game) {
  if (sessions.value[game.id]) return statusOf(game)
  return game.played ? `Last played ${day(game.played.last).replace(/^[TY]/, (letter) => letter.toLowerCase())}` : 'Never played'
}

const groups = computed(() =>
  [
    { title: 'Up next', games: queued.value, note: (_: Game, index: number) => (index ? `Number ${index + 1} in line` : 'Starts after the current download') },
    { title: 'Waiting for internet', games: offline.value, note: progressNote },
    { title: 'Paused', games: paused.value, note: progressNote },
    { title: 'Finished', games: done.value, note: doneNote },
  ].filter((group) => group.games.length),
)
const idle = computed(() => !active.value && !groups.value.length && !outdated.value.length)
</script>

<template>
  <div class="page" :class="{ idle }">
    <div class="column">
      <ActiveDownload v-if="active" :key="active.id" :game="active" />
      <div v-else-if="!queued.length && !paused.length && !offline.length && !outdated.length" class="none">
        <p>{{ installed.length ? 'Nothing is downloading, and your games are up to date.' : 'Nothing is downloading.' }}</p>
        <BaseButton @click="place = 'all'">Browse games</BaseButton>
      </div>

      <section v-if="outdated.length">
        <header>
          <h2>Updates</h2>
          <BaseButton v-if="outdated.length > 1" :disabled="!ready.length" @click="ready.forEach(update)">Update all</BaseButton>
        </header>
        <GameRow v-for="game in outdated" :key="game.id" :game="game" :note="playedNote(game)">
          <BaseButton look="main" :aria-label="`Update ${game.title}`" :disabled="!canUpdate(game)" @click="update(game)">Update</BaseButton>
        </GameRow>
      </section>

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
      <GameRow v-for="game in bySize" :key="game.id" :game="game" :note="playedNote(game)">
        <b>{{ bytes(game.installed!.size) }}</b>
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
  gap: 24px;
  min-height: 0;
  overflow-y: scroll;
  padding: 4px 10px 28px 20px;
}

.column {
  display: grid;
  align-content: start;
  gap: 24px;
  min-width: 0;
}

@media (min-width: 1300px) {
  .page:not(.idle) {
    grid-template-columns: minmax(0, 1fr) 400px;
    gap: 24px;
  }

  .page:not(.idle) .storage {
    align-self: start;
    padding: 16px;
    border-radius: var(--large);
    background: var(--side);
  }
}

header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 4px;
}

header h2 {
  margin: 0;
}

h2 {
  margin-bottom: 6px;
}

.none {
  display: grid;
  justify-items: start;
  gap: 12px;
}

b {
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.none p {
  color: var(--dim);
}
</style>
