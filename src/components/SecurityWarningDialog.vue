<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'

const ui = useUiStore()
const ws = useWorkspaceStore()

const choice = ref<'block' | 'trust'>('block')

const findings = computed(() => ws.activeTab?.parsed?.securityFindings ?? [])

watch(
  () => ui.securityWarningVisible,
  (open) => {
    if (open) {
      choice.value = ws.activeTab?.trustUnsafeHtml ? 'trust' : 'block'
    }
  },
)

function applyDecision() {
  if (ws.activeTab) {
    ws.activeTab.trustUnsafeHtml = choice.value === 'trust'
    ws.activeTab.securityDismissed = true
  }
  ui.securityWarningVisible = false
}

function openSecuritySettings() {
  ui.securityWarningVisible = false
  ui.openSettings('security')
}
</script>

<template>
  <v-dialog v-model="ui.securityWarningVisible" max-width="600">
    <v-card class="pa-5" elevation="12">
      <div class="d-flex align-center ga-3 mb-3">
        <v-avatar color="warning" variant="tonal" size="42">
          <v-icon>mdi-shield-alert-outline</v-icon>
        </v-avatar>
        <div>
          <div class="text-h6 font-weight-bold">{{ ui.t.securityBlockedTitle }}</div>
          <div class="text-caption text-medium-emphasis">
            {{ ui.t.securityBlockedSubtitle }}
          </div>
        </div>
      </div>

      <div class="amd-findings-list pa-2 rounded mb-4">
        <div
          v-for="(item, idx) in findings"
          :key="idx"
          class="amd-finding-item pa-2 mb-2 rounded"
        >
          <div class="d-flex align-center ga-2 mb-1">
            <v-chip size="small" color="warning" variant="flat">{{ item.kind }}</v-chip>
            <span class="text-caption font-weight-medium">{{ item.reason }}</span>
          </div>
          <pre class="amd-finding-snippet text-caption">{{ item.snippet }}</pre>
        </div>
      </div>

      <v-radio-group v-model="choice" density="compact" hide-details class="mb-4">
        <v-radio value="block" :label="ui.t.securityKeepBlocking" color="primary" />
        <v-radio value="trust" :label="ui.t.securityTrustFile" color="warning" />
      </v-radio-group>

      <div class="d-flex align-center justify-space-between">
        <v-btn size="small" variant="text" @click="openSecuritySettings">
          {{ ui.t.securityOpenSettings }}
        </v-btn>
        <v-btn size="small" color="primary" variant="flat" @click="applyDecision">
          {{ ui.t.securityUnderstand }}
        </v-btn>
      </div>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.amd-findings-list {
  max-height: 220px;
  overflow-y: auto;
  background: rgb(var(--v-theme-background));
  border: 1px solid rgba(var(--v-border-color), 0.2);
}

.amd-finding-item {
  background: rgb(var(--v-theme-surface));
  border: 1px solid rgba(var(--v-border-color), 0.14);
}

.amd-finding-snippet {
  margin: 0;
  white-space: pre-wrap;
  word-break: break-all;
  opacity: 0.85;
  font-family: 'Cascadia Code', Consolas, monospace;
}
</style>
