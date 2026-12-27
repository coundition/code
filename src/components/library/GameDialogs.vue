<script setup lang="ts">
import { useGameActions } from '../../composables/useGameActions'
import { useView } from '../../composables/useView'
import type { Game } from '../../types/game'
import AboutDialog from '../detail/AboutDialog.vue'
import ModalShell from '../ui/ModalShell.vue'
import InstallDialog from './InstallDialog.vue'

const { selected, dialog } = useView()
const { uninstall } = useGameActions()

function remove(game: Game) {
  dialog.value = null
  uninstall(game)
}
</script>

<template>
  <template v-if="selected">
    <InstallDialog v-if="dialog === 'install'" :game="selected" @close="dialog = null" />
    <AboutDialog v-if="dialog === 'about'" :key="selected.id" :game="selected" @close="dialog = null" />
    <ModalShell v-if="dialog === 'uninstall'" :title="`Uninstall ${selected.title}?`" @close="dialog = null">
      <p>This deletes the game files in {{ selected.installed?.folder }}. You can install it again from your library.</p>
      <template #footer>
        <button class="btn" @click="dialog = null">Cancel</button>
        <button class="btn danger" @click="remove(selected)">Uninstall</button>
      </template>
    </ModalShell>
  </template>
</template>
