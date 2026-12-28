import { ref, watch } from 'vue'

export type Sort = 'name' | 'played' | 'size'
export type Layout = 'covers' | 'table'
export type CoverSize = 'small' | 'medium' | 'large'

const layout = ref<Layout>(localStorage.getItem('layout') === 'table' ? 'table' : 'covers')
const sort = ref((localStorage.getItem('sort') as Sort | null) ?? 'name')
const reversed = ref(localStorage.getItem('reversed') === 'true')
const coverSize = ref((localStorage.getItem('cover-size') as CoverSize | null) ?? 'medium')

watch(layout, (value) => localStorage.setItem('layout', value))
watch(sort, (value) => localStorage.setItem('sort', value))
watch(reversed, (value) => localStorage.setItem('reversed', String(value)))
watch(coverSize, (value) => localStorage.setItem('cover-size', value))

export const useLook = () => ({ layout, sort, reversed, coverSize })
