import type { About } from '../types/game'

export const videoPicture = (id: string) => `https://i.ytimg.com/vi/${id}/mqdefault.jpg`

let loading: HTMLImageElement[] = []

function fetchPicture(url: string, first: boolean) {
  const image = new Image()
  image.fetchPriority = first ? 'high' : 'low'
  image.src = url
  return image
}

function preload({ pictures, videos }: About) {
  stop()
  const [first, ...rest] = pictures.map((picture) => picture.large)
  const early = [...(first ? [first] : []), ...pictures.map((picture) => picture.small), ...videos.map((video) => videoPicture(video.id))]
  loading = [...early.map((url) => fetchPicture(url, true)), ...rest.map((url) => fetchPicture(url, false))]
}

function stop() {
  for (const image of loading) if (!image.complete) image.src = ''
  loading = []
}

export const usePictures = () => ({ preload, stop })
