<script setup lang="ts">
import { onMounted } from 'vue'
import { ArrowDownToLine, Gamepad2, HardDrive, Info, Keyboard, Library, SlidersHorizontal } from '@lucide/vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import AboutSettings from './AboutSettings.vue'
import DownloadSettings from './DownloadSettings.vue'
import GeneralSettings from './GeneralSettings.vue'
import LibrarySettings from './LibrarySettings.vue'
import PlaySettings from './PlaySettings.vue'
import SettingsShell from './SettingsShell.vue'
import ShortcutSettings from './ShortcutSettings.vue'
import StorageSettings from './StorageSettings.vue'

const groups = [
  {
    title: 'Coundition',
    pages: [
      { label: 'General', icon: SlidersHorizontal, page: GeneralSettings },
      { label: 'Library', icon: Library, page: LibrarySettings },
      { label: 'Shortcuts', icon: Keyboard, page: ShortcutSettings },
      { label: 'About', icon: Info, page: AboutSettings },
    ],
  },
  {
    title: 'Games',
    pages: [
      { label: 'Downloads', icon: ArrowDownToLine, page: DownloadSettings },
      { label: 'Storage', icon: HardDrive, page: StorageSettings },
      { label: 'Playing', icon: Gamepad2, page: PlaySettings },
    ],
  },
]

const { settings, open, load } = useSettings()
const { fail } = useNotice()

onMounted(() => load().catch(fail))
</script>

<template>
  <SettingsShell title="Settings" :groups="groups" :ready="!!settings" @close="open = false" />
</template>
