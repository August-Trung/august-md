<script setup lang="ts">
import { ref } from 'vue'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'
import { useUpdaterStore } from '@/stores/updaterStore'
import TreeItemRow from '@/components/TreeItemRow.vue'

const ui = useUiStore()
const ws = useWorkspaceStore()
const updater = useUpdaterStore()

const ctxMenu = ref(false)
const ctxPos = ref<[number, number]>([0, 0])
const ctxTarget = ref<{ path: string; isDir: boolean } | null>(null)

function openAgentTab() {
  ws.leftMode = 'agent'
  ws.refreshAgentArtifacts()
}

function openFileContextMenu(event: MouseEvent, path: string, isDir = false) {
  ctxTarget.value = { path, isDir }
  ctxPos.value = [event.clientX, event.clientY]
  ctxMenu.value = true
}

async function handleCtxOpen() {
  if (!ctxTarget.value || ctxTarget.value.isDir) return
  await ws.openFile(ctxTarget.value.path)
}

async function handleCtxShowInExplorer() {
  if (!ctxTarget.value) return
  await tauriCommands.showInExplorer(ctxTarget.value.path)
}

async function handleCtxCopyPath() {
  if (!ctxTarget.value) return
  await navigator.clipboard.writeText(ctxTarget.value.path)
  ui.showToast(ui.t.copyPath, 'info')
}

async function openSearchResult(filePath: string) {
  const q = ws.searchQuery.trim()
  await ws.openFile(filePath)
  if (q) {
    ui.findQuery = q
    ui.triggerFindFocus()
  }
}

function toggleLanguage() {
  ui.updateSetting('language', ui.settings.language === 'vi' ? 'en' : 'vi')
}

function formatRelativeTime(iso: string): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - new Date(iso).getTime()) / 1000))
  if (diffSec < 60) return 'just now'
  const mins = Math.floor(diffSec / 60)
  if (mins < 60) return `${mins}m ago`
  const hrs = Math.floor(mins / 60)
  if (hrs < 24) return `${hrs}h ago`
  return `${Math.floor(hrs / 24)}d ago`
}
</script>

<template>
  <aside class="amd-left-sidebar d-flex">
    <!-- Vertical Activity Rail -->
    <nav class="amd-activity-rail d-flex flex-column align-center py-2">
      <div class="d-flex flex-column align-center ga-2">
        <v-btn
          icon
          size="small"
          class="amd-rail-btn"
          :class="{ active: ws.leftMode === 'files' }"
          :title="ui.t.projects"
          @click="ws.leftMode = 'files'"
        >
          <v-icon size="20">mdi-folder-outline</v-icon>
        </v-btn>

        <v-btn
          icon
          size="small"
          class="amd-rail-btn"
          :class="{ active: ws.leftMode === 'agent' }"
          :title="ui.t.agentRadar"
          @click="openAgentTab"
        >
          <v-icon size="20">mdi-radar</v-icon>
        </v-btn>

        <v-btn
          icon
          size="small"
          class="amd-rail-btn"
          :class="{ active: ws.leftMode === 'search' }"
          :title="ui.t.searchFolders"
          @click="ws.leftMode = 'search'"
        >
          <v-icon size="20">mdi-magnify</v-icon>
        </v-btn>

        <v-btn
          icon
          size="small"
          class="amd-rail-btn"
          :class="{ active: ws.leftMode === 'recent' }"
          :title="ui.t.recentFiles"
          @click="ws.leftMode = 'recent'"
        >
          <v-icon size="20">mdi-history</v-icon>
        </v-btn>
      </div>

      <!-- Bottom System Actions -->
      <div class="mt-auto d-flex flex-column align-center ga-2">
        <v-btn
          size="small"
          variant="text"
          class="amd-rail-lang-btn"
          :title="ui.t.language"
          @click="toggleLanguage"
        >
          {{ ui.settings.language.toUpperCase() }}
        </v-btn>

        <v-btn
          icon
          size="small"
          class="amd-rail-btn"
          :title="ui.t.toggleTheme"
          @click="ui.toggleDarkLight"
        >
          <v-icon size="20">
            {{ ui.resolvedTheme === 'augustDark' ? 'mdi-white-balance-sunny' : 'mdi-weather-night' }}
          </v-icon>
        </v-btn>

        <v-btn
          icon
          size="small"
          class="amd-rail-btn"
          :title="ui.t.connectAgents"
          @click="ui.agentConnectVisible = true"
        >
          <v-icon size="20">mdi-robot-outline</v-icon>
        </v-btn>

        <v-btn
          icon
          size="small"
          class="amd-rail-btn"
          :title="ui.t.settings"
          @click="ui.openSettings('appearance')"
        >
          <v-badge v-if="updater.availableUpdate" dot color="primary">
            <v-icon size="20">mdi-cog-outline</v-icon>
          </v-badge>
          <v-icon v-else size="20">mdi-cog-outline</v-icon>
        </v-btn>
      </div>
    </nav>

    <!-- Panel Content -->
    <div class="amd-left-panel d-flex flex-column flex-grow-1 overflow-hidden">
      <!-- FILES MODE -->
      <template v-if="ws.leftMode === 'files'">
        <div class="d-flex align-center justify-space-between px-3 py-2 amd-panel-header">
          <span class="text-caption font-weight-bold text-uppercase text-medium-emphasis">
            {{ ui.t.projects }}
          </span>
          <v-btn
            icon
            size="small"
            :title="ui.t.openFolder"
            @click="ws.pickAndOpenFolder"
          >
            <v-icon size="18">mdi-folder-plus-outline</v-icon>
          </v-btn>
        </div>

        <div v-if="ws.openWorkspaces.length > 0" class="px-2 pt-2 pb-2">
          <v-text-field
            v-model="ws.treeFilter"
            placeholder="Filter..."
            density="compact"
            variant="outlined"
            hide-details
            clearable
            prepend-inner-icon="mdi-filter-variant"
          />
        </div>

        <div class="amd-sidebar-scroll flex-grow-1">
          <div
            v-if="ws.openWorkspaces.length === 0"
            class="pa-4 text-center text-body-2 text-medium-emphasis"
          >
            <v-btn
              color="primary"
              variant="tonal"
              size="small"
              prepend-icon="mdi-folder-plus-outline"
              @click="ws.pickAndOpenFolder"
            >
              {{ ui.t.openFolder }}
            </v-btn>
          </div>

          <div
            v-for="folder in ws.openWorkspaces"
            :key="folder.id"
            class="amd-ws-group mb-1"
          >
            <div
              class="amd-ws-root-row d-flex align-center px-2"
              :title="folder.rootPath"
              @click="folder.expanded = !folder.expanded"
              @contextmenu.prevent.stop="openFileContextMenu($event, folder.rootPath, true)"
            >
              <v-icon size="16" class="mr-1 opacity-75">
                {{ folder.expanded || ws.treeFilter ? 'mdi-chevron-down' : 'mdi-chevron-right' }}
              </v-icon>
              <v-icon size="16" class="mr-2" color="primary">
                {{ folder.expanded || ws.treeFilter ? 'mdi-folder-open-outline' : 'mdi-folder-outline' }}
              </v-icon>
              <span class="amd-ws-name text-truncate flex-grow-1 font-weight-medium">
                {{ folder.name }}
              </span>
              <div class="amd-ws-actions d-flex align-center">
                <v-btn
                  icon
                  size="small"
                  title="Refresh"
                  @click.stop="ws.refreshWorkspaceFolder(folder.id)"
                >
                  <v-icon size="15">mdi-refresh</v-icon>
                </v-btn>
                <v-btn
                  icon
                  size="small"
                  title="Remove"
                  @click.stop="ws.removeWorkspaceFolder(folder.id)"
                >
                  <v-icon size="15">mdi-close</v-icon>
                </v-btn>
              </div>
            </div>

            <v-progress-linear v-if="folder.loading" indeterminate color="primary" height="2" />

            <template v-if="folder.expanded || ws.treeFilter">
              <div
                v-if="folder.tree.length === 0 && !folder.loading"
                class="pl-8 py-1 text-caption text-medium-emphasis"
              >
                No .md files
              </div>
              <TreeItemRow
                v-for="node in folder.tree"
                :key="node.path"
                :node="node"
                :depth="1"
                :active-file-path="ws.activeTab?.filePath ?? null"
                :filter-text="ws.treeFilter"
                @open-file="ws.openFile($event)"
                @context-file="openFileContextMenu($event.event, $event.path, $event.isDir)"
              />
            </template>
          </div>
        </div>
      </template>

      <!-- AGENT RADAR MODE -->
      <template v-else-if="ws.leftMode === 'agent'">
        <div class="d-flex align-center justify-space-between px-3 py-2 amd-panel-header">
          <span class="text-caption font-weight-bold text-uppercase text-medium-emphasis">
            {{ ui.t.agentRadar }}
          </span>
          <v-btn
            icon
            size="small"
            title="Refresh"
            @click="ws.refreshAgentArtifacts"
          >
            <v-icon size="17">mdi-refresh</v-icon>
          </v-btn>
        </div>

        <div class="amd-sidebar-scroll flex-grow-1 px-2 pt-2">
          <v-progress-linear v-if="ws.agentLoading" indeterminate color="primary" />

          <div
            v-for="item in ws.agentArtifacts"
            :key="item.path"
            class="amd-recent-item d-flex align-center px-2 py-2 rounded mb-1"
            :title="item.path"
            @click="ws.openFile(item.path)"
            @contextmenu.prevent.stop="openFileContextMenu($event, item.path)"
          >
            <v-icon size="16" class="mr-2 flex-shrink-0" color="primary">
              mdi-file-document-edit-outline
            </v-icon>
            <div class="flex-grow-1 overflow-hidden">
              <div class="text-body-2 text-truncate">{{ item.fileName }}</div>
              <div class="d-flex align-center ga-2 text-caption text-medium-emphasis">
                <span class="font-weight-medium">{{ item.source }}</span>
                <span>•</span>
                <span>{{ formatRelativeTime(item.modifiedAt) }}</span>
              </div>
            </div>
          </div>
        </div>
      </template>

      <!-- SEARCH MODE -->
      <template v-else-if="ws.leftMode === 'search'">
        <div class="px-3 py-2 amd-panel-header">
          <span class="text-caption font-weight-bold text-uppercase text-medium-emphasis">
            {{ ui.t.searchFolders }}
          </span>
        </div>

        <div class="pa-2">
          <v-text-field
            v-model="ws.searchQuery"
            placeholder="Enter..."
            density="compact"
            variant="outlined"
            hide-details
            clearable
            prepend-inner-icon="mdi-magnify"
            @keydown.enter="ws.runWorkspaceSearch"
          />
        </div>

        <div class="amd-sidebar-scroll flex-grow-1 px-2">
          <v-progress-linear v-if="ws.searchLoading" indeterminate color="primary" />

          <div
            v-for="fileRes in ws.searchResults"
            :key="fileRes.filePath"
            class="amd-search-group mb-3"
          >
            <div
              class="amd-search-file text-caption font-weight-bold text-truncate px-2 py-1"
              :title="fileRes.filePath"
              @click="openSearchResult(fileRes.filePath)"
              @contextmenu.prevent.stop="openFileContextMenu($event, fileRes.filePath)"
            >
              {{ fileRes.relativePath }}
              <span class="opacity-60 ml-1">({{ fileRes.matches.length }})</span>
            </div>
            <div
              v-for="m in fileRes.matches"
              :key="`${fileRes.filePath}:${m.lineNumber}`"
              class="amd-search-line text-caption px-2 py-1"
              @click="openSearchResult(fileRes.filePath)"
              @contextmenu.prevent.stop="openFileContextMenu($event, fileRes.filePath)"
            >
              <span class="amd-line-num mr-2">{{ m.lineNumber }}</span>
              <span class="text-truncate">{{ m.lineText }}</span>
            </div>
          </div>
        </div>
      </template>

      <!-- RECENT MODE -->
      <template v-else>
        <div class="px-3 py-2 amd-panel-header">
          <span class="text-caption font-weight-bold text-uppercase text-medium-emphasis">
            {{ ui.t.recentFiles }}
          </span>
        </div>

        <div class="amd-sidebar-scroll flex-grow-1 pa-2">
          <div
            v-for="rec in ws.recentFiles"
            :key="rec.id"
            class="amd-recent-item d-flex align-center px-2 py-2 rounded"
            :title="rec.filePath"
            @click="ws.openFile(rec.filePath, rec.lastScrollY)"
            @contextmenu.prevent.stop="openFileContextMenu($event, rec.filePath)"
          >
            <v-icon
              size="15"
              class="mr-2 flex-shrink-0"
              :color="rec.isPinned ? 'primary' : undefined"
            >
              {{ rec.isPinned ? 'mdi-pin' : 'mdi-file-document-outline' }}
            </v-icon>
            <div class="flex-grow-1 overflow-hidden">
              <div class="text-body-2 text-truncate">{{ rec.title }}</div>
              <div class="text-caption text-medium-emphasis text-truncate">
                {{ rec.filePath }}
              </div>
            </div>
            <v-btn
              icon
              size="small"
              :title="rec.isPinned ? 'Unpin' : 'Pin'"
              @click.stop="ws.toggleRecentPin(rec)"
            >
              <v-icon size="15">{{ rec.isPinned ? 'mdi-pin-off' : 'mdi-pin-outline' }}</v-icon>
            </v-btn>
            <v-btn
              icon
              size="small"
              title="Remove"
              @click.stop="ws.removeRecent(rec.id)"
            >
              <v-icon size="15">mdi-close</v-icon>
            </v-btn>
          </div>
        </div>
      </template>
    </div>

    <!-- Custom File Context Menu -->
    <v-menu v-model="ctxMenu" :target="ctxPos" location="bottom start">
      <v-list density="compact" min-width="190">
        <v-list-item v-if="!ctxTarget?.isDir" @click="handleCtxOpen">
          <template #prepend><v-icon size="17">mdi-file-eye-outline</v-icon></template>
          <v-list-item-title>{{ ui.t.openFile }}</v-list-item-title>
        </v-list-item>
        <v-list-item @click="handleCtxShowInExplorer">
          <template #prepend><v-icon size="17">mdi-folder-open-outline</v-icon></template>
          <v-list-item-title>{{ ui.t.showInExplorer }}</v-list-item-title>
        </v-list-item>
        <v-list-item @click="handleCtxCopyPath">
          <template #prepend><v-icon size="17">mdi-content-copy</v-icon></template>
          <v-list-item-title>{{ ui.t.copyPath }}</v-list-item-title>
        </v-list-item>
      </v-list>
    </v-menu>
  </aside>
</template>

<style scoped>
.amd-left-sidebar {
  width: 304px;
  min-width: 304px;
  max-width: 304px;
  flex-shrink: 0;
  border-right: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  background: rgb(var(--v-theme-surface));
  height: 100%;
  overflow: hidden;
}

.amd-activity-rail {
  width: 48px;
  flex-shrink: 0;
  border-right: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  background: rgba(var(--v-theme-surface-variant), 0.35);
}

.amd-rail-btn {
  width: 36px !important;
  height: 36px !important;
  border-radius: 8px !important;
  color: rgba(var(--v-theme-on-surface), 0.68);
}

.amd-rail-btn.active {
  background: rgba(var(--v-theme-primary), 0.16);
  color: rgb(var(--v-theme-primary));
}

.amd-rail-lang-btn {
  min-width: 36px !important;
  height: 28px !important;
  padding: 0 4px !important;
  font-size: 11px !important;
  font-weight: 700 !important;
  border-radius: 6px !important;
}

.amd-panel-header {
  height: 40px;
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.amd-sidebar-scroll {
  overflow-y: auto;
  overflow-x: hidden;
}

.amd-ws-root-row {
  height: 34px;
  margin: 1px 6px;
  border-radius: 6px;
  cursor: pointer;
  user-select: none;
  font-size: 13px;
  color: rgb(var(--v-theme-on-surface));
}

.amd-ws-root-row:hover {
  background: rgba(var(--v-theme-on-surface), 0.06);
}

.amd-ws-actions {
  opacity: 0;
  transition: opacity 0.12s ease;
}

.amd-ws-root-row:hover .amd-ws-actions {
  opacity: 1;
}

.amd-search-file {
  cursor: pointer;
  color: rgb(var(--v-theme-primary));
  border-radius: 4px;
}

.amd-search-file:hover {
  background: rgba(var(--v-theme-on-surface), 0.06);
}

.amd-search-line {
  display: flex;
  cursor: pointer;
  border-radius: 4px;
  color: rgba(var(--v-theme-on-surface), 0.78);
}

.amd-search-line:hover {
  background: rgba(var(--v-theme-on-surface), 0.06);
}

.amd-line-num {
  color: rgb(var(--v-theme-secondary));
  font-family: monospace;
  min-width: 28px;
}

.amd-recent-item {
  cursor: pointer;
}

.amd-recent-item:hover {
  background: rgba(var(--v-theme-on-surface), 0.06);
}
</style>
