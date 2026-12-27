import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'

const root = resolve(import.meta.dirname, '..')
const run = (program, args) => JSON.parse(execFileSync(program, args, { cwd: root, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 }))

const cargo = run('cargo', ['metadata', '--locked', '--format-version', '1', '--filter-platform', 'x86_64-unknown-linux-gnu', '--manifest-path', 'src-tauri/Cargo.toml'])
const needed = new Set()
const visit = (id) => {
  if (needed.has(id)) return
  needed.add(id)
  const { deps } = cargo.resolve.nodes.find((node) => node.id === id)
  deps.filter((dep) => dep.dep_kinds.some(({ kind }) => kind === null)).forEach((dep) => visit(dep.pkg))
}
visit(cargo.resolve.root)

const libraries = cargo.packages
  .filter(({ id }) => needed.has(id) && id !== cargo.resolve.root)
  .map(({ name, version, license, manifest_path }) => ({ name, version, license, folder: dirname(manifest_path) }))
for (const [license, packages] of Object.entries(run('pnpm', ['licenses', 'list', '--prod', '--json']))) {
  for (const { name, versions, paths } of packages) libraries.push({ name, version: versions[0], license, folder: paths[0] })
}

const texts = new Map()
for (const { name, version, license, folder } of libraries) {
  const files = existsSync(folder) ? readdirSync(folder).filter((file) => /^(licen[cs]e|copying|notice|copyright)/i.test(file) && !/\.(rs|js|json)$/.test(file)) : []
  const text = files.sort().flatMap((file) => {
    try {
      return readFileSync(join(folder, file), 'utf8').trim()
    } catch {
      return []
    }
  }).join('\n\n') || `Licence: ${license}`
  texts.set(text, [...(texts.get(text) ?? []), `${name} ${version} (${license})`])
}

const line = '='.repeat(80)
const parts = [...texts].map(([text, names]) => `${line}\n${names.sort().join('\n')}\n${line}\n\n${text}\n`)
writeFileSync(join(root, 'src-tauri/tools/LIBRARIES.txt'), `Libraries inside Coundition and their licences.\n\n${parts.join('\n')}`)
console.log(`Licences of ${libraries.length} libraries`)
