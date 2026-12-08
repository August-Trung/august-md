import { defineStore } from 'pinia'
import { computed, reactive, ref } from 'vue'
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog'
import { tauriCommands } from '@/services/tauriCommands'
import {
  buildStandaloneHtml,
  DEMO_MARKDOWN_CONTENT,
  parseMarkdownDocument,
} from '@/services/markdownEngine'
import { useUiStore } from '@/stores/uiStore'
import type {
  AgentArtifactItem,
  OpenTabState,
  RecentFileRecord,
  ReviewCommentRecord,
  ReviewTag,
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
  const splitTabId = ref<string | null>(null)

  const openWorkspaces = ref<OpenWorkspaceFolder[]>([])
  const treeFilter = ref('')

  const workspaces = ref<WorkspaceRecord[]>([])
  const recentFiles = ref<RecentFileRecord[]>([])

  const searchQuery = ref('')
  const searchResults = ref<SearchFileResult[]>([])
  const searchLoading = ref(false)
  const leftMode = ref<'files' | 'search' | 'recent' | 'agent'>('files')
  const rightMode = ref<'toc' | 'review'>('toc')

  const agentArtifacts = ref<AgentArtifactItem[]>([])
  const agentLoading = ref(false)
  const reviewComments = ref<ReviewCommentRecord[]>([])

  const activeHeadingId = ref<string | null>(null)
  const initialized = ref(false)

  const activeTab = computed(
    () => tabs.value.find((t) => t.id === activeTabId.value) ?? null,
  )

  const splitTab = computed(
    () => tabs.value.find((t) => t.id === splitTabId.value) ?? null,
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

  async function loadTabContent(tab: OpenTabState, trackDiff = false): Promise<void> {
    tab.loading = true
    tab.error = null
    try {
      const payload = await tauriCommands.readMarkdownFile(tab.filePath)
      if (trackDiff && tab.content && payload.content !== tab.content) {
        tab.previousContent = tab.content
        tab.hasUnseenDiff = true
        useUiStore().showToast(`${payload.fileName} đã được cập nhật — bấm Diff để xem thay đổi`, 'info')
      }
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
      const uiStore = useUiStore()
      if (
        uiStore.settings.securityGuard &&
        tab.parsed.securityFindings.length > 0 &&
        !tab.trustUnsafeHtml &&
        !tab.securityDismissed
      ) {
        uiStore.securityWarningVisible = true
      }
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
      previousContent: null,
      hasUnseenDiff: false,
      diffMode: false,
      editMode: false,
      userEdited: false,
      trustUnsafeHtml: false,
      securityDismissed: false,
      pendingReviewId: null,
      pendingReviewTitle: null,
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
    await loadReviewComments(filePath)
    await syncTabsToDb()
  }

  async function reloadFileIfOpen(filePath: string): Promise<void> {
    const target = tabs.value.find(
      (t) => t.filePath.toLowerCase() === filePath.toLowerCase(),
    )
    if (!target) return
    await loadTabContent(target, true)
  }

  async function closeTab(tabId: string): Promise<void> {
    const idx = tabs.value.findIndex((t) => t.id === tabId)
    if (idx === -1) return

    const closing = tabs.value[idx]
    if (closing.pendingReviewId) {
      tauriCommands
        .submitReviewDecision(closing.pendingReviewId, 'cancelled', 'Tab closed by user', closing.userEdited)
        .catch(() => {})
    }

    tabs.value.splice(idx, 1)
    if (splitTabId.value === tabId) {
      splitTabId.value = null
    }
    if (activeTabId.value === tabId) {
      const next = tabs.value[idx] ?? tabs.value[idx - 1] ?? null
      activeTabId.value = next?.id ?? null
    }
    await syncTabsToDb()
  }

  async function setActiveTab(tabId: string): Promise<void> {
    if (activeTabId.value === tabId) return
    activeTabId.value = tabId
    const found = tabs.value.find((t) => t.id === tabId)
    if (found) {
      await loadReviewComments(found.filePath)
    }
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

    const trimmed = rootPath.replace(/[\\/]+$/, '')
    const name = rootPath.split(/[\\/]/).filter(Boolean).pop() ?? (trimmed || rootPath)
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
      const wsRec = await tauriCommands.upsertWorkspace(rootPath)
      entry.id = wsRec.id
      entry.name = wsRec.name || name

      const idx = workspaces.value.findIndex((w) => w.rootPath === wsRec.rootPath)
      if (idx > -1) {
        workspaces.value.splice(idx, 1)
      }
      workspaces.value.unshift(wsRec)

      entry.tree = await tauriCommands.scanWorkspaceTree(rootPath)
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
    const target = openWorkspaces.value.find((w) => w.id === id)
    openWorkspaces.value = openWorkspaces.value.filter((w) => w.id !== id)
    workspaces.value = workspaces.value.filter((w) => w.id !== id)
    try {
      await tauriCommands.removeWorkspace(id)
      if (target?.rootPath) {
        await tauriCommands.removeWorkspace(target.rootPath)
      }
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
      uiStore.resolvedTheme,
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
            previousContent: null,
            hasUnseenDiff: false,
            diffMode: false,
            editMode: false,
            userEdited: false,
            trustUnsafeHtml: false,
            securityDismissed: false,
            pendingReviewId: null,
            pendingReviewTitle: null,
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

      if (activeTab.value) {
        await loadReviewComments(activeTab.value.filePath)
      }
      await syncTabsToDb()
    } catch (err) {
      uiStore.showToast(
        err instanceof Error ? err.message : String(err),
        'error',
      )
    }
  }

  async function refreshAgentArtifacts(): Promise<void> {
    agentLoading.value = true
    try {
      const extraRoots = openWorkspaces.value.map((w) => w.rootPath)
      agentArtifacts.value = await tauriCommands.scanAgentArtifacts(extraRoots)
    } catch {
      // Ignore
    } finally {
      agentLoading.value = false
    }
  }

  async function loadReviewComments(filePath: string): Promise<void> {
    try {
      reviewComments.value = await tauriCommands.listReviewComments(filePath)
    } catch {
      reviewComments.value = []
    }
  }

  async function addReviewComment(
    headingText: string,
    selectedText: string,
    tag: ReviewTag,
    commentText: string,
  ): Promise<void> {
    const tab = activeTab.value
    if (!tab) return
    const rec = await tauriCommands.addReviewComment(
      tab.filePath,
      headingText,
      selectedText,
      tag,
      commentText,
    )
    reviewComments.value.push(rec)
    rightMode.value = 'review'
  }

  async function deleteReviewComment(id: string): Promise<void> {
    await tauriCommands.deleteReviewComment(id)
    reviewComments.value = reviewComments.value.filter((c) => c.id !== id)
  }

  async function clearReviewComments(): Promise<void> {
    const tab = activeTab.value
    if (!tab) return
    await tauriCommands.clearReviewComments(tab.filePath)
    reviewComments.value = []
  }

  function buildReviewPrompt(): string {
    const tab = activeTab.value
    if (!tab || reviewComments.value.length === 0) return ''

    const lines = [
      `Please update \`${tab.fileName}\` based on the following review notes:`,
      '',
    ]
    reviewComments.value.forEach((c, idx) => {
      const loc = c.headingText ? ` (Section: \`${c.headingText}\`)` : ''
      lines.push(`${idx + 1}. **[${c.tag}]**${loc}`)
      lines.push(`   > "${c.selectedText.replace(/\s+/g, ' ').trim()}"`)
      lines.push(`   Comment: ${c.commentText.trim()}`)
      lines.push('')
    })
    return lines.join('\n')
  }

  async function attachReviewRequest(
    reviewId: string,
    filePath: string,
    title: string,
  ): Promise<void> {
    await openFile(filePath)
    const tab = tabs.value.find(
      (t) => t.filePath.toLowerCase() === filePath.toLowerCase(),
    )
    if (tab) {
      tab.pendingReviewId = reviewId
      tab.pendingReviewTitle = title
      tab.diffMode = false
      tab.editMode = false
      await reloadFileIfOpen(filePath)
    }
  }

  async function openDiffForPath(
    filePath: string,
    beforeContent?: string | null,
  ): Promise<void> {
    await openFile(filePath)
    const tab = tabs.value.find(
      (t) => t.filePath.toLowerCase() === filePath.toLowerCase(),
    )
    if (!tab) return
    if (beforeContent !== undefined && beforeContent !== null) {
      tab.previousContent = beforeContent
    }
    if (tab.previousContent !== null) {
      tab.diffMode = true
      tab.hasUnseenDiff = false
    }
  }

  async function saveQuickEdit(tab: OpenTabState, nextContent: string): Promise<void> {
    const usesCrlf = tab.content.includes('\r\n')
    const normalized = nextContent.replace(/\r\n/g, '\n')
    const finalContent = usesCrlf ? normalized.replace(/\n/g, '\r\n') : normalized

    await tauriCommands.saveMarkdownFile(tab.filePath, finalContent)
    if (finalContent !== tab.content) {
      tab.previousContent = tab.content
      tab.userEdited = true
    }
    tab.content = finalContent
    tab.lineCount = finalContent.split(/\r?\n/).length
    tab.parsed = parseMarkdownDocument(
      finalContent,
      tab.dirPath,
      tab.fileName,
      new Blob([finalContent]).size,
      new Date().toISOString(),
      tab.lineCount,
    )
    tab.editMode = false
    useUiStore().showToast('Đã lưu thay đổi vào file', 'success')
  }

  function toggleSplitView(): void {
    if (splitTabId.value) {
      splitTabId.value = null
      return
    }
    const other = tabs.value.find((t) => t.id !== activeTabId.value) ?? activeTab.value
    splitTabId.value = other?.id ?? null
  }

  function openInSplit(tabId: string): void {
    splitTabId.value = tabId
  }

  async function closeOtherTabs(keepTabId: string): Promise<void> {
    const kept = tabs.value.find((t) => t.id === keepTabId)
    if (!kept) return
    tabs.value = [kept]
    activeTabId.value = kept.id
    if (splitTabId.value && splitTabId.value !== keepTabId) {
      splitTabId.value = null
    }
    await syncTabsToDb()
  }

  async function closeAllTabs(): Promise<void> {
    tabs.value = []
    activeTabId.value = null
    splitTabId.value = null
    await syncTabsToDb()
  }

  function openDemoDocument(): void {
    const existing = tabs.value.find((t) => t.filePath === 'demo://August_Md_Demo.md')
    if (existing) {
      activeTabId.value = existing.id
      return
    }
    const lineCount = DEMO_MARKDOWN_CONTENT.split('\n').length
    const demoTab = reactive<OpenTabState>({
      id: generateTabId(),
      filePath: 'demo://August_Md_Demo.md',
      fileName: 'August_Md_Demo.md',
      dirPath: '',
      content: DEMO_MARKDOWN_CONTENT,
      previousContent: null,
      hasUnseenDiff: false,
      diffMode: false,
      editMode: false,
      userEdited: false,
      trustUnsafeHtml: false,
      securityDismissed: false,
      pendingReviewId: null,
      pendingReviewTitle: null,
      parsed: parseMarkdownDocument(
        DEMO_MARKDOWN_CONTENT,
        '',
        'August_Md_Demo.md',
        DEMO_MARKDOWN_CONTENT.length,
        new Date().toISOString(),
        lineCount,
      ),
      scrollY: 0,
      loading: false,
      error: null,
      modifiedAt: new Date().toISOString(),
      sizeBytes: DEMO_MARKDOWN_CONTENT.length,
      lineCount,
    })
    tabs.value.push(demoTab)
    activeTabId.value = demoTab.id
  }

  async function submitReviewDecision(
    tab: OpenTabState,
    status: 'approved' | 'changes_requested',
    summaryNote = '',
  ): Promise<void> {
    if (!tab.pendingReviewId) return
    await tauriCommands.submitReviewDecision(
      tab.pendingReviewId,
      status,
      summaryNote,
      tab.userEdited,
    )
    tab.pendingReviewId = null
    tab.pendingReviewTitle = null
    useUiStore().showToast(
      status === 'approved' ? 'Đã gửi xác nhận Approve cho Agent!' : 'Đã gửi Feedback cho Agent!',
      'success',
    )
  }

  return {
    tabs,
    activeTabId,
    activeTab,
    splitTabId,
    splitTab,
    openWorkspaces,
    treeFilter,
    workspaces,
    recentFiles,
    searchQuery,
    searchResults,
    searchLoading,
    leftMode,
    rightMode,
    agentArtifacts,
    agentLoading,
    reviewComments,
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
    refreshAgentArtifacts,
    loadReviewComments,
    addReviewComment,
    deleteReviewComment,
    clearReviewComments,
    buildReviewPrompt,
    attachReviewRequest,
    openDiffForPath,
    saveQuickEdit,
    submitReviewDecision,
    toggleSplitView,
    openInSplit,
    closeOtherTabs,
    closeAllTabs,
    openDemoDocument,
  }
})
