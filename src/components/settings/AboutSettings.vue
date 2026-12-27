<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import LogoMark from '../ui/LogoMark.vue'
import SettingRow from './SettingRow.vue'

const version = ref('')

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
</template>

<style scoped>
.mark {
  width: 24px;
}
</style>
