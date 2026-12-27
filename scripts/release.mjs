import { appendFileSync, readFileSync, writeFileSync } from 'node:fs'

const FILES = { rpm: 'Coundition.rpm', deb: 'Coundition.deb', appimage: 'Coundition.AppImage' }
const read = (file) => readFileSync(new URL(`../${file}`, import.meta.url), 'utf8')

const { version } = JSON.parse(read('src-tauri/tauri.conf.json'))
const versions = {
  'package.json': JSON.parse(read('package.json')).version,
  'src-tauri/Cargo.toml': /^version = "(.+)"$/m.exec(read('src-tauri/Cargo.toml'))[1],
  'CHANGELOG.md': /^## (\S+) - \d{4}-\d{2}-\d{2}$/m.exec(read('CHANGELOG.md'))?.[1],
}
const tag = process.env.GITHUB_REF_TYPE === 'tag' ? process.env.GITHUB_REF_NAME : `v${version}`
for (const [file, found] of Object.entries({ ...versions, 'the tag': tag.slice(1) })) {
  if (found !== version) throw new Error(`src-tauri/tauri.conf.json says ${version}, ${file} says ${found}`)
}

const folder = process.argv[2]
if (folder) {
  const [, entry] = read('CHANGELOG.md').split(/^## .+$/m)
  const platforms = Object.entries(FILES).map(([kind, file]) => [
    `linux-x86_64-${kind}`,
    { url: `https://get.coundition.net/v${version}/${file}`, signature: readFileSync(`${folder}/${file}.sig`, 'utf8').trim() },
  ])
  const notes = entry.trim().replace(/^### /gm, '## ').replace(/\n\n- /g, '\n- ')
  writeFileSync(`${folder}/latest.json`, JSON.stringify({ version, notes, platforms: Object.fromEntries(platforms) }, null, 2))
  console.log(`Wrote latest.json for ${version}`)
}
