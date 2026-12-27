import { defineConfig, type Plugin } from 'vite'
import vue from '@vitejs/plugin-vue'

const reloadWholePage: Plugin = {
  name: 'reload-whole-page',
  hotUpdate() {
    this.environment.hot.send({ type: 'full-reload' })
    return []
  },
}

export default defineConfig({
  plugins: [vue(), reloadWholePage],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
})
