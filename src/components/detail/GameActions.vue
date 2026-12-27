<script setup lang="ts">
import { computed } from 'vue'
import { CircleArrowUp, Ellipsis } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { hasUpdate } from '../../composables/useLibrary'
import { useNetwork } from '../../composables/useNetwork'
import { useSessions } from '../../composables/useSessions'
import { launcherOf } from '../../composables/useStatus'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import CancelDownload from '../game/CancelDownload.vue'
import GameButton from '../game/GameButton.vue'

const props = defineProps<{ game: Game; plain?: boolean }>()
const { downloads } = useDownloads()
const { sessions } = useSessions()
const { update } = useGameActions()
const { online } = useNetwork()

const session = computed(() => sessions.value[props.game.id])
const download = computed(() => downloads.value[props.game.id])
</script>

<template>
  <div class="actions">
    <span v-if="game.needs_launcher && !game.installed" class="note">Installs through {{ launcherOf(game) }}, so Coundition can't download it.</span>
    <GameButton v-else class="big" progress :game="game" />
    <CancelDownload v-if="download" :game="game" />
    <button v-else-if="hasUpdate(game) && !session" class="btn" :disabled="!online" @click="update(game)"><CircleArrowUp :size="14" /> Update</button>
    <button v-if="game.installed && !plain" v-tip class="btn icon" aria-label="More actions" aria-haspopup="menu" @click="openGameMenu(game, $event)"><Ellipsis :size="16" /></button>
    <span v-if="!online && !game.installed && !game.needs_launcher" class="note">{{ download ? 'The download picks up from here once you\'re back online.' : 'You\'re offline. You can install this game once you\'re back online.' }}</span>
    <span v-if="session === 'preparing'" class="note">Setting up Proton. The first start can take a few minutes.</span>
  </div>
</template>

<style scoped>
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.big {
  flex: 1;
}

.note {
  flex-basis: 100%;
  color: var(--dim);
}
</style>
