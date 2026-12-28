import { backend } from '../lib/backend'
import type { About } from '../types/game'
import { askOnce } from './askOnce'

const { answers: about, load } = askOnce<About | null>(backend.about)

export const useAbout = () => ({ about, load })
