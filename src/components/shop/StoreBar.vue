<script setup lang="ts">
import { computed } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { usePlace, type Place } from '../../composables/usePlace'
import { useShop } from '../../composables/useShop'
import { useView } from '../../composables/useView'
import { shopRows } from '../../lib/shops'
import { storeNames } from '../../lib/stores'
import type { Connectable } from '../../types/game'
import WindowControls from '../layout/WindowControls.vue'
import PressArea from '../ui/PressArea.vue'
import StoreIcon from '../ui/StoreIcon.vue'

const props = defineProps<{ store: Connectable }>()
const { accounts } = useAccounts()
const { place } = usePlace()
const { openHome } = useShop()
const { open, stores, isList, selected } = useView()

const tabs = computed(() => [
  ...shopRows[props.store].map(({ id, label }) => ({ place: `${props.store}:${id}` as Place, label, count: 0 })),
  { place: props.store as Place, label: 'Library', count: stores.value.find(({ id }) => id === props.store)?.count },
])
const account = computed<Place>(() => `${props.store}:account`)

function go(next: Place) {
  if (place.value === next) openHome()
  else open(next)
}
</script>

<template>
  <header :style="{ background: `var(--${store})` }" data-tauri-drag-region>
    <StoreIcon :store="store" :size="24" />
    <strong>{{ storeNames[store] }}</strong>
    <nav :aria-label="storeNames[store]">
      <PressArea v-for="tab in tabs" :key="tab.place" class="tab" :aria-current="place === tab.place ? 'page' : undefined" @click="go(tab.place)">
        {{ tab.label }}<small v-if="tab.count">{{ tab.count }}</small>
      </PressArea>
    </nav>
    <PressArea class="tab account" :aria-current="place === account ? 'page' : undefined" @click="go(account)">
      <span v-tip.cut="accounts[store]">{{ accounts[store] ?? 'Account' }}</span>
    </PressArea>
    <WindowControls v-if="!selected || !isList" />
  </header>
</template>

<style scoped>
header {
  display: flex;
  flex: none;
  align-items: center;
  height: 52px;
  padding: 0 12px 0 20px;
  container-type: inline-size;
}

header > svg,
strong {
  pointer-events: none;
}

strong {
  margin: 0 20px 0 10px;
  font-size: 17px;
  font-weight: 600;
  white-space: nowrap;
}

nav {
  display: flex;
  flex: none;
  height: 100%;
}

.tab {
  height: 100%;
  padding: 0 12px;
  border-radius: 0;
  color: color-mix(in srgb, var(--white) 72%, transparent);
  white-space: nowrap;
}

.tab:hover,
.tab[aria-current] {
  color: var(--white);
}

.tab[aria-current]:enabled {
  background: none;
  box-shadow: inset 0 -3px var(--white);
}

small {
  margin-left: 6px;
  font-size: 12px;
  opacity: 0.75;
}

.account {
  flex: 0 1 auto;
  overflow: hidden;
  min-width: 48px;
  max-width: 180px;
  margin: 0 8px 0 auto;
}

.account span {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
}

@container (max-width: 680px) {
  strong {
    display: none;
  }

  nav {
    margin-left: 8px;
  }

  .tab {
    padding: 0 8px;
  }
}

@container (max-width: 440px) {
  .tab small {
    display: none;
  }

  .account {
    margin-right: 0;
  }
}
</style>
