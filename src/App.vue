<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useTheme } from 'vuetify'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'
import { useUpdaterStore } from '@/stores/updaterStore'
import TopTabBar from '@/components/TopTabBar.vue'
import LeftSidebar from '@/components/LeftSidebar.vue'
import MarkdownViewer from '@/components/MarkdownViewer.vue'
import RightTocSidebar from '@/components/RightTocSidebar.vue'
import QuickOpenDialog from '@/components/QuickOpenDialog.vue'
import MermaidZoomDialog from '@/components/MermaidZoomDialog.vue'
import UpdateDialog from '@/components/UpdateDialog.vue'
import AgentConnectDialog from '@/components/AgentConnectDialog.vue'
import SettingsDialog from '@/components/SettingsDialog.vue'
import SecurityWarningDialog from '@/components/SecurityWarningDialog.vue'
import MediaZoomDialog from '@/components/MediaZoomDialog.vue'
import WelcomeView from '@/components/WelcomeView.vue'

const ui = useUiStore()
const ws = useWorkspaceStore()
const updater = useUpdaterStore()
const vuetifyTheme = useTheme()

const viewerRef = ref<InstanceType<typeof MarkdownViewer> | null>(null)
const isDraggingFile = ref(false)

let unlistenFileChanged: UnlistenFn | null = null
let unlistenOpenRequest: UnlistenFn | null = null
let unlistenReviewRequest: UnlistenFn | null = null
let unlistenDiffRequest: UnlistenFn | null = null
let unlistenDragDrop: UnlistenFn | null = null

function handleKeydown(e: KeyboardEvent) {
  const ctrl = e.ctrlKey || e.metaKey
  if (!ctrl) return

  const key = e.key.toLowerCase()
  if (key === 'o' && e.shiftKey) {
    e.preventDefault()
    ws.pickAndOpenFolder()
  } else if (key === 'o') {
    e.preventDefault()
    ws.pickAndOpenFile()
  } else if (key === 'p') {
    e.preventDefault()
    ui.quickOpenVisible = true
  } else if (key === 'f' && e.shiftKey) {
    e.preventDefault()
    if (!ui.settings.leftSidebarOpen) {
      ui.updateSetting('leftSidebarOpen', true)
    }
    ws.leftMode = 'search'
  } else if (key === 'f') {
    if (ws.activeTab) {
      e.preventDefault()
      ui.triggerFindFocus()
    }
  } else if (key === 'w') {
    if (ws.activeTabId) {
      e.preventDefault()
      ws.closeTab(ws.activeTabId)
    }
  } else if (key === 'e') {
    if (ws.activeTab) {
      e.preventDefault()
      ws.activeTab.editMode = !ws.activeTab.editMode
    }
  } else if (key === 'b') {
    e.preventDefault()
    ui.updateSetting('leftSidebarOpen', !ui.settings.leftSidebarOpen)
  } else if (key === '=' || key === '+') {
    e.preventDefault()
    ui.updateSetting('fontSize', Math.min(22, ui.settings.fontSize + 1))
  } else if (key === '-') {
    e.preventDefault()
    ui.updateSetting('fontSize', Math.max(13, ui.settings.fontSize - 1))
  } else if (key === '0') {
    e.preventDefault()
    ui.updateSetting('fontSize', 16)
  } else if (key === 'tab' && ws.tabs.length > 1) {
    e.preventDefault()
    const idx = ws.tabs.findIndex((t) => t.id === ws.activeTabId)
    const nextIdx = (idx + (e.shiftKey ? -1 : 1) + ws.tabs.length) % ws.tabs.length
    ws.setActiveTab(ws.tabs[nextIdx].id)
  }
}

watch(
  () => ui.resolvedTheme,
  (nextTheme) => {
    vuetifyTheme.global.name.value = nextTheme
  },
)

onMounted(async () => {
  await ws.bootstrap()
  vuetifyTheme.global.name.value = ui.resolvedTheme

  window.addEventListener('keydown', handleKeydown)

  unlistenFileChanged = await listen<{ path: string }>('file-changed', (event) => {
    ws.reloadFileIfOpen(event.payload.path)
  })

  unlistenOpenRequest = await listen<{ path: string }>('open-file-request', (event) => {
    ws.openFile(event.payload.path)
  })

  unlistenReviewRequest = await listen<{
    reviewId: string
    path: string
    title: string
  }>('review-request', (event) => {
    ws.attachReviewRequest(
      event.payload.reviewId,
      event.payload.path,
      event.payload.title,
    )
  })

  unlistenDiffRequest = await listen<{
    path: string
    beforeContent?: string | null
  }>('show-diff-request', (event) => {
    ws.openDiffForPath(event.payload.path, event.payload.beforeContent)
  })

  unlistenDragDrop = await getCurrentWebview().onDragDropEvent(async (event) => {
    if (event.payload.type === 'enter' || event.payload.type === 'over') {
      isDraggingFile.value = true
    } else if (event.payload.type === 'leave') {
      isDraggingFile.value = false
    } else if (event.payload.type === 'drop') {
      isDraggingFile.value = false
      for (const path of event.payload.paths) {
        const kind = await tauriCommands.checkPathType(path)
        if (kind === 'dir') {
          await ws.openWorkspaceFolder(path)
        } else if (kind === 'markdown') {
          await ws.openFile(path)
        }
      }
    }
  })

  setTimeout(() => {
    updater.checkForUpdate(true)
  }, 2500)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeydown)
  unlistenFileChanged?.()
  unlistenOpenRequest?.()
  unlistenReviewRequest?.()
  unlistenDiffRequest?.()
  unlistenDragDrop?.()
})
</script>

<template>
  <v-app class="amd-app" :class="`amd-theme-${ui.resolvedTheme}`">
    <TopTabBar class="amd-no-print" />

    <div class="amd-workspace-shell d-flex flex-grow-1 overflow-hidden">
      <LeftSidebar v-if="ui.settings.leftSidebarOpen" class="amd-no-print" />

      <main class="d-flex flex-grow-1 overflow-hidden amd-main-area">
        <template v-if="ws.activeTab">
          <div class="amd-pane d-flex flex-column flex-grow-1 overflow-hidden">
            <MarkdownViewer ref="viewerRef" />
          </div>
          <div
            v-if="ws.splitTab"
            class="amd-pane amd-split-pane d-flex flex-column flex-grow-1 overflow-hidden"
          >
            <div class="amd-split-header d-flex align-center justify-space-between px-3 py-1 amd-no-print">
              <v-select
                :model-value="ws.splitTabId"
                :items="ws.tabs"
                item-title="fileName"
                item-value="id"
                density="compact"
                variant="plain"
                hide-details
                class="amd-split-select"
                @update:model-value="ws.openInSplit($event)"
              />
              <v-btn
                icon
                size="x-small"
                title="Đóng Split View"
                @click="ws.toggleSplitView"
              >
                <v-icon size="15">mdi-close</v-icon>
              </v-btn>
            </div>
            <MarkdownViewer :tab-override="ws.splitTab" />
          </div>
        </template>
        <WelcomeView v-else />
      </main>

      <RightTocSidebar
        v-if="ui.settings.rightSidebarOpen && ws.activeTab"
        class="amd-no-print"
        @jump-to-heading="viewerRef?.scrollToHeading($event)"
      />
    </div>

    <!-- Drag & Drop Overlay -->
    <div v-if="isDraggingFile" class="amd-drop-overlay">
      <div class="amd-drop-box">
        <v-icon size="48" color="primary" class="mb-2">mdi-file-download-outline</v-icon>
        <div class="text-h6">Drop Markdown file or folder to open</div>
      </div>
    </div>

    <QuickOpenDialog />
    <MermaidZoomDialog />
    <UpdateDialog />
    <AgentConnectDialog />
    <SettingsDialog />
    <SecurityWarningDialog />
    <MediaZoomDialog />

    <v-snackbar v-model="ui.toastVisible" :color="ui.toastColor" timeout="2600">
      {{ ui.toastMessage }}
    </v-snackbar>
  </v-app>
</template>

<style scoped>
.amd-app {
  height: 100vh;
  width: 100vw;
  overflow: hidden;
}

.amd-app :deep(.v-application__wrap) {
  height: 100vh;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
}

.amd-workspace-shell {
  min-height: 0;
}

.amd-main-area {
  min-width: 0;
}

.amd-pane {
  flex: 1 1 0;
  min-width: 0;
}

.amd-split-pane {
  border-left: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.amd-split-header {
  height: 34px;
  background: rgb(var(--v-theme-surface));
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  flex-shrink: 0;
}

.amd-split-select {
  max-width: 260px;
  font-size: 12.5px;
}

.amd-drop-overlay {
  position: fixed;
  inset: 0;
  z-index: 9999;
  background: rgba(15, 17, 23, 0.72);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  pointer-events: none;
}

.amd-drop-box {
  padding: 36px 52px;
  border: 2px dashed rgb(var(--v-theme-primary));
  border-radius: 16px;
  background: rgb(var(--v-theme-surface));
  text-align: center;
}
</style>
