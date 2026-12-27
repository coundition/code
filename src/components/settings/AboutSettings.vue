<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import tools from '../../../scripts/tools.json'
import LogoMark from '../ui/LogoMark.vue'
import SettingRow from './SettingRow.vue'

const version = ref('')
const uses: Record<string, string> = {
  legendary: 'Signs in to Epic Games, downloads games, and starts them.',
  gogdl: 'Signs in to GOG and downloads games.',
  'umu-run': 'Runs Windows games with Proton outside Steam.',
}

onMounted(async () => (version.value = await getVersion()))
</script>

<template>
  <section>
    <h2>Coundition</h2>
    <div class="card">
      <SettingRow title="Coundition" :note="`Version ${version}`">
        <template #icon><LogoMark class="mark" /></template>
      </SettingRow>
    </div>
  </section>
  <section>
    <h2>Built on</h2>
    <div class="card">
      <SettingRow v-for="tool in tools" :key="tool.name" :title="tool.name" :note="uses[tool.name]">
        <b>{{ tool.version }}</b>
      </SettingRow>
    </div>
  </section>
</template>

<style scoped>
.mark {
  width: 24px;
}
</style>
