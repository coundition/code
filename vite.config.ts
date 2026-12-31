import { defineConfig, type Plugin } from 'vite'
import vue from '@vitejs/plugin-vue'

const reloadWholePage: Plugin = {
  name: 'reload-whole-page',
  hotUpdate() {
    this.environment.hot.send({ type: 'full-reload' })
    return []
  },
}

const skipRemovedStyles: Plugin = {
  name: 'skip-removed-styles',
  apply: 'serve',
  enforce: 'pre',
  resolveId: {
    filter: { id: /\.vue\?vue&type=style&index=\d+/ },
    async handler(id) {
      const { root } = this.environment.config
      const file = id.split('?')[0]
      const source = await this.fs.readFile(file.startsWith(root) ? file : root + file, { encoding: 'utf8' }).catch(() => '')
      const blocks = source.match(/^<style/gm)?.length ?? 0
      if (Number(id.match(/&index=(\d+)/)![1]) >= blocks) return '\0removed-style'
    },
  },
  load: {
    filter: { id: /^\0removed-style$/ },
    handler: () => '',
  },
}

export default defineConfig({
  plugins: [skipRemovedStyles, vue(), reloadWholePage],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
})
