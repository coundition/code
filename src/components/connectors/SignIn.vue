<script setup lang="ts">
import { ref } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import type { Connectable } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import LoaderMark from '../ui/LoaderMark.vue'
import LoadingText from '../ui/LoadingText.vue'

const props = defineProps<{ store: Connectable }>()
const { checking } = useAccounts()
const { fail } = useNotice()
const { online } = useNetwork()
const byCode = ref(false)
const code = ref('')

function useBrowser() {
  byCode.value = true
  backend.signInWithBrowser(props.store).catch(fail)
}

const submit = () => backend.signInWithCode(props.store, code.value.replace(/^"|"$/g, '')).catch(fail)
</script>

<template>
  <p v-if="checking[store]" class="row"><LoaderMark :size="16" /> <LoadingText>Checking your account</LoadingText></p>

  <p v-else-if="!online" class="under">You're offline. You can sign in once you're back online.</p>

  <form v-else-if="byCode" class="under" @submit.prevent="submit">
    <label :for="`code-${store}`">
      <template v-if="store === 'epic'">
        Sign in on the page that opened in your browser. You'll see a short text at the end. Copy the value after
        <b>authorizationCode</b> and paste it here.
      </template>
      <template v-else>
        Sign in on the page that opened in your browser. You'll land on an empty page. Copy its full address and paste it here.
      </template>
    </label>
    <input
      :id="`code-${store}`"
      v-model.trim="code"
      class="input"
      :placeholder="store === 'epic' ? 'authorizationCode' : 'https://embed.gog.com/on_login_success?...'"
      autocomplete="off"
    />
    <div class="row">
      <BaseButton type="submit" look="main" :disabled="!code">Connect</BaseButton>
      <BaseButton @click="byCode = false">Back</BaseButton>
    </div>
  </form>

  <div v-else class="row">
    <BaseButton @click="backend.signIn(store).catch(fail)">Sign in</BaseButton>
    <BaseButton @click="useBrowser">Use my browser</BaseButton>
  </div>
</template>

<style scoped>
.under {
  flex: none;
  width: 100%;
}

form {
  display: grid;
  grid-template-columns: minmax(0, 640px);
  gap: 16px;
}

p,
label {
  color: var(--dim);
}
</style>
