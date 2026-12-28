<script setup lang="ts">
import { computed } from 'vue'
import { useCopies } from '../../composables/useCopies'
import { useGameActions } from '../../composables/useGameActions'
import { usePersonal } from '../../composables/usePersonal'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import SettingRow from '../ui/SettingRow.vue'
import SwitchRow from '../ui/SwitchRow.vue'

const props = defineProps<{ game: Game }>()
const { copiesOf } = useCopies()
const { isFavourite, isHidden, preferredOf, change, prefer } = usePersonal()
const { removing, setShortcut } = useGameActions()

const copies = computed(() => copiesOf(props.game))
const stores = computed(() => [
  { value: null as string | null, label: 'Ask every time' },
  ...copies.value.map((copy) => ({ value: copy.id as string | null, label: storeNames[copy.store] })),
])
</script>

<template>
  <SettingGroup>
    <SettingRow v-if="copies.length > 1" title="Store" note="The copy that Play and Install use.">
      <SelectButton :model-value="preferredOf(game)?.id ?? null" label="Store" :choices="stores" @update:model-value="prefer(game, $event)" />
    </SettingRow>
    <SwitchRow title="Favourite" note="Stays at the top of every list." :model-value="isFavourite(game)" @update:model-value="change(game, { favourite: $event })" />
    <SwitchRow title="Hidden" note="Only shows under Hidden in the sidebar." :model-value="isHidden(game)" @update:model-value="change(game, { hidden: $event })" />
    <SwitchRow
      v-if="game.installed"
      title="Shortcut"
      note="On your desktop and in the app menu."
      :model-value="game.installed.shortcut"
      :disabled="removing.includes(game.id)"
      @update:model-value="setShortcut(game, $event)"
    />
  </SettingGroup>
</template>
