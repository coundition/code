<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import GameDetail from './components/detail/GameDetail.vue'
import DownloadsPage from './components/downloads/DownloadsPage.vue'
import ConnectorsPage from './components/connectors/ConnectorsPage.vue'
import BrandName from './components/layout/BrandName.vue'
import InfoBar from './components/layout/InfoBar.vue'
import MenuPopup from './components/layout/MenuPopup.vue'
import OfflineBadge from './components/layout/OfflineBadge.vue'
import QuitDialog from './components/layout/QuitDialog.vue'
import SideBar from './components/layout/SideBar.vue'
import TipPopup from './components/layout/TipPopup.vue'
import TopBar from './components/layout/TopBar.vue'
import WindowControls from './components/layout/WindowControls.vue'
import GameDialogs from './components/library/GameDialogs.vue'
import LibraryPage from './components/library/LibraryPage.vue'
import ShopBar from './components/shop/ShopBar.vue'
import StoreBar from './components/shop/StoreBar.vue'
import ShopPage from './components/shop/ShopPage.vue'
import SettingsDialog from './components/settings/SettingsDialog.vue'
import SetupPage from './components/setup/SetupPage.vue'
import UpdateDialog from './components/updates/UpdateDialog.vue'
import { useAccounts } from './composables/useAccounts'
import { useAutoUpdate } from './composables/useAutoUpdate'
import { useDownloads } from './composables/useDownloads'
import { useLaunch } from './composables/useLaunch'
import { useNetwork } from './composables/useNetwork'
import { useNotice } from './composables/useNotice'
import { usePersonal } from './composables/usePersonal'
import { usePlace } from './composables/usePlace'
import { useQuit } from './composables/useQuit'
import { useSessions } from './composables/useSessions'
import { useSettings } from './composables/useSettings'
import { useSetup } from './composables/useSetup'
import { useShop } from './composables/useShop'
import { useTray } from './composables/useTray'
import { useUpdater } from './composables/useUpdater'
import { useView } from './composables/useView'
import { onShortcut } from './lib/shortcuts'

const { ready, start } = useAccounts()
const { running: settingUp } = useSetup()
const { shop, current } = usePlace()
const { place, scope, isList, selected, dialog } = useView()
const { settings, open: settingsOpen, load } = useSettings()
const { fail } = useNotice()

function keepInputMenu(event: MouseEvent) {
  if (!(event.target instanceof HTMLInputElement)) event.preventDefault()
}

const stops: (() => void)[] = []
onUnmounted(() => stops.forEach((stop) => stop()))

onMounted(async () => {
  addEventListener('keydown', onShortcut)
  useNetwork().start()
  try {
    await Promise.all([load(), usePersonal().load()])
    scope.value = settings.value!.start_page
    stops.push(...(await Promise.all([useDownloads().start(), useSessions().start(), useQuit().start(), useTray().start(), useShop().start()])))
    stops.push(await useLaunch().start())
    await start()
    stops.push(useAutoUpdate().start())
    stops.push(await useUpdater().start())
  } catch (error) {
    fail(error)
  }
})
</script>

<template>
  <div class="app" @contextmenu="keepInputMenu">
    <template v-if="!settingUp">
      <SideBar />
      <main>
        <StoreBar v-if="current" :store="current" />
        <ShopBar v-if="shop" />
        <TopBar v-else />
        <ShopPage v-if="shop" />
        <DownloadsPage v-else-if="place === 'downloads'" />
        <ConnectorsPage v-else-if="place === 'connectors'" />
        <LibraryPage v-else :key="place" />
      </main>
      <GameDetail v-if="selected && isList" :game="selected" />
    </template>
    <main v-else>
      <header class="bare" data-tauri-drag-region><BrandName class="brand" /><OfflineBadge /><WindowControls /></header>
      <SetupPage v-if="ready" />
    </main>
    <SettingsDialog v-if="settingsOpen" />
    <InfoBar v-if="!settingsOpen && dialog !== 'settings'" :class="{ corner: settingUp }" />
    <GameDialogs />
    <QuitDialog />
    <UpdateDialog />
    <MenuPopup v-if="!settingsOpen && dialog !== 'settings'" />
    <TipPopup />
  </div>
</template>

<style scoped>
.app {
  display: flex;
  height: 100%;
}

.app > main {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.app > .corner {
  right: 16px;
  left: auto;
}

.bare .brand {
  margin-right: auto;
}

.bare {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
  height: 52px;
  padding: 0 10px;
}
</style>
