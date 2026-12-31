export function bytes(value: number): string {
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  const step = value > 0 ? Math.min(Math.floor(Math.log(value) / Math.log(1024)), units.length - 1) : 0
  const amount = value / 1024 ** step
  return `${amount.toFixed(amount < 10 && step > 0 ? 1 : 0)} ${units[step]}`
}

export function timeLeft(seconds: number): string {
  if (seconds < 60) return 'under a minute left'
  const minutes = Math.round(seconds / 60)
  if (minutes < 60) return `${minutes} min left`
  return `${Math.floor(minutes / 60)} h ${minutes % 60} min left`
}

export function sized(url: string, width: number): string {
  if (/^https:\/\/[^/]*\.gog(-statics)?\.com\//.test(url)) return url
  return `${url}${url.includes('?') ? '&' : '?'}w=${width}&resize=1`
}

export function playTime(seconds: number): string {
  const minutes = Math.round(seconds / 60)
  if (minutes < 1) return 'Under a minute'
  if (minutes < 60) return `${minutes} min`
  return `${Math.floor(minutes / 60)} h ${minutes % 60} min`
}

export function day(unix: number): string {
  const then = new Date(unix * 1000)
  const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(then).setHours(0, 0, 0, 0)) / 86400000)
  if (days === 0) return 'Today'
  if (days === 1) return 'Yesterday'
  return then.toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' })
}

export function date(iso: string): string {
  if (iso.endsWith('-12-31')) return iso.slice(0, 4)
  return new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' })
}

export function moment(then: Date): string {
  const time = then.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })
  return `${day(then.getTime() / 1000)}, ${time}`
}
