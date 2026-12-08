<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useTheme } from 'vuetify'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'
import { useUpdaterStore } from '@/stores/updaterStore'
import type {
  ContentWidthOption,
  DataLocationInfo,
  FontFamilyOption,
  OpenTabState,
  ReadingTheme,
} from '@/types/markdown'

const ui = useUiStore()
const ws = useWorkspaceStore()
const updater = useUpdaterStore()
const vuetifyTheme = useTheme()

const tabCtxMenu = ref(false)
const tabCtxPos = ref<[number, number]>([0, 0])
const tabCtxTarget = ref<OpenTabState | null>(null)
const dataLocation = ref<DataLocationInfo | null>(null)

onMounted(async () => {
  try {
    dataLocation.value = await tauriCommands.getDataLocation()
  } catch {
    // Ignore
  }
})

async function pickDataFolder() {
  const selected = await openDialog({ directory: true, multiple: false })
  if (typeof selected !== 'string') return
  dataLocation.value = await tauriCommands.changeDataLocation(selected)
  ui.showToast(`Đã chuyển nơi lưu dữ liệu sang: ${dataLocation.value.currentDir}`, 'success')
}

async function resetDataFolder() {
  dataLocation.value = await tauriCommands.changeDataLocation(null)
  ui.showToast('Đã khôi phục nơi lưu dữ liệu mặc định', 'info')
}

function openTabContextMenu(event: MouseEvent, tab: OpenTabState) {
  tabCtxTarget.value = tab
  tabCtxPos.value = [event.clientX, event.clientY]
  tabCtxMenu.value = true
}

async function copyTabPath(path: string) {
  await navigator.clipboard.writeText(path)
  ui.showToast('Đã copy đường dẫn file', 'info')
}

const themeOptions: { id: ReadingTheme; label: string; icon: string }[] = [
  { id: 'augustDark', label: 'August Dark', icon: 'mdi-weather-night' },
  { id: 'augustLight', label: 'August Light', icon: 'mdi-white-balance-sunny' },
  { id: 'githubLight', label: 'GitHub Light', icon: 'mdi-github' },
  { id: 'sepia', label: 'Sepia Paper', icon: 'mdi-book-open-page-variant' },
]

const fontOptions: { id: FontFamilyOption; label: string }[] = [
  { id: 'sans', label: 'Sans' },
  { id: 'serif', label: 'Serif' },
  { id: 'mono', label: 'Mono' },
]

const widthOptions: { id: ContentWidthOption; label: string }[] = [
  { id: 'narrow', label: 'Narrow' },
  { id: 'medium', label: 'Medium' },
  { id: 'wide', label: 'Wide' },
  { id: 'full', label: 'Full' },
]

function selectTheme(id: ReadingTheme) {
  vuetifyTheme.global.name.value = id
  ui.updateSetting('theme', id)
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
    ui.showToast('Đã copy Rich Text — dán thẳng vào Word / Google Docs!', 'success')
  } catch (err) {
    ui.showToast(`Copy thất bại: ${err instanceof Error ? err.message : String(err)}`, 'error')
  }
}
</script>

<template>
  <header class="amd-topbar d-flex align-center px-2">
    <v-btn
      icon
      size="small"
      :color="ui.settings.leftSidebarOpen ? 'primary' : undefined"
      title="Toggle Workspace Sidebar (Ctrl+B)"
      @click="ui.updateSetting('leftSidebarOpen', !ui.settings.leftSidebarOpen)"
    >
      <v-icon size="18">mdi-dock-left</v-icon>
    </v-btn>

    <div class="amd-tabs-scroll d-flex align-center flex-grow-1 mx-2">
      <div
        v-for="tab in ws.tabs"
        :key="tab.id"
        class="amd-tab d-flex align-center"
        :class="{ active: tab.id === ws.activeTabId }"
        :title="tab.filePath"
        @click="ws.setActiveTab(tab.id)"
        @auxclick.middle.prevent="ws.closeTab(tab.id)"
        @contextmenu.prevent.stop="openTabContextMenu($event, tab)"
      >
        <span v-if="tab.pendingReviewId" class="amd-review-dot mr-1" title="Waiting for your review" />
        <v-icon size="15" class="mr-1 opacity-75">mdi-language-markdown-outline</v-icon>
        <span class="amd-tab-title text-truncate">{{ tab.fileName }}</span>
        <button
          type="button"
          class="amd-tab-close ml-2"
          title="Close tab (Ctrl+W)"
          @click.stop="ws.closeTab(tab.id)"
        >
          <v-icon size="14">mdi-close</v-icon>
        </button>
      </div>
    </div>

    <div class="d-flex align-center ga-1 flex-shrink-0">
      <v-btn icon size="small" title="Open File (Ctrl+O)" @click="ws.pickAndOpenFile">
        <v-icon size="18">mdi-file-plus-outline</v-icon>
      </v-btn>
      <v-btn icon size="small" title="Open Folder (Ctrl+Shift+O)" @click="ws.pickAndOpenFolder">
        <v-icon size="18">mdi-folder-open-outline</v-icon>
      </v-btn>
      <v-btn icon size="small" title="Quick Open (Ctrl+P)" @click="ui.quickOpenVisible = true">
        <v-icon size="18">mdi-magnify</v-icon>
      </v-btn>
      <v-btn
        icon
        size="small"
        :disabled="!ws.activeTab"
        :color="ui.findOpen ? 'primary' : undefined"
        title="Find in File (Ctrl+F)"
        @click="ui.findOpen = !ui.findOpen"
      >
        <v-icon size="18">mdi-file-find-outline</v-icon>
      </v-btn>

      <!-- Theme Switcher -->
      <v-menu location="bottom end">
        <template #activator="{ props }">
          <v-btn icon size="small" title="Reading Theme" v-bind="props">
            <v-icon size="18">mdi-palette-outline</v-icon>
          </v-btn>
        </template>
        <v-list density="compact" min-width="180">
          <v-list-item
            v-for="item in themeOptions"
            :key="item.id"
            :active="ui.settings.theme === item.id"
            color="primary"
            @click="selectTheme(item.id)"
          >
            <template #prepend>
              <v-icon size="18">{{ item.icon }}</v-icon>
            </template>
            <v-list-item-title>{{ item.label }}</v-list-item-title>
          </v-list-item>
        </v-list>
      </v-menu>

      <!-- Typography & Reading Settings -->
      <v-menu :close-on-content-click="false" location="bottom end">
        <template #activator="{ props }">
          <v-btn icon size="small" title="Typography & Display" v-bind="props">
            <v-icon size="18">mdi-format-size</v-icon>
          </v-btn>
        </template>
        <v-card width="290" class="pa-3" elevation="6">
          <div class="text-caption font-weight-bold mb-2 text-medium-emphasis">
            TYPOGRAPHY
          </div>
          <v-btn-toggle
            :model-value="ui.settings.fontFamily"
            mandatory
            density="compact"
            color="primary"
            class="mb-3 w-100"
            @update:model-value="ui.updateSetting('fontFamily', $event)"
          >
            <v-btn
              v-for="f in fontOptions"
              :key="f.id"
              :value="f.id"
              size="small"
              class="flex-grow-1"
            >
              {{ f.label }}
            </v-btn>
          </v-btn-toggle>

          <div class="d-flex justify-space-between text-caption mb-1">
            <span>Font Size</span>
            <span>{{ ui.settings.fontSize }}px</span>
          </div>
          <v-slider
            :model-value="ui.settings.fontSize"
            :min="13"
            :max="22"
            :step="1"
            density="compact"
            hide-details
            color="primary"
            class="mb-2"
            @update:model-value="ui.updateSetting('fontSize', $event)"
          />

          <div class="d-flex justify-space-between text-caption mb-1">
            <span>Line Height</span>
            <span>{{ ui.settings.lineHeight.toFixed(1) }}</span>
          </div>
          <v-slider
            :model-value="ui.settings.lineHeight"
            :min="1.4"
            :max="2.0"
            :step="0.1"
            density="compact"
            hide-details
            color="primary"
            class="mb-3"
            @update:model-value="ui.updateSetting('lineHeight', $event)"
          />

          <div class="text-caption font-weight-bold mb-1 text-medium-emphasis">
            READING WIDTH
          </div>
          <v-btn-toggle
            :model-value="ui.settings.contentWidth"
            mandatory
            density="compact"
            color="primary"
            class="mb-3 w-100"
            @update:model-value="ui.updateSetting('contentWidth', $event)"
          >
            <v-btn
              v-for="w in widthOptions"
              :key="w.id"
              :value="w.id"
              size="x-small"
              class="flex-grow-1"
            >
              {{ w.label }}
            </v-btn>
          </v-btn-toggle>

          <v-switch
            :model-value="ui.settings.showFrontmatter"
            label="Show YAML Frontmatter"
            density="compact"
            hide-details
            color="primary"
            @update:model-value="ui.updateSetting('showFrontmatter', Boolean($event))"
          />
          <v-switch
            :model-value="ui.settings.showLineNumbers"
            label="Code Line Numbers"
            density="compact"
            hide-details
            color="primary"
            @update:model-value="ui.updateSetting('showLineNumbers', Boolean($event))"
          />

          <v-divider class="my-2" />
          <div class="text-caption font-weight-bold mb-1 text-medium-emphasis">
            DATA STORAGE (SQLITE)
          </div>
          <div
            v-if="dataLocation"
            class="text-caption text-medium-emphasis text-truncate mb-2"
            :title="dataLocation.currentDir"
          >
            {{ dataLocation.currentDir }}
          </div>
          <div class="d-flex ga-2">
            <v-btn size="x-small" variant="tonal" color="primary" class="flex-grow-1" @click="pickDataFolder">
              Đổi thư mục lưu...
            </v-btn>
            <v-btn
              v-if="dataLocation?.isCustom"
              size="x-small"
              variant="text"
              @click="resetDataFolder"
            >
              Mặc định
            </v-btn>
          </div>
        </v-card>
      </v-menu>

      <!-- Export Menu -->
      <v-menu location="bottom end">
        <template #activator="{ props }">
          <v-btn
            icon
            size="small"
            :disabled="!ws.activeTab"
            title="Export Document"
            v-bind="props"
          >
            <v-icon size="18">mdi-export-variant</v-icon>
          </v-btn>
        </template>
        <v-list density="compact" min-width="210">
          <v-list-item @click="copyRichText">
            <template #prepend>
              <v-icon size="18">mdi-content-copy</v-icon>
            </template>
            <v-list-item-title>Copy Rich Text (Word/Docs)</v-list-item-title>
          </v-list-item>
          <v-list-item @click="ws.exportActiveToHtml">
            <template #prepend>
              <v-icon size="18">mdi-language-html5</v-icon>
            </template>
            <v-list-item-title>Export HTML</v-list-item-title>
          </v-list-item>
          <v-list-item @click="handlePrintPdf">
            <template #prepend>
              <v-icon size="18">mdi-file-pdf-box</v-icon>
            </template>
            <v-list-item-title>Print / Save PDF</v-list-item-title>
          </v-list-item>
        </v-list>
      </v-menu>

      <v-btn
        icon
        size="small"
        :disabled="ws.tabs.length === 0"
        :color="ws.splitTab ? 'primary' : undefined"
        title="Split View (Đọc song song 2 tài liệu)"
        @click="ws.toggleSplitView"
      >
        <v-icon size="18">mdi-view-split-vertical</v-icon>
      </v-btn>

      <v-btn
        icon
        size="small"
        :disabled="!ws.activeTab"
        :color="ws.activeTab?.editMode ? 'primary' : undefined"
        title="Quick Edit (Ctrl+E)"
        @click="ws.activeTab && (ws.activeTab.editMode = !ws.activeTab.editMode)"
      >
        <v-icon size="18">mdi-pencil-outline</v-icon>
      </v-btn>

      <v-btn
        icon
        size="small"
        title="Connect AI Agents (MCP)"
        @click="ui.agentConnectVisible = true"
      >
        <v-icon size="18">mdi-robot-outline</v-icon>
      </v-btn>

      <v-btn
        icon
        size="small"
        :loading="updater.checking"
        :color="updater.availableUpdate ? 'primary' : undefined"
        :title="updater.availableUpdate ? `Update v${updater.availableUpdate.version} available` : 'Check for Updates'"
        @click="updater.availableUpdate ? (updater.dialogVisible = true) : updater.checkForUpdate(false)"
      >
        <v-badge
          v-if="updater.availableUpdate"
          dot
          color="primary"
        >
          <v-icon size="18">mdi-update</v-icon>
        </v-badge>
        <v-icon v-else size="18">mdi-update</v-icon>
      </v-btn>

      <v-btn
        icon
        size="small"
        :color="ui.settings.rightSidebarOpen ? 'primary' : undefined"
        title="Toggle Outline (TOC)"
        @click="ui.updateSetting('rightSidebarOpen', !ui.settings.rightSidebarOpen)"
      >
        <v-icon size="18">mdi-dock-right</v-icon>
      </v-btn>
    </div>

    <v-menu v-model="tabCtxMenu" :target="tabCtxPos" location="bottom start">
      <v-list density="compact" min-width="190">
        <v-list-item
          v-if="tabCtxTarget"
          @click="ws.openInSplit(tabCtxTarget.id)"
        >
          <template #prepend>
            <v-icon size="17">mdi-view-split-vertical</v-icon>
          </template>
          <v-list-item-title>Mở ở Split View</v-list-item-title>
        </v-list-item>
        <v-list-item
          v-if="tabCtxTarget"
          @click="tauriCommands.showInExplorer(tabCtxTarget.filePath)"
        >
          <template #prepend>
            <v-icon size="17">mdi-folder-open-outline</v-icon>
          </template>
          <v-list-item-title>Show in Explorer</v-list-item-title>
        </v-list-item>
        <v-list-item
          v-if="tabCtxTarget"
          @click="copyTabPath(tabCtxTarget.filePath)"
        >
          <template #prepend>
            <v-icon size="17">mdi-content-copy</v-icon>
          </template>
          <v-list-item-title>Copy File Path</v-list-item-title>
        </v-list-item>
        <v-list-item
          v-if="tabCtxTarget"
          @click="ws.closeTab(tabCtxTarget.id)"
        >
          <template #prepend>
            <v-icon size="17">mdi-close</v-icon>
          </template>
          <v-list-item-title>Đóng Tab</v-list-item-title>
        </v-list-item>
      </v-list>
    </v-menu>
  </header>
</template>

<style scoped>
.amd-topbar {
  height: 44px;
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  background: rgb(var(--v-theme-surface));
  user-select: none;
}

.amd-tabs-scroll {
  overflow-x: auto;
  overflow-y: hidden;
  scrollbar-width: none;
  gap: 4px;
}
.amd-tabs-scroll::-webkit-scrollbar {
  display: none;
}

.amd-tab {
  height: 30px;
  max-width: 220px;
  min-width: 110px;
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
  width: 18px;
  height: 18px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: inherit;
  opacity: 0.6;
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
