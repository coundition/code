import { computed } from 'vue'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'

const { downloads } = useDownloads()
const { updates } = useLibrary()

const downloadCount = computed(() => new Set([...Object.keys(downloads.value), ...updates.value.map((game) => game.id)]).size)

export const useDownloadCount = () => ({ downloadCount })
