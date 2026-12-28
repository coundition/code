import { backend } from '../lib/backend'
import type { Reports } from '../types/game'
import { askOnce } from './askOnce'

const { answers: reports, load } = askOnce<Reports | null>(backend.reports)

export const useReports = () => ({ reports, load })
