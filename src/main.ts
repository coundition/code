import { createApp } from 'vue'
import './styles.css'
import App from './App.vue'
import { trackFocusRing } from './lib/focusRing'

trackFocusRing()
createApp(App).mount('#app')
