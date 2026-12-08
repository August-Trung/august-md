<script setup lang="ts">
import { ref } from 'vue'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'
import type { OpenTabState } from '@/types/markdown'

const ui = useUiStore()
const ws = useWorkspaceStore()

const tabCtxMenu = ref(false)
const tabCtxPos = ref<[number, number]>([0, 0])
const tabCtxTarget = ref<OpenTabState | null>(null)
const closeConfirmMode = ref<'others' | 'all' | null>(null)

function openTabContextMenu(event: MouseEvent, tab: OpenTabState) {
  tabCtxTarget.value = tab
  tabCtxPos.value = [event.clientX, event.clientY]
  tabCtxMenu.value = true
}

async function copyTabPath(path: string) {
  await navigator.clipboard.writeText(path)
  ui.showToast(ui.t.copyPath, 'info')
}

function handlePrintPdf() {
  window.print()
}

async function copyRichText() {
  const tab = ws.activeTab
  if (!tab?.parsed) return
  try {
    const htmlBlob = new Blob([tab.parsed.html], { type: 'text/html' })
    const textBlob = new Blob([tab.content], { type: 'text/plain' })
    await navigator.clipboard.write([
      new ClipboardItem({
        'text/html': htmlBlob,
        'text/plain': textBlob,
      }),
    ])
    ui.showToast(ui.t.copyRichText, 'success')
  } catch (err) {
    ui.showToast(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function confirmCloseTabs() {
  const mode = closeConfirmMode.value
  closeConfirmMode.value = null
  if (mode === 'others' && tabCtxTarget.value) {
    await ws.closeOtherTabs(tabCtxTarget.value.id)
  } else if (mode === 'all') {
    await ws.closeAllTabs()
  }
}
</script>

<template>
  <header class="amd-topbar d-flex align-center px-2">
    <v-btn
      icon
      size="small"
      :color="ui.settings.leftSidebarOpen ? 'primary' : undefined"
      title="Toggle Sidebar (Ctrl+B)"
      @click="ui.updateSetting('leftSidebarOpen', !ui.settings.leftSidebarOpen)"
    >
      <v-icon size="19">mdi-dock-left</v-icon>
    </v-btn>

    <div class="amd-tabs-scroll d-flex align-center flex-grow-1 mx-2">
      <div
        v-for="tab in ws.tabs"
        :key="tab.id"
        class="amd-tab d-flex align-center"
        :class="{ active: tab.id === ws.activeTabId }"
        :title="tab.filePath"
        @click="ws.setActiveTab(tab.id)"
        @mousedown.middle.prevent
        @auxclick.middle.prevent="ws.closeTab(tab.id)"
        @contextmenu.prevent.stop="openTabContextMenu($event, tab)"
      >
        <span v-if="tab.pendingReviewId" class="amd-review-dot mr-1" />
        <v-icon size="16" class="mr-1 opacity-75">mdi-language-markdown-outline</v-icon>
        <span class="amd-tab-title text-truncate">{{ tab.fileName }}</span>
        <button
          type="button"
          class="amd-tab-close ml-2"
          :title="ui.t.closeTab"
          @click.stop="ws.closeTab(tab.id)"
        >
          <v-icon size="14">mdi-close</v-icon>
        </button>
      </div>
    </div>

    <!-- Clean, uncrowded core document toolbar -->
    <div class="d-flex align-center ga-1 flex-shrink-0">
      <v-btn icon size="small" :title="ui.t.openFile" @click="ws.pickAndOpenFile">
        <v-icon size="19">mdi-file-plus-outline</v-icon>
      </v-btn>
      <v-btn icon size="small" :title="ui.t.openFolder" @click="ws.pickAndOpenFolder">
        <v-icon size="19">mdi-folder-open-outline</v-icon>
      </v-btn>
      <v-btn icon size="small" :title="ui.t.quickOpen" @click="ui.quickOpenVisible = true">
        <v-icon size="19">mdi-magnify</v-icon>
      </v-btn>
      <v-btn
        icon
        size="small"
        :disabled="!ws.activeTab"
        :color="ui.findOpen ? 'primary' : undefined"
        :title="ui.t.findInFile"
        @click="ui.triggerFindFocus()"
      >
        <v-icon size="19">mdi-file-find-outline</v-icon>
      </v-btn>
      <v-btn
        icon
        size="small"
        :disabled="ws.tabs.length === 0"
        :color="ws.splitTab ? 'primary' : undefined"
        :title="ui.t.splitView"
        @click="ws.toggleSplitView"
      >
        <v-icon size="19">mdi-view-split-vertical</v-icon>
      </v-btn>
      <v-btn
        icon
        size="small"
        :disabled="!ws.activeTab"
        :color="ws.activeTab?.editMode ? 'primary' : undefined"
        :title="ui.t.quickEdit"
        @click="ws.activeTab && (ws.activeTab.editMode = !ws.activeTab.editMode)"
      >
        <v-icon size="19">mdi-pencil-outline</v-icon>
      </v-btn>

      <v-menu location="bottom end">
        <template #activator="{ props }">
          <v-btn
            icon
            size="small"
            :disabled="!ws.activeTab"
            :title="ui.t.exportMenu"
            v-bind="props"
          >
            <v-icon size="19">mdi-export-variant</v-icon>
          </v-btn>
        </template>
        <v-list density="compact" min-width="220">
          <v-list-item @click="copyRichText">
            <template #prepend>
              <v-icon size="18">mdi-content-copy</v-icon>
            </template>
            <v-list-item-title>{{ ui.t.copyRichText }}</v-list-item-title>
          </v-list-item>
          <v-list-item @click="ws.exportActiveToHtml">
            <template #prepend>
              <v-icon size="18">mdi-language-html5</v-icon>
            </template>
            <v-list-item-title>{{ ui.t.exportHtml }}</v-list-item-title>
          </v-list-item>
          <v-list-item @click="handlePrintPdf">
            <template #prepend>
              <v-icon size="18">mdi-file-pdf-box</v-icon>
            </template>
            <v-list-item-title>{{ ui.t.printPdf }}</v-list-item-title>
          </v-list-item>
        </v-list>
      </v-menu>

      <v-btn
        icon
        size="small"
        :color="ui.settings.rightSidebarOpen ? 'primary' : undefined"
        :title="ui.t.outline"
        @click="ui.updateSetting('rightSidebarOpen', !ui.settings.rightSidebarOpen)"
      >
        <v-icon size="19">mdi-dock-right</v-icon>
      </v-btn>
    </div>

    <!-- Tab Context Menu -->
    <v-menu v-model="tabCtxMenu" :target="tabCtxPos" location="bottom start">
      <v-list density="compact" min-width="210">
        <v-list-item v-if="tabCtxTarget" @click="ws.openInSplit(tabCtxTarget.id)">
          <template #prepend><v-icon size="17">mdi-view-split-vertical</v-icon></template>
          <v-list-item-title>{{ ui.t.openInSplit }}</v-list-item-title>
        </v-list-item>
        <v-list-item
          v-if="tabCtxTarget && !tabCtxTarget.filePath.startsWith('demo://')"
          @click="tauriCommands.showInExplorer(tabCtxTarget.filePath)"
        >
          <template #prepend><v-icon size="17">mdi-folder-open-outline</v-icon></template>
          <v-list-item-title>{{ ui.t.showInExplorer }}</v-list-item-title>
        </v-list-item>
        <v-list-item v-if="tabCtxTarget" @click="copyTabPath(tabCtxTarget.filePath)">
          <template #prepend><v-icon size="17">mdi-content-copy</v-icon></template>
          <v-list-item-title>{{ ui.t.copyPath }}</v-list-item-title>
        </v-list-item>
        <v-divider class="my-1" />
        <v-list-item v-if="tabCtxTarget" @click="ws.closeTab(tabCtxTarget.id)">
          <template #prepend><v-icon size="17">mdi-close</v-icon></template>
          <v-list-item-title>{{ ui.t.closeTab }}</v-list-item-title>
        </v-list-item>
        <v-list-item
          v-if="tabCtxTarget && ws.tabs.length > 1"
          @click="closeConfirmMode = 'others'"
        >
          <template #prepend><v-icon size="17">mdi-close-box-multiple-outline</v-icon></template>
          <v-list-item-title>{{ ui.t.closeOthers }}</v-list-item-title>
        </v-list-item>
        <v-list-item v-if="ws.tabs.length > 1" @click="closeConfirmMode = 'all'">
          <template #prepend><v-icon size="17" color="error">mdi-close-circle-outline</v-icon></template>
          <v-list-item-title>{{ ui.t.closeAll }}</v-list-item-title>
        </v-list-item>
      </v-list>
    </v-menu>

    <!-- Confirm Close Multiple Tabs -->
    <v-dialog
      :model-value="Boolean(closeConfirmMode)"
      max-width="380"
      @update:model-value="!$event && (closeConfirmMode = null)"
    >
      <v-card class="pa-4">
        <div class="text-subtitle-1 font-weight-bold mb-2">
          {{ closeConfirmMode === 'all' ? ui.t.confirmCloseAllTitle : ui.t.confirmCloseOthersTitle }}
        </div>
        <div class="text-body-2 text-medium-emphasis mb-4">
          {{ ui.t.confirmCloseTabsDesc }}
        </div>
        <div class="d-flex justify-end ga-2">
          <v-btn size="small" variant="text" @click="closeConfirmMode = null">
            {{ ui.t.cancel }}
          </v-btn>
          <v-btn size="small" color="error" variant="flat" @click="confirmCloseTabs">
            {{ ui.t.confirm }}
          </v-btn>
        </div>
      </v-card>
    </v-dialog>
  </header>
</template>

<style scoped>
.amd-topbar {
  height: 46px;
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  background: rgb(var(--v-theme-surface));
  user-select: none;
}

.amd-tabs-scroll {
  min-width: 0;
  overflow-x: auto;
  overflow-y: hidden;
  scrollbar-width: none;
  gap: 5px;
}
.amd-tabs-scroll::-webkit-scrollbar {
  display: none;
}

.amd-tab {
  height: 32px;
  max-width: 225px;
  min-width: 115px;
  padding: 0 10px;
  border-radius: 7px;
  border: 1px solid transparent;
  cursor: pointer;
  font-size: 12.5px;
  color: rgba(var(--v-theme-on-surface), 0.72);
  background: transparent;
  transition: background 0.14s ease, color 0.14s ease, border-color 0.14s ease;
  flex-shrink: 0;
}

.amd-tab:hover {
  background: rgba(var(--v-theme-on-surface), 0.06);
  color: rgb(var(--v-theme-on-surface));
}

.amd-tab.active {
  background: rgb(var(--v-theme-surface-variant));
  color: rgb(var(--v-theme-on-surface));
  font-weight: 600;
  border-color: rgba(var(--v-theme-primary), 0.45);
}

.amd-tab-title {
  flex: 1;
}

.amd-tab-close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: inherit;
  opacity: 0.65;
  cursor: pointer;
}

.amd-tab-close:hover {
  opacity: 1;
  background: rgba(var(--v-theme-on-surface), 0.12);
}

.amd-review-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: rgb(var(--v-theme-primary));
  flex-shrink: 0;
  animation: amd-pulse 1.4s infinite;
}

@keyframes amd-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.35; }
}
</style>
