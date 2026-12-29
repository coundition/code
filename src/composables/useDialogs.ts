import { computed, ref } from 'vue'

const count = ref(0)
const anyOpen = computed(() => count.value > 0)

export const useDialogs = () => ({ count, anyOpen })
