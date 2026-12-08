<script setup lang="ts">
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'

const ui = useUiStore()
const ws = useWorkspaceStore()
</script>

<template>
  <div class="amd-welcome d-flex flex-column align-center justify-center flex-grow-1 pa-8">
    <div class="amd-welcome-card text-center">
      <div class="amd-logo-badge mx-auto mb-4">M</div>
      <h1 class="text-h4 font-weight-bold mb-2">August Md</h1>
      <p class="text-body-2 text-medium-emphasis mb-6">
        {{ ui.t.welcomeSubtitle }}
      </p>

      <div class="d-flex justify-center ga-3 mb-8 flex-wrap">
        <v-btn
          color="primary"
          variant="flat"
          size="large"
          prepend-icon="mdi-file-plus-outline"
          @click="ws.pickAndOpenFile"
        >
          {{ ui.t.openFile }}
        </v-btn>
        <v-btn
          color="secondary"
          variant="tonal"
          size="large"
          prepend-icon="mdi-folder-open-outline"
          @click="ws.pickAndOpenFolder"
        >
          {{ ui.t.openFolder }}
        </v-btn>
        <v-btn
          variant="outlined"
          size="large"
          prepend-icon="mdi-play-circle-outline"
          @click="ws.openDemoDocument"
        >
          {{ ui.t.openDemo }}
        </v-btn>
      </div>

      <div class="amd-shortcuts text-caption text-medium-emphasis mb-6">
        <span><kbd>Ctrl+O</kbd> {{ ui.t.openFile }}</span>
        <span><kbd>Ctrl+Shift+O</kbd> {{ ui.t.openFolder }}</span>
        <span><kbd>Ctrl+P</kbd> {{ ui.t.quickOpen }}</span>
        <span><kbd>Ctrl+F</kbd> {{ ui.t.findInFile }}</span>
      </div>

      <div v-if="ws.recentFiles.length > 0" class="text-left">
        <div class="text-caption font-weight-bold text-uppercase mb-2 text-medium-emphasis">
          {{ ui.t.recentFiles }}
        </div>
        <v-list density="compact" class="rounded-lg border">
          <v-list-item
            v-for="rec in ws.recentFiles.slice(0, 6)"
            :key="rec.id"
            @click="ws.openFile(rec.filePath, rec.lastScrollY)"
          >
            <template #prepend>
              <v-icon size="18" :color="rec.isPinned ? 'primary' : undefined">
                {{ rec.isPinned ? 'mdi-pin' : 'mdi-language-markdown-outline' }}
              </v-icon>
            </template>
            <v-list-item-title>{{ rec.title }}</v-list-item-title>
            <v-list-item-subtitle class="text-truncate">{{ rec.filePath }}</v-list-item-subtitle>
          </v-list-item>
        </v-list>
      </div>
    </div>
  </div>
</template>

<style scoped>
.amd-welcome {
  background: rgb(var(--v-theme-background));
  overflow-y: auto;
}

.amd-welcome-card {
  max-width: 620px;
  width: 100%;
}

.amd-logo-badge {
  width: 64px;
  height: 64px;
  border-radius: 16px;
  background: rgb(var(--v-theme-surface));
  border: 2px solid rgb(var(--v-theme-primary));
  color: rgb(var(--v-theme-primary));
  font-size: 32px;
  font-weight: 800;
  display: flex;
  align-items: center;
  justify-content: center;
}

.amd-shortcuts {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 14px;
}

kbd {
  padding: 2px 6px;
  border-radius: 4px;
  border: 1px solid rgba(var(--v-border-color), 0.3);
  background: rgb(var(--v-theme-surface));
  font-family: monospace;
  font-size: 11px;
}
</style>
