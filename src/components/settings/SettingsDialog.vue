<script setup lang="ts">
import { onMounted } from 'vue'
import { ArrowDownToLine, Gamepad2, Info, Keyboard, SlidersHorizontal } from '@lucide/vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import AboutSettings from './AboutSettings.vue'
import DownloadSettings from './DownloadSettings.vue'
import GeneralSettings from './GeneralSettings.vue'
import PlaySettings from './PlaySettings.vue'
import SettingsShell from './SettingsShell.vue'
import ShortcutSettings from './ShortcutSettings.vue'

const groups = [
  {
    pages: [
      { label: 'General', icon: SlidersHorizontal, page: GeneralSettings },
      { label: 'Playing', icon: Gamepad2, page: PlaySettings },
      { label: 'Downloads', icon: ArrowDownToLine, page: DownloadSettings },
      { label: 'Shortcuts', icon: Keyboard, page: ShortcutSettings },
      { label: 'About', icon: Info, page: AboutSettings },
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
