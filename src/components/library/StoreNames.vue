<script setup lang="ts">
import { computed } from 'vue'
import { useCopies } from '../../composables/useCopies'
import { useView } from '../../composables/useView'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import StoreIcon from '../ui/StoreIcon.vue'

const props = defineProps<{ game: Game; short?: boolean; fit?: boolean }>()
const { copiesOf } = useCopies()
const { merged } = useView()
const stores = computed(() => (merged.value ? copiesOf(props.game) : [props.game]).map((copy) => copy.store))
const brief = computed(() => props.short || (props.fit && stores.value.length > 1))
const names = computed(() => stores.value.map((store) => storeNames[store]).join(', '))
</script>

<template>
  <span v-tip="brief && names" class="stores" :role="brief ? 'img' : undefined" :aria-label="brief ? names : undefined">
    <StoreIcon v-for="store in stores" :key="store" :store="store" :size="short ? 14 : 13" />
    <span v-if="!brief">{{ names }}</span>
  </span>
</template>

<style scoped>
.stores {
  display: flex;
  flex: none;
  align-items: center;
  gap: 8px;
}
</style>
