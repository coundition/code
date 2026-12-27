<script setup lang="ts">
import { computed } from 'vue'
import { CircleArrowUp, Ellipsis } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { hasUpdate } from '../../composables/useLibrary'
import { useNetwork } from '../../composables/useNetwork'
import { useSessions } from '../../composables/useSessions'
import { launcherOf } from '../../composables/useStatus'
import { useSupport } from '../../composables/useSupport'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import CancelDownload from '../game/CancelDownload.vue'
import GameButton from '../game/GameButton.vue'
import BaseButton from '../ui/BaseButton.vue'
import IconButton from '../ui/IconButton.vue'

const props = defineProps<{ game: Game; plain?: boolean }>()
const { downloads } = useDownloads()
const { sessions } = useSessions()
const { update } = useGameActions()
const { canInstall } = useSupport()
const { online } = useNetwork()

const session = computed(() => sessions.value[props.game.id])
const download = computed(() => downloads.value[props.game.id])
</script>

<template>
  <div class="actions">
    <GameButton v-if="game.installed || download || canInstall(game)" class="big" progress :game="game" />
    <CancelDownload v-if="download" :game="game" />
    <BaseButton v-else-if="hasUpdate(game) && !session" :icon="CircleArrowUp" :disabled="!online" @click="update(game)">Update</BaseButton>
    <IconButton v-if="game.installed && !plain" look="filled" label="More actions" :icon="Ellipsis" aria-haspopup="menu" @click="openGameMenu(game, $event)" />
    <span v-if="game.linux === 'blocked'" class="note">Its anti-cheat blocks Linux, so you can't play it here.</span>
    <span v-else-if="game.needs_launcher && !game.installed" class="note">Installs through {{ launcherOf(game) }}, so Coundition can't download it.</span>
    <span v-else-if="game.linux === 'unsupported'" class="note">It may not run on Linux, but you can try.</span>
    <span v-if="!online && !game.installed && canInstall(game)" class="note">{{ download ? 'The download picks up from here once you\'re back online.' : 'You\'re offline. You can install this game once you\'re back online.' }}</span>
    <span v-if="game.linux === 'offline_only'" class="note">Online mode doesn't work on Linux.</span>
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
