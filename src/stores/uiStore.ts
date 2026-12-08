import { defineStore } from 'pinia'
import { computed, reactive, ref } from 'vue'
import { tauriCommands } from '@/services/tauriCommands'
import { getMessages, type AppLanguage } from '@/i18n/messages'
import type {
  ContentWidthOption,
  FontFamilyOption,
  ReaderSettings,
  ReadingTheme,
  ResolvedTheme,
} from '@/types/markdown'

export const useUiStore = defineStore('ui', () => {
  const settings = reactive<ReaderSettings>({
    language: 'vi',
    theme: 'system',
    fontFamily: 'sans',
    fontSize: 16,
    lineHeight: 1.7,
    contentWidth: 'wide',
    showFrontmatter: true,
    showLineNumbers: false,
    leftSidebarOpen: true,
    rightSidebarOpen: true,
    securityGuard: true,
    accentInsensitiveSearch: true,
  })

  const systemPrefersDark = ref(
    window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? true,
  )

  window
    .matchMedia?.('(prefers-color-scheme: dark)')
    .addEventListener('change', (e) => {
      systemPrefersDark.value = e.matches
    })

  const resolvedTheme = computed<ResolvedTheme>(() => {
    if (settings.theme === 'system') {
      return systemPrefersDark.value ? 'augustDark' : 'augustLight'
    }
    return settings.theme
  })

  const t = computed(() => getMessages(settings.language))

  const findOpen = ref(false)
  const findQuery = ref('')
  const findFocusTick = ref(0)
  const quickOpenVisible = ref(false)
  const agentConnectVisible = ref(false)
  const settingsVisible = ref(false)
  const settingsTab = ref<'appearance' | 'storage' | 'security'>('appearance')
  const securityWarningVisible = ref(false)
  const mermaidModalSvg = ref<string | null>(null)
  const imageModalSrc = ref<string | null>(null)
  const expandedTableHtml = ref<string | null>(null)
  const toastMessage = ref('')
  const toastColor = ref<'success' | 'error' | 'info'>('info')
  const toastVisible = ref(false)

  function applyHydratedSettings(raw: Record<string, string>): void {
    const lang = raw.language as AppLanguage | undefined
    if (lang === 'vi' || lang === 'en') {
      settings.language = lang
    }
    const th = raw.theme as ReadingTheme | undefined
    if (th && ['system', 'augustDark', 'augustLight', 'githubLight', 'sepia'].includes(th)) {
      settings.theme = th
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
    if (raw.securityGuard !== undefined) {
      settings.securityGuard = raw.securityGuard === 'true'
    }
    if (raw.accentInsensitiveSearch !== undefined) {
      settings.accentInsensitiveSearch = raw.accentInsensitiveSearch === 'true'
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

  function openSettings(tab: 'appearance' | 'storage' | 'security' = 'appearance'): void {
    settingsTab.value = tab
    settingsVisible.value = true
  }

  function toggleDarkLight(): void {
    const next: ReadingTheme =
      resolvedTheme.value === 'augustDark' ? 'augustLight' : 'augustDark'
    updateSetting('theme', next)
  }

  function triggerFindFocus(): void {
    findOpen.value = true
    findFocusTick.value++
  }

  return {
    settings,
    resolvedTheme,
    t,
    findOpen,
    findQuery,
    findFocusTick,
    quickOpenVisible,
    agentConnectVisible,
    settingsVisible,
    settingsTab,
    securityWarningVisible,
    mermaidModalSvg,
    imageModalSrc,
    expandedTableHtml,
    toastMessage,
    toastColor,
    toastVisible,
    applyHydratedSettings,
    updateSetting,
    showToast,
    openMermaidZoom,
    closeMermaidZoom,
    openSettings,
    toggleDarkLight,
    triggerFindFocus,
  }
})
