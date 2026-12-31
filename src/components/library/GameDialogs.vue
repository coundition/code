<script setup lang="ts">
import { useCopies } from '../../composables/useCopies'
import { useGameActions } from '../../composables/useGameActions'
import { useSaves } from '../../composables/useSaves'
import { useStopDownload } from '../../composables/useStopDownload'
import { useView } from '../../composables/useView'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import AboutDialog from '../detail/AboutDialog.vue'
import DlcDialog from '../detail/DlcDialog.vue'
import GameSettings from '../gamesettings/GameSettings.vue'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'
import ChooseCopy from './ChooseCopy.vue'
import CollectionDialogs from './CollectionDialogs.vue'
import InstallDialog from './InstallDialog.vue'
import RockstarDialog from './RockstarDialog.vue'
import SaveConflict from './SaveConflict.vue'
import StopDownload from './StopDownload.vue'

const { selected, starting, dialog } = useView()
const { copiesOf } = useCopies()
const { uninstall } = useGameActions()
const { conflict } = useSaves()
const { asked, closeStop } = useStopDownload()

function remove(game: Game) {
  dialog.value = null
  uninstall(game)
}
</script>

<template>
  <CollectionDialogs />
  <SaveConflict v-if="conflict" :key="conflict.game.id" v-bind="conflict" />
  <StopDownload v-if="asked" :key="asked.id" :game="asked" @close="closeStop" />
  <template v-if="starting">
    <InstallDialog v-if="dialog === 'install'" :game="starting" @close="dialog = null" />
    <ChooseCopy v-if="dialog === 'choose'" :game="starting" @close="dialog = null" />
  </template>
  <template v-if="selected">
    <GameSettings v-if="dialog === 'settings'" :game="selected" @close="dialog = null" />
    <AboutDialog v-if="dialog === 'about'" :key="selected.id" :game="selected" @close="dialog = null" />
    <DlcDialog v-if="dialog === 'dlc'" :key="selected.id" :game="selected" @close="dialog = null" />
    <RockstarDialog v-if="dialog === 'rockstar'" :game="selected" @close="dialog = null" />
    <ModalShell v-if="dialog === 'uninstall'" :title="`Uninstall ${selected.title}?`" @close="dialog = null">
      <p>This deletes {{ copiesOf(selected).length > 1 ? `the ${storeNames[selected.store]} copy` : 'the game files' }} in {{ selected.installed?.folder }}. You can install it again from your library.</p>
      <template #footer>
        <BaseButton @click="dialog = null">Cancel</BaseButton>
        <BaseButton look="danger" @click="remove(selected)">Uninstall</BaseButton>
      </template>
    </ModalShell>
  </template>
</template>
