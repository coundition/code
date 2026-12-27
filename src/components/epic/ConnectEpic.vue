<script setup lang="ts">
import { ref } from 'vue'
import { LoaderCircle } from '@lucide/vue'
import { useAccount } from '../../composables/useAccount'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import LogoMark from '../ui/LogoMark.vue'

const { checking } = useAccount()
const { fail } = useNotice()
const byCode = ref(false)
const code = ref('')

function useBrowser() {
  byCode.value = true
  backend.openBrowser().catch(fail)
}

const submit = () => backend.signInWithCode(code.value.replace(/^"|"$/g, '')).catch(fail)
</script>

<template>
  <main>
    <div class="box">
      <LogoMark />
      <h1>Connect your Epic Games account</h1>
      <p>Your games show up here after you sign in. Coundition downloads them and runs them with Proton.</p>

      <p v-if="checking" class="row"><LoaderCircle class="spin" :size="16" /> Checking your account</p>

      <form v-else-if="byCode" @submit.prevent="submit">
        <label for="code">
          Sign in on the page that opened in your browser. It then shows a short text: copy the value after
          <b>authorizationCode</b> and paste it here.
        </label>
        <input id="code" v-model.trim="code" class="input" placeholder="authorizationCode" autocomplete="off" />
        <div class="row">
          <button class="btn main" :disabled="!code">Connect</button>
          <button type="button" class="btn" @click="byCode = false">Back</button>
        </div>
      </form>

      <div v-else class="row">
        <button class="btn main" @click="backend.signIn().catch(fail)">Sign in</button>
        <button class="btn" @click="useBrowser">Use my browser</button>
      </div>
    </div>
  </main>
</template>

<style scoped>
main {
  display: grid;
  flex: 1;
  place-content: center;
  padding-bottom: 52px;
}

.box,
form {
  display: grid;
  gap: 14px;
}

.box {
  width: 340px;
}

.box > svg {
  width: 44px;
  margin-bottom: 6px;
}

h1 {
  margin-bottom: -8px;
  font-size: 17px;
}

p,
label {
  color: var(--dim);
}
</style>
