<script setup lang="ts">
import { ref } from 'vue'
import { LoaderCircle } from '@lucide/vue'
import { useAccounts } from '../../composables/useAccounts'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import type { Connectable } from '../../types/game'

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
  <p v-if="checking[store]" class="row"><LoaderCircle class="spin" :size="16" /> Checking your account</p>

  <p v-else-if="!online">You're offline. You can sign in once you're back online.</p>

  <form v-else-if="byCode" @submit.prevent="submit">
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
      <button class="btn main" :disabled="!code">Connect</button>
      <button type="button" class="btn" @click="byCode = false">Back</button>
    </div>
  </form>

  <div v-else class="row">
    <button class="btn main" @click="backend.signIn(store).catch(fail)">Sign in</button>
    <button class="btn" @click="useBrowser">Use my browser</button>
  </div>
</template>

<style scoped>
form {
  display: grid;
  gap: 14px;
}

p,
label {
  color: var(--dim);
}
</style>
