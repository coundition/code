import { createApp } from 'vue'
import './styles.css'
import App from './App.vue'
import { trackTips, vTip } from './composables/useTip'
import { trackFocusRing } from './lib/focusRing'

trackFocusRing()
trackTips()
createApp(App).directive('tip', vTip).mount('#app')
