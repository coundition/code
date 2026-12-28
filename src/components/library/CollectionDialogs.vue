<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useCollections } from '../../composables/useCollections'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'

const { collections, dialog, create, rename, remove } = useCollections()
const name = ref('')

const own = computed(() => (dialog.value && dialog.value.kind !== 'new' ? dialog.value.collection : null))
const taken = computed(() => collections.value.some((other) => other.id !== own.value?.id && other.name.toLowerCase() === name.value.toLowerCase()))

watch(dialog, () => (name.value = own.value?.name ?? ''))

function save() {
  if (!dialog.value || !name.value || taken.value) return
  if (dialog.value.kind === 'new') create(name.value, dialog.value.game)
  else rename(dialog.value.collection, name.value)
  dialog.value = null
}

function drop() {
  if (own.value) remove(own.value)
  dialog.value = null
}
</script>

<template>
  <ModalShell v-if="dialog?.kind === 'delete'" :title="`Delete ${own!.name}?`" @close="dialog = null">
    <p>The games stay in your library.</p>
    <template #footer>
      <BaseButton @click="dialog = null">Cancel</BaseButton>
      <BaseButton look="danger" @click="drop">Delete</BaseButton>
    </template>
  </ModalShell>
  <ModalShell v-else-if="dialog" :title="dialog.kind === 'new' ? 'New collection' : 'Rename collection'" @close="dialog = null">
    <form id="collection" @submit.prevent="save">
      <input v-model.trim="name" class="input" placeholder="Name" aria-label="Name" maxlength="40" autocomplete="off" autofocus />
      <p v-if="taken" class="bad">You already have a collection with this name.</p>
    </form>
    <template #footer>
      <BaseButton @click="dialog = null">Cancel</BaseButton>
      <BaseButton look="main" type="submit" form="collection" :disabled="!name || taken">{{ dialog.kind === 'new' ? 'Create' : 'Rename' }}</BaseButton>
    </template>
  </ModalShell>
</template>

<style scoped>
form {
  display: grid;
  gap: 8px;
}

p {
  color: var(--dim);
}

.bad {
  color: var(--bad);
}
</style>
