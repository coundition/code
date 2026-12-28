import { createHash } from 'node:crypto'
import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const folder = join(resolve(dirname(fileURLToPath(import.meta.url)), '..'), 'src-tauri', 'tools')
const stampFile = join(folder, 'versions.json')

const tools = JSON.parse(readFileSync(new URL('tools.json', import.meta.url), 'utf8'))
const unpack = {
  legendary: (data) => data,
  gogdl: (data) => data,
  'EpicGamesLauncher.exe': (data) => data,
  'umu-run': (data) => execFileSync('tar', ['-xOf', '-', 'umu/umu-run'], { input: data, maxBuffer: 64 * 1024 * 1024 }),
}

mkdirSync(folder, { recursive: true })
const stamp = existsSync(stampFile) ? JSON.parse(readFileSync(stampFile, 'utf8')) : {}

for (const tool of tools) {
  const target = join(folder, tool.name)
  if (stamp[tool.name] === tool.sha256 && existsSync(target)) continue
  const response = await fetch(tool.url)
  if (!response.ok) throw new Error(`${tool.name}: the download answered ${response.status}`)
  const data = Buffer.from(await response.arrayBuffer())
  const found = createHash('sha256').update(data).digest('hex')
  if (found !== tool.sha256) throw new Error(`${tool.name}: expected ${tool.sha256}, got ${found}`)
  writeFileSync(`${target}.part`, unpack[tool.name](data), { mode: 0o755 })
  renameSync(`${target}.part`, target)
  stamp[tool.name] = tool.sha256
  writeFileSync(stampFile, JSON.stringify(stamp, null, 2))
  console.log(`${tool.name} ${tool.version}`)
}
