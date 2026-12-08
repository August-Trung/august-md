<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useWorkspaceStore } from '@/stores/workspaceStore'

const ws = useWorkspaceStore()
const tocScrollRef = ref<HTMLElement | null>(null)

const emit = defineEmits<{
  jumpToHeading: [id: string]
}>()

const toc = computed(() => ws.activeTab?.parsed?.toc ?? [])
const stats = computed(() => ws.activeTab?.parsed?.stats ?? null)

watch(
  () => ws.activeHeadingId,
  async () => {
    await nextTick()
    const activeEl = tocScrollRef.value?.querySelector('.amd-toc-item.active')
    activeEl?.scrollIntoView({ block: 'nearest' })
  },
)

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}
</script>

<template>
  <aside class="amd-right-sidebar d-flex flex-column">
    <div class="px-3 py-2 text-caption font-weight-bold text-uppercase amd-toc-header">
      Table of Contents
    </div>

    <div ref="tocScrollRef" class="amd-toc-scroll flex-grow-1 px-2 py-2">
      <div
        v-if="toc.length === 0"
        class="pa-3 text-caption text-medium-emphasis"
      >
        No headings found in this document.
      </div>

      <div
        v-for="item in toc"
        :key="item.id"
        class="amd-toc-item text-truncate"
        :class="{ active: ws.activeHeadingId === item.id }"
        :style="{ paddingLeft: `${(item.level - 1) * 12 + 10}px` }"
        :title="item.text"
        @click="emit('jumpToHeading', item.id)"
      >
        {{ item.text }}
      </div>
    </div>

    <div v-if="stats" class="amd-doc-stats pa-3 text-caption">
      <div class="d-flex justify-space-between mb-1">
        <span class="text-medium-emphasis">Words</span>
        <span class="font-weight-medium">{{ stats.words.toLocaleString() }}</span>
      </div>
      <div class="d-flex justify-space-between mb-1">
        <span class="text-medium-emphasis">Reading time</span>
        <span class="font-weight-medium">~{{ stats.readingMinutes }} min</span>
      </div>
      <div class="d-flex justify-space-between mb-1">
        <span class="text-medium-emphasis">Lines</span>
        <span class="font-weight-medium">{{ stats.lines.toLocaleString() }}</span>
      </div>
      <div class="d-flex justify-space-between">
        <span class="text-medium-emphasis">Size</span>
        <span class="font-weight-medium">{{ formatBytes(stats.sizeBytes) }}</span>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.amd-right-sidebar {
  width: 250px;
  min-width: 220px;
  border-left: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  background: rgb(var(--v-theme-surface));
  height: 100%;
  overflow: hidden;
}

.amd-toc-header {
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.amd-toc-scroll {
  overflow-y: auto;
}

.amd-toc-item {
  padding: 5px 10px;
  border-radius: 5px;
  font-size: 12.5px;
  cursor: pointer;
  color: rgba(var(--v-theme-on-surface), 0.75);
  transition: background 0.12s ease, color 0.12s ease;
}

.amd-toc-item:hover {
  background: rgba(var(--v-theme-on-surface), 0.06);
  color: rgb(var(--v-theme-on-surface));
}

.amd-toc-item.active {
  background: rgba(var(--v-theme-primary), 0.14);
  color: rgb(var(--v-theme-primary));
  font-weight: 600;
}

.amd-doc-stats {
  border-top: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  background: rgba(var(--v-theme-surface-variant), 0.5);
}
</style>
