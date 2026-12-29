export type Point = [x: number, y: number]

export function curve(points: Point[]): string {
  const slopes = points.slice(1).map(([x, y], index) => (y - points[index][1]) / (x - points[index][0]))
  const tangents = points.map((_, index) => {
    const before = slopes[index - 1] ?? slopes[index]
    const after = slopes[index] ?? before
    return before * after <= 0 ? 0 : (2 * before * after) / (before + after)
  })
  return points
    .map(([x, y], index) => {
      if (!index) return `M${x} ${y}`
      const [lastX, lastY] = points[index - 1]
      const third = (x - lastX) / 3
      return `C${lastX + third} ${lastY + tangents[index - 1] * third} ${x - third} ${y - tangents[index] * third} ${x} ${y}`
    })
    .join('')
}
