import { readdirSync, readFileSync } from 'node:fs'
import { extname, join } from 'node:path'

const LIMITS = { '.vue': 200, '.ts': 200, '.css': 200, '.mjs': 200, '.rs': 300, '.py': 300 }
const FOLDERS = ['src', 'src-tauri/src', 'src-tauri/engine', 'scripts']
const COMMENTS = {
  '.vue': /^\s*(\/\/|\/\*|<!--)/,
  '.ts': /^\s*(\/\/(?!\/ <reference)|\/\*)/,
  '.css': /^\s*\/\*/,
  '.mjs': /^\s*(\/\/|\/\*)/,
  '.rs': /^\s*(\/\/|\/\*)/,
  '.py': /^\s*#(?!!)/,
}

const problems = []
const report = (file, line, text) => problems.push(`${file}:${line}  ${text}`)

function check(file) {
  const kind = extname(file)
  if (!LIMITS[kind]) return
  const lines = readFileSync(file, 'utf8').trimEnd().split('\n')
  const shared = file.startsWith('src/components/ui/')
  if (lines.length > LIMITS[kind]) report(file, lines.length, `Longer than ${LIMITS[kind]} lines. Split it by topic.`)
  lines.forEach((text, index) => {
    if (COMMENTS[kind].test(text)) report(file, index + 1, 'No comments in code. Pick a clearer name instead.')
    if (kind !== '.vue') return
    if (!shared && /<button\b/.test(text)) report(file, index + 1, 'Use a button from src/components/ui.')
    if (!file.endsWith('LogoMark.vue') && /#[0-9a-f]{3,8}\b(?=[;\s,)])/i.test(text)) report(file, index + 1, 'Use a colour from src/styles.css.')
    if (/border-radius: [2-9]px/.test(text)) report(file, index + 1, 'Use --small, --round, or --large.')
  })
}

for (const folder of FOLDERS) {
  for (const entry of readdirSync(folder, { recursive: true, withFileTypes: true })) {
    if (entry.isFile()) check(join(entry.parentPath, entry.name))
  }
}

if (problems.length) {
  console.error(problems.join('\n'))
  process.exit(1)
}
console.log('All rules pass.')
