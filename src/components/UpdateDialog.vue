<script setup lang="ts">
import { computed } from 'vue'
import { useUpdaterStore } from '@/stores/updaterStore'

const updater = useUpdaterStore()

const formattedSize = computed(() => {
  if (!updater.totalBytes) return ''
  const mb = updater.totalBytes / (1024 * 1024)
  const dlMb = updater.downloadedBytes / (1024 * 1024)
  return `${dlMb.toFixed(1)} / ${mb.toFixed(1)} MB`
})
</script>

<template>
  <v-dialog
    v-model="updater.dialogVisible"
    :persistent="updater.downloading"
    max-width="480"
  >
    <v-card class="pa-4" elevation="10">
      <div class="d-flex align-center ga-3 mb-3">
        <v-avatar color="primary" variant="tonal" size="40">
          <v-icon>mdi-update</v-icon>
        </v-avatar>
        <div>
          <div class="text-subtitle-1 font-weight-bold">
            Có phiên bản mới: v{{ updater.availableUpdate?.version }}
          </div>
          <div class="text-caption text-medium-emphasis">
            Phiên bản hiện tại: v{{ updater.availableUpdate?.currentVersion }}
          </div>
        </div>
      </div>

      <div
        v-if="updater.availableUpdate?.body"
        class="amd-release-notes pa-3 rounded mb-4 text-body-2"
      >
        {{ updater.availableUpdate.body }}
      </div>

      <div v-if="updater.downloading" class="mb-4">
        <div class="d-flex justify-space-between text-caption mb-1">
          <span>{{ updater.statusText }}</span>
          <span>{{ formattedSize }} ({{ updater.progressPercent }}%)</span>
        </div>
        <v-progress-linear
          :model-value="updater.progressPercent"
          :indeterminate="updater.totalBytes === 0"
          color="primary"
          height="8"
          rounded
        />
      </div>

      <div class="d-flex justify-end ga-2">
        <v-btn
          variant="text"
          :disabled="updater.downloading"
          @click="updater.dialogVisible = false"
        >
          Để sau
        </v-btn>
        <v-btn
          color="primary"
          variant="flat"
          :loading="updater.downloading"
          prepend-icon="mdi-download"
          @click="updater.installAndRestart"
        >
          Cập nhật &amp; Khởi động lại
        </v-btn>
      </div>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.amd-release-notes {
  max-height: 180px;
  overflow-y: auto;
  white-space: pre-wrap;
  background: rgb(var(--v-theme-surface-variant));
  border: 1px solid rgba(var(--v-border-color), 0.18);
}
</style>
