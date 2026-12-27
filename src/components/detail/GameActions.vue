<script setup lang="ts">
import { computed } from 'vue'
import { Ellipsis, RefreshCw } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { hasUpdate } from '../../composables/useLibrary'
import { useSessions } from '../../composables/useSessions'
import { launcherOf } from '../../composables/useStatus'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import CancelDownload from '../game/CancelDownload.vue'
import GameButton from '../game/GameButton.vue'

const props = defineProps<{ game: Game }>()
const { downloads } = useDownloads()
const { sessions } = useSessions()
const { update } = useGameActions()

const session = computed(() => sessions.value[props.game.id])
const download = computed(() => downloads.value[props.game.id])
</script>

<template>
  <div class="actions">
    <span v-if="game.needs_launcher && !game.installed" class="note">Installs through {{ launcherOf(game) }}, so Coundition can't download it.</span>
    <GameButton v-else class="big" progress :game="game" />
    <CancelDownload v-if="download" :game="game" />
    <template v-else-if="game.installed && !session">
      <button v-if="hasUpdate(game)" class="btn" @click="update(game)"><RefreshCw :size="14" /> Update</button>
      <button class="btn icon" aria-label="More actions" aria-haspopup="menu" @click="openGameMenu(game, $event)"><Ellipsis :size="16" /></button>
    </template>
    <span v-if="session === 'preparing'" class="note">Setting up Proton. The first start can take a few minutes.</span>
  </div>
</template>

<style scoped>
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.big {
  flex: 1;
}

.note {
  flex-basis: 100%;
  color: var(--dim);
}
</style>
