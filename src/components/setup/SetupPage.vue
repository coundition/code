<script setup lang="ts">
import { computed } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { useSettings } from '../../composables/useSettings'
import { useSetup, type Step } from '../../composables/useSetup'
import { useView } from '../../composables/useView'
import { connectable } from '../../lib/stores'
import SignIn from '../connectors/SignIn.vue'
import StoreRow from '../connectors/StoreRow.vue'
import BaseButton from '../ui/BaseButton.vue'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import LogoMark from '../ui/LogoMark.vue'
import SetupPreview from './SetupPreview.vue'

const { accounts, connected } = useAccounts()
const { settings, chooseFolder } = useSettings()
const { step, move, finish } = useSetup()
const { layout } = useView()

const texts: Record<Step, { title: string; note: string; next: string }> = {
  welcome: { title: 'Welcome to Coundition', note: 'Choose a folder and a look, then add your stores.', next: 'Start' },
  folder: { title: 'Where should your games go?', note: 'You can change this later in Settings.', next: 'Next' },
  look: { title: 'How should your library look?', note: 'Covers show the art, a list fits more games.', next: 'Next' },
  stores: { title: 'Add your stores', note: 'Sign in and your games show up here.', next: 'Open library' },
}
const text = computed(() => texts[step.value])
const layouts = [
  { value: 'covers' as const, label: 'Covers' },
  { value: 'table' as const, label: 'List' },
]
</script>

<template>
  <div class="setup">
    <section>
      <LogoMark class="logo" />
      <div class="step">
        <h1>{{ text.title }}</h1>
        <p>{{ text.note }}</p>
        <div v-if="step === 'folder'" class="folder">
          <span>{{ settings!.install_folder }}</span>
          <BaseButton @click="chooseFolder">Change</BaseButton>
        </div>
        <ChoiceGroup v-else-if="step === 'look'" v-model="layout" class="look" label="Library look" :choices="layouts" />
        <div v-else-if="step === 'stores'" class="stores">
          <StoreRow v-for="store in connectable" :key="store" :store="store" :note="accounts[store] && `Signed in as ${accounts[store]}`">
            <SignIn v-if="!accounts[store]" :store="store" />
          </StoreRow>
        </div>
      </div>
      <footer>
        <BaseButton v-if="step !== 'welcome'" @click="move(-1)">Back</BaseButton>
        <BaseButton look="main" :disabled="step === 'stores' && !connected.length" @click="step === 'stores' ? finish() : move(1)">{{ text.next }}</BaseButton>
      </footer>
    </section>
    <SetupPreview />
  </div>
</template>

<style scoped>
.setup {
  display: grid;
  flex: 1;
  grid-template-columns: 420px minmax(0, 1fr);
  gap: 48px;
  min-height: 0;
  padding-left: 32px;
}

section {
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.logo {
  flex: none;
  align-self: flex-start;
  width: 50px;
  margin-top: 48px;
}

.step {
  flex: 1;
  overflow-y: auto;
  padding-top: 8vh;
}

h1 {
  font-size: 24px;
  font-weight: 500;
}

p {
  margin: 4px 0 24px;
  color: var(--dim);
  font-size: 15px;
}

.folder {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 8px 8px 8px 12px;
  border-radius: var(--round);
  background: var(--side);
  overflow-wrap: anywhere;
}

.folder span {
  min-width: 0;
}

.look {
  width: fit-content;
}

.stores {
  display: grid;
  gap: 12px;
}

footer {
  display: flex;
  gap: 8px;
  padding: 24px 0 48px;
}

@media (min-width: 1100px) {
  .setup {
    gap: 96px;
    padding-left: 64px;
  }
}
</style>
