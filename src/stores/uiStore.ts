import { defineStore } from 'pinia'
import { reactive, ref } from 'vue'
import { tauriCommands } from '@/services/tauriCommands'
import type {
  ContentWidthOption,
  FontFamilyOption,
  ReaderSettings,
  ReadingTheme,
} from '@/types/markdown'

export const useUiStore = defineStore('ui', () => {
  const settings = reactive<ReaderSettings>({
    theme: 'augustDark',
    fontFamily: 'sans',
    fontSize: 16,
    lineHeight: 1.7,
    contentWidth: 'wide',
    showFrontmatter: true,
    showLineNumbers: false,
    leftSidebarOpen: true,
    rightSidebarOpen: true,
  })

  const findOpen = ref(false)
  const findQuery = ref('')
  const findFocusTick = ref(0)
  const quickOpenVisible = ref(false)
  const agentConnectVisible = ref(false)
  const mermaidModalSvg = ref<string | null>(null)
  const toastMessage = ref('')
  const toastColor = ref<'success' | 'error' | 'info'>('info')
  const toastVisible = ref(false)

  function applyHydratedSettings(raw: Record<string, string>): void {
    const t = raw.theme as ReadingTheme | undefined
    if (t && ['augustDark', 'augustLight', 'githubLight', 'sepia'].includes(t)) {
      settings.theme = t
    }
    const ff = raw.fontFamily as FontFamilyOption | undefined
    if (ff && ['sans', 'serif', 'mono'].includes(ff)) {
      settings.fontFamily = ff
    }
    const cw = raw.contentWidth as ContentWidthOption | undefined
    if (cw && ['narrow', 'medium', 'wide', 'full'].includes(cw)) {
      settings.contentWidth = cw
    }
    if (raw.fontSize) {
      const parsed = Number(raw.fontSize)
      if (!Number.isNaN(parsed) && parsed >= 12 && parsed <= 24) {
        settings.fontSize = parsed
      }
    }
    if (raw.lineHeight) {
      const parsed = Number(raw.lineHeight)
      if (!Number.isNaN(parsed) && parsed >= 1.3 && parsed <= 2.2) {
        settings.lineHeight = parsed
      }
    }
    if (raw.showFrontmatter !== undefined) {
      settings.showFrontmatter = raw.showFrontmatter === 'true'
    }
    if (raw.showLineNumbers !== undefined) {
      settings.showLineNumbers = raw.showLineNumbers === 'true'
    }
    if (raw.leftSidebarOpen !== undefined) {
      settings.leftSidebarOpen = raw.leftSidebarOpen === 'true'
    }
    if (raw.rightSidebarOpen !== undefined) {
      settings.rightSidebarOpen = raw.rightSidebarOpen === 'true'
    }
  }

  async function updateSetting<K extends keyof ReaderSettings>(
    key: K,
    value: ReaderSettings[K],
  ): Promise<void> {
    settings[key] = value
    try {
      await tauriCommands.saveSetting(key, String(value))
    } catch {
      // Non-fatal persistence error
    }
  }

  function showToast(
    message: string,
    color: 'success' | 'error' | 'info' = 'info',
  ): void {
    toastMessage.value = message
    toastColor.value = color
    toastVisible.value = true
  }

  function openMermaidZoom(svg: string): void {
    mermaidModalSvg.value = svg
  }

  function closeMermaidZoom(): void {
    mermaidModalSvg.value = null
  }

  function triggerFindFocus(): void {
    findOpen.value = true
    findFocusTick.value++
  }

  return {
    settings,
    findOpen,
    findQuery,
    findFocusTick,
    quickOpenVisible,
    agentConnectVisible,
    mermaidModalSvg,
    toastMessage,
    toastColor,
    toastVisible,
    applyHydratedSettings,
    updateSetting,
    showToast,
    openMermaidZoom,
    closeMermaidZoom,
    triggerFindFocus,
  }
})
