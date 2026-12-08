<script setup lang="ts">
import { ref, watch } from 'vue'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'
import { useUpdaterStore } from '@/stores/updaterStore'
import type {
  ContentWidthOption,
  DataLocationInfo,
  FontFamilyOption,
  ReadingTheme,
} from '@/types/markdown'

const ui = useUiStore()
const updater = useUpdaterStore()

const dataLocation = ref<DataLocationInfo | null>(null)

const themeOptions: { id: ReadingTheme; labelVi: string; labelEn: string }[] = [
  { id: 'system', labelVi: 'Theo Windows (Tự động)', labelEn: 'Follow Windows (Auto)' },
  { id: 'augustDark', labelVi: 'August Dark', labelEn: 'August Dark' },
  { id: 'augustLight', labelVi: 'August Light', labelEn: 'August Light' },
  { id: 'githubLight', labelVi: 'GitHub Light', labelEn: 'GitHub Light' },
  { id: 'sepia', labelVi: 'Sepia Paper', labelEn: 'Sepia Paper' },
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

async function loadStorageInfo() {
  try {
    dataLocation.value = await tauriCommands.getDataLocation()
  } catch {
    // Ignore
  }
}

async function pickDataFolder() {
  const selected = await openDialog({ directory: true, multiple: false })
  if (typeof selected !== 'string') return
  dataLocation.value = await tauriCommands.changeDataLocation(selected)
  ui.showToast(`${dataLocation.value.currentDir}`, 'success')
}

async function resetDataFolder() {
  dataLocation.value = await tauriCommands.changeDataLocation(null)
  ui.showToast(dataLocation.value.currentDir, 'info')
}

watch(
  () => ui.settingsVisible,
  (open) => {
    if (open) loadStorageInfo()
  },
)
</script>

<template>
  <v-dialog v-model="ui.settingsVisible" max-width="640">
    <v-card class="pa-4" elevation="12">
      <div class="d-flex align-center justify-space-between mb-3">
        <div class="d-flex align-center ga-2">
          <v-icon color="primary">mdi-cog-outline</v-icon>
          <span class="text-h6 font-weight-bold">{{ ui.t.settings }}</span>
        </div>
        <v-btn icon size="small" @click="ui.settingsVisible = false">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </div>

      <v-tabs v-model="ui.settingsTab" color="primary" density="comfortable" class="mb-4">
        <v-tab value="appearance">{{ ui.t.settingsAppearance }}</v-tab>
        <v-tab value="storage">{{ ui.t.settingsStorage }}</v-tab>
        <v-tab value="security">{{ ui.t.settingsSecurity }}</v-tab>
      </v-tabs>

      <v-window v-model="ui.settingsTab">
        <!-- APPEARANCE TAB -->
        <v-window-item value="appearance">
          <div class="d-flex align-center justify-space-between mb-4">
            <span class="text-body-2 font-weight-medium">{{ ui.t.language }}</span>
            <v-btn-toggle
              :model-value="ui.settings.language"
              mandatory
              density="compact"
              color="primary"
              @update:model-value="ui.updateSetting('language', $event)"
            >
              <v-btn value="vi" size="small">Tiếng Việt</v-btn>
              <v-btn value="en" size="small">English</v-btn>
            </v-btn-toggle>
          </div>

          <div class="mb-4">
            <div class="text-body-2 font-weight-medium mb-2">{{ ui.t.themeLabel }}</div>
            <v-select
              :model-value="ui.settings.theme"
              :items="themeOptions"
              :item-title="ui.settings.language === 'vi' ? 'labelVi' : 'labelEn'"
              item-value="id"
              density="compact"
              variant="outlined"
              hide-details
              @update:model-value="ui.updateSetting('theme', $event)"
            />
          </div>

          <div class="mb-4">
            <div class="text-body-2 font-weight-medium mb-2">{{ ui.t.fontFamily }}</div>
            <v-btn-toggle
              :model-value="ui.settings.fontFamily"
              mandatory
              density="compact"
              color="primary"
              class="w-100"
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
          </div>

          <div class="d-flex justify-space-between text-body-2 mb-1">
            <span>{{ ui.t.fontSize }}</span>
            <span class="font-weight-bold">{{ ui.settings.fontSize }}px</span>
          </div>
          <v-slider
            :model-value="ui.settings.fontSize"
            :min="13"
            :max="22"
            :step="1"
            density="compact"
            hide-details
            color="primary"
            class="mb-3"
            @update:model-value="ui.updateSetting('fontSize', $event)"
          />

          <div class="d-flex justify-space-between text-body-2 mb-1">
            <span>{{ ui.t.lineHeight }}</span>
            <span class="font-weight-bold">{{ ui.settings.lineHeight.toFixed(1) }}</span>
          </div>
          <v-slider
            :model-value="ui.settings.lineHeight"
            :min="1.4"
            :max="2.0"
            :step="0.1"
            density="compact"
            hide-details
            color="primary"
            class="mb-4"
            @update:model-value="ui.updateSetting('lineHeight', $event)"
          />

          <div class="mb-3">
            <div class="text-body-2 font-weight-medium mb-2">{{ ui.t.readingWidth }}</div>
            <v-btn-toggle
              :model-value="ui.settings.contentWidth"
              mandatory
              density="compact"
              color="primary"
              class="w-100"
              @update:model-value="ui.updateSetting('contentWidth', $event)"
            >
              <v-btn
                v-for="w in widthOptions"
                :key="w.id"
                :value="w.id"
                size="small"
                class="flex-grow-1"
              >
                {{ w.label }}
              </v-btn>
            </v-btn-toggle>
          </div>

          <v-switch
            :model-value="ui.settings.showFrontmatter"
            :label="ui.t.showFrontmatter"
            density="compact"
            hide-details
            color="primary"
            @update:model-value="ui.updateSetting('showFrontmatter', Boolean($event))"
          />
          <v-switch
            :model-value="ui.settings.showLineNumbers"
            :label="ui.t.showLineNumbers"
            density="compact"
            hide-details
            color="primary"
            @update:model-value="ui.updateSetting('showLineNumbers', Boolean($event))"
          />
        </v-window-item>

        <!-- STORAGE TAB -->
        <v-window-item value="storage">
          <div class="text-body-2 font-weight-bold mb-2">{{ ui.t.dataFolderTitle }}</div>
          <div class="amd-storage-box pa-3 rounded mb-3 text-body-2">
            {{ dataLocation?.currentDir ?? '...' }}
          </div>
          <div class="d-flex ga-2 mb-4">
            <v-btn color="primary" variant="tonal" size="small" @click="pickDataFolder">
              {{ ui.t.changeFolder }}
            </v-btn>
            <v-btn
              v-if="dataLocation?.isCustom"
              variant="text"
              size="small"
              @click="resetDataFolder"
            >
              {{ ui.t.resetDefault }}
            </v-btn>
          </div>

          <v-divider class="my-3" />
          <v-switch
            :model-value="ui.settings.accentInsensitiveSearch"
            :label="ui.t.accentInsensitive + ' (Tìm kiếm tiếng Việt không dấu)'"
            density="compact"
            hide-details
            color="primary"
            @update:model-value="ui.updateSetting('accentInsensitiveSearch', Boolean($event))"
          />
        </v-window-item>

        <!-- SECURITY & UPDATES TAB -->
        <v-window-item value="security">
          <v-switch
            :model-value="ui.settings.securityGuard"
            :label="ui.t.securityGuardLabel"
            density="compact"
            hide-details
            color="primary"
            class="mb-2"
            @update:model-value="ui.updateSetting('securityGuard', Boolean($event))"
          />
          <p class="text-caption text-medium-emphasis mb-4">
            {{ ui.t.securityGuardDesc }}
          </p>

          <v-divider class="my-3" />
          <div class="d-flex align-center justify-space-between">
            <div>
              <div class="text-body-2 font-weight-medium">{{ ui.t.versionLabel }}</div>
              <div class="text-caption text-medium-emphasis">August Md v1.4.2</div>
            </div>
            <v-btn
              color="primary"
              variant="tonal"
              size="small"
              :loading="updater.checking"
              prepend-icon="mdi-update"
              @click="updater.checkForUpdate(false)"
            >
              {{ ui.t.checkUpdates }}
            </v-btn>
          </div>
        </v-window-item>
      </v-window>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.amd-storage-box {
  background: rgb(var(--v-theme-surface-variant));
  border: 1px solid rgba(var(--v-border-color), 0.2);
  word-break: break-all;
  font-family: 'Cascadia Code', Consolas, monospace;
}
</style>
