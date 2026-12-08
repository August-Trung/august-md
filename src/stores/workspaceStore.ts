import { defineStore } from 'pinia'
import { computed, reactive, ref } from 'vue'
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog'
import { tauriCommands } from '@/services/tauriCommands'
import {
  buildStandaloneHtml,
  parseMarkdownDocument,
} from '@/services/markdownEngine'
import { useUiStore } from '@/stores/uiStore'
import type {
  OpenTabState,
  RecentFileRecord,
  SearchFileResult,
  TreeNode,
  WorkspaceRecord,
} from '@/types/markdown'

export interface OpenWorkspaceFolder {
  id: string
  name: string
  rootPath: string
  expanded: boolean
  loading: boolean
  tree: TreeNode[]
}

function generateTabId(): string {
  return `tab_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`
}

export const useWorkspaceStore = defineStore('workspace', () => {
  const tabs = ref<OpenTabState[]>([])
  const activeTabId = ref<string | null>(null)

  const openWorkspaces = ref<OpenWorkspaceFolder[]>([])
  const treeFilter = ref('')

  const workspaces = ref<WorkspaceRecord[]>([])
  const recentFiles = ref<RecentFileRecord[]>([])

  const searchQuery = ref('')
  const searchResults = ref<SearchFileResult[]>([])
  const searchLoading = ref(false)
  const leftMode = ref<'files' | 'search' | 'recent'>('files')

  const activeHeadingId = ref<string | null>(null)
  const initialized = ref(false)

  const activeTab = computed(
    () => tabs.value.find((t) => t.id === activeTabId.value) ?? null,
  )

  const allWorkspaceFilePaths = computed(() => {
    const paths: string[] = []
    const walk = (nodes: TreeNode[]) => {
      for (const n of nodes) {
        if (n.isDir) {
          walk(n.children)
        } else {
          paths.push(n.path)
        }
      }
    }
    for (const folder of openWorkspaces.value) {
      walk(folder.tree)
    }
    return paths
  })

  async function syncTabsToDb(): Promise<void> {
    const payload = tabs.value.map((t, index) => ({
      id: t.id,
      filePath: t.filePath,
      tabOrder: index,
      scrollY: t.scrollY,
      isActive: t.id === activeTabId.value,
    }))
    try {
      await tauriCommands.syncOpenTabs(payload)
      await tauriCommands.watchPaths(tabs.value.map((t) => t.filePath))
    } catch {
      // Ignore sync errors
    }
  }

  async function loadTabContent(tab: OpenTabState): Promise<void> {
    tab.loading = true
    tab.error = null
    try {
      const payload = await tauriCommands.readMarkdownFile(tab.filePath)
      tab.fileName = payload.fileName
      tab.dirPath = payload.dirPath
      tab.content = payload.content
      tab.sizeBytes = payload.sizeBytes
      tab.modifiedAt = payload.modifiedAt
      tab.lineCount = payload.lineCount
      tab.parsed = parseMarkdownDocument(
        payload.content,
        payload.dirPath,
        payload.fileName,
        payload.sizeBytes,
        payload.modifiedAt,
        payload.lineCount,
      )
      const rec = await tauriCommands.recordRecentFile(
        tab.filePath,
        tab.parsed.title,
      )
      const idx = recentFiles.value.findIndex((r) => r.filePath === rec.filePath)
      if (idx > -1) {
        recentFiles.value.splice(idx, 1)
      }
      recentFiles.value.unshift(rec)
    } catch (err) {
      tab.error = err instanceof Error ? err.message : String(err)
    } finally {
      tab.loading = false
    }
  }

  async function openFile(filePath: string, initialScrollY = 0): Promise<void> {
    const existing = tabs.value.find(
      (t) => t.filePath.toLowerCase() === filePath.toLowerCase(),
    )
    if (existing) {
      activeTabId.value = existing.id
      await syncTabsToDb()
      return
    }

    const fileName = filePath.split(/[\\/]/).pop() ?? filePath
    const newTab = reactive<OpenTabState>({
      id: generateTabId(),
      filePath,
      fileName,
      dirPath: '',
      content: '',
      parsed: null,
      scrollY: initialScrollY,
      loading: true,
      error: null,
      modifiedAt: '',
      sizeBytes: 0,
      lineCount: 0,
    })

    tabs.value.push(newTab)
    activeTabId.value = newTab.id
    await loadTabContent(newTab)
    await syncTabsToDb()
  }

  async function reloadFileIfOpen(filePath: string): Promise<void> {
    const target = tabs.value.find(
      (t) => t.filePath.toLowerCase() === filePath.toLowerCase(),
    )
    if (!target) return
    await loadTabContent(target)
  }

  async function closeTab(tabId: string): Promise<void> {
    const idx = tabs.value.findIndex((t) => t.id === tabId)
    if (idx === -1) return

    tabs.value.splice(idx, 1)
    if (activeTabId.value === tabId) {
      const next = tabs.value[idx] ?? tabs.value[idx - 1] ?? null
      activeTabId.value = next?.id ?? null
    }
    await syncTabsToDb()
  }

  async function setActiveTab(tabId: string): Promise<void> {
    if (activeTabId.value === tabId) return
    activeTabId.value = tabId
    await syncTabsToDb()
  }

  async function saveScrollPosition(filePath: string, scrollY: number): Promise<void> {
    const tab = tabs.value.find((t) => t.filePath === filePath)
    if (tab) {
      tab.scrollY = scrollY
    }
    try {
      await tauriCommands.updateTabScroll(filePath, scrollY)
    } catch {
      // Ignore
    }
  }

  async function openWorkspaceFolder(rootPath: string, expanded = true): Promise<void> {
    const existing = openWorkspaces.value.find(
      (w) => w.rootPath.toLowerCase() === rootPath.toLowerCase(),
    )
    if (existing) {
      existing.expanded = true
      await refreshWorkspaceFolder(existing.id)
      leftMode.value = 'files'
      return
    }

    const name = rootPath.split(/[\\/]/).pop() ?? rootPath
    const entry = reactive<OpenWorkspaceFolder>({
      id: `ws_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
      name,
      rootPath,
      expanded,
      loading: true,
      tree: [],
    })
    openWorkspaces.value.push(entry)
    leftMode.value = 'files'

    try {
      const [tree, wsRec] = await Promise.all([
        tauriCommands.scanWorkspaceTree(rootPath),
        tauriCommands.upsertWorkspace(rootPath),
      ])
      entry.id = wsRec.id
      entry.name = wsRec.name
      entry.tree = tree

      const idx = workspaces.value.findIndex((w) => w.rootPath === wsRec.rootPath)
      if (idx > -1) {
        workspaces.value.splice(idx, 1)
      }
      workspaces.value.unshift(wsRec)
    } catch (err) {
      const uiStore = useUiStore()
      uiStore.showToast(
        err instanceof Error ? err.message : String(err),
        'error',
      )
    } finally {
      entry.loading = false
    }
  }

  async function refreshWorkspaceFolder(id: string): Promise<void> {
    const folder = openWorkspaces.value.find((w) => w.id === id)
    if (!folder) return
    folder.loading = true
    try {
      folder.tree = await tauriCommands.scanWorkspaceTree(folder.rootPath)
    } finally {
      folder.loading = false
    }
  }

  async function removeWorkspaceFolder(id: string): Promise<void> {
    openWorkspaces.value = openWorkspaces.value.filter((w) => w.id !== id)
    workspaces.value = workspaces.value.filter((w) => w.id !== id)
    try {
      await tauriCommands.removeWorkspace(id)
    } catch {
      // Ignore
    }
  }

  async function runWorkspaceSearch(): Promise<void> {
    if (openWorkspaces.value.length === 0 || !searchQuery.value.trim()) {
      searchResults.value = []
      return
    }
    searchLoading.value = true
    try {
      const batches = await Promise.all(
        openWorkspaces.value.map((w) =>
          tauriCommands.searchWorkspace(w.rootPath, searchQuery.value, 30).catch(() => []),
        ),
      )
      searchResults.value = batches.flat().slice(0, 60)
    } finally {
      searchLoading.value = false
    }
  }

  async function pickAndOpenFile(): Promise<void> {
    const selected = await openDialog({
      multiple: true,
      filters: [
        {
          name: 'Markdown',
          extensions: ['md', 'markdown', 'mdx', 'mkd', 'mdown'],
        },
      ],
    })
    if (!selected) return
    const paths = Array.isArray(selected) ? selected : [selected]
    for (const p of paths) {
      await openFile(p)
    }
  }

  async function pickAndOpenFolder(): Promise<void> {
    const selected = await openDialog({
      directory: true,
      multiple: true,
    })
    if (!selected) return
    const paths = Array.isArray(selected) ? selected : [selected]
    for (const p of paths) {
      await openWorkspaceFolder(p)
    }
  }

  async function exportActiveToHtml(): Promise<void> {
    const tab = activeTab.value
    const uiStore = useUiStore()
    if (!tab?.parsed) return

    const defaultName = tab.fileName.replace(/\.(md|markdown|mdx)$/i, '') + '.html'
    const dest = await saveDialog({
      defaultPath: defaultName,
      filters: [{ name: 'HTML Document', extensions: ['html'] }],
    })
    if (!dest) return

    const html = buildStandaloneHtml(
      tab.parsed.title,
      tab.parsed.html,
      uiStore.settings.theme,
    )
    await tauriCommands.exportHtmlFile(dest, html)
    uiStore.showToast('Đã xuất file HTML thành công', 'success')
  }

  async function toggleRecentPin(rec: RecentFileRecord): Promise<void> {
    const next = !rec.isPinned
    rec.isPinned = next
    await tauriCommands.toggleRecentPin(rec.id, next)
  }

  async function removeRecent(id: string): Promise<void> {
    await tauriCommands.removeRecentFile(id)
    recentFiles.value = recentFiles.value.filter((r) => r.id !== id)
  }

  async function bootstrap(): Promise<void> {
    if (initialized.value) return
    initialized.value = true

    const uiStore = useUiStore()
    try {
      const data = await tauriCommands.getAppBootstrap()
      uiStore.applyHydratedSettings(data.settings)
      workspaces.value = data.workspaces
      recentFiles.value = data.recentFiles

      if (data.workspaces.length > 0) {
        await Promise.all(
          data.workspaces.map((wsRec, idx) =>
            openWorkspaceFolder(wsRec.rootPath, idx === 0).catch(() => {}),
          ),
        )
      }

      if (data.openTabs.length > 0) {
        for (const saved of data.openTabs) {
          const fileName = saved.filePath.split(/[\\/]/).pop() ?? saved.filePath
          tabs.value.push({
            id: saved.id,
            filePath: saved.filePath,
            fileName,
            dirPath: '',
            content: '',
            parsed: null,
            scrollY: saved.scrollY,
            loading: true,
            error: null,
            modifiedAt: '',
            sizeBytes: 0,
            lineCount: 0,
          })
          if (saved.isActive) {
            activeTabId.value = saved.id
          }
        }
        if (!activeTabId.value && tabs.value.length > 0) {
          activeTabId.value = tabs.value[0].id
        }
        await Promise.all(tabs.value.map((t) => loadTabContent(t)))
      }

      if (data.initialFiles.length > 0) {
        for (const f of data.initialFiles) {
          await openFile(f)
        }
      }

      await syncTabsToDb()
    } catch (err) {
      uiStore.showToast(
        err instanceof Error ? err.message : String(err),
        'error',
      )
    }
  }

  return {
    tabs,
    activeTabId,
    activeTab,
    openWorkspaces,
    treeFilter,
    workspaces,
    recentFiles,
    searchQuery,
    searchResults,
    searchLoading,
    leftMode,
    activeHeadingId,
    allWorkspaceFilePaths,
    bootstrap,
    openFile,
    reloadFileIfOpen,
    closeTab,
    setActiveTab,
    saveScrollPosition,
    openWorkspaceFolder,
    refreshWorkspaceFolder,
    removeWorkspaceFolder,
    runWorkspaceSearch,
    pickAndOpenFile,
    pickAndOpenFolder,
    exportActiveToHtml,
    toggleRecentPin,
    removeRecent,
  }
})
