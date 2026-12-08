<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'
import type { ReviewTag } from '@/types/markdown'

const ui = useUiStore()
const ws = useWorkspaceStore()
const tocScrollRef = ref<HTMLElement | null>(null)
const clearConfirmOpen = ref(false)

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

function tagColor(tag: ReviewTag): string {
  switch (tag) {
    case 'FIX':
      return 'error'
    case 'CUT':
      return 'warning'
    case 'CLARIFY':
      return 'info'
    case 'NOTE':
      return 'secondary'
  }
}

function tagLabel(tag: ReviewTag): string {
  switch (tag) {
    case 'FIX':
      return 'Sửa lại'
    case 'CUT':
      return 'Cắt bỏ'
    case 'CLARIFY':
      return 'Làm rõ'
    case 'NOTE':
      return 'Ghi chú'
  }
}

async function copyPromptForAgent() {
  const prompt = ws.buildReviewPrompt()
  if (!prompt) return
  await navigator.clipboard.writeText(prompt)
  ui.showToast('Đã copy Review Prompt — dán thẳng vào Agent!', 'success')
}

async function confirmClearAll() {
  clearConfirmOpen.value = false
  await ws.clearReviewComments()
  ui.showToast('Đã xóa toàn bộ ghi chú Review', 'info')
}
</script>

<template>
  <aside class="amd-right-sidebar d-flex flex-column">
    <div class="amd-right-tabs d-flex align-center px-2 py-1 ga-2">
      <v-btn
        size="small"
        class="flex-grow-1"
        :variant="ws.rightMode === 'toc' ? 'tonal' : 'text'"
        :color="ws.rightMode === 'toc' ? 'primary' : undefined"
        @click="ws.rightMode = 'toc'"
      >
        {{ ui.t.outline }}
      </v-btn>
      <v-btn
        size="small"
        class="flex-grow-1"
        :variant="ws.rightMode === 'review' ? 'tonal' : 'text'"
        :color="ws.rightMode === 'review' ? 'primary' : undefined"
        @click="ws.rightMode = 'review'"
      >
        {{ ui.t.notes }} ({{ ws.reviewComments.length }})
      </v-btn>
    </div>

    <!-- OUTLINE MODE -->
    <template v-if="ws.rightMode === 'toc'">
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
    </template>

    <!-- REVIEW COMMENTS MODE -->
    <template v-else>
      <div
        v-if="ws.reviewComments.length > 0"
        class="pa-2 d-flex flex-column ga-2 amd-review-actions"
      >
        <v-btn
          color="primary"
          variant="flat"
          size="small"
          block
          prepend-icon="mdi-content-copy"
          @click="copyPromptForAgent"
        >
          {{ ui.t.copyPromptForAgent }}
        </v-btn>
        <v-btn
          color="error"
          variant="text"
          size="small"
          @click="clearConfirmOpen = true"
        >
          {{ ui.t.clearAllNotes }}
        </v-btn>
      </div>

      <div class="amd-toc-scroll flex-grow-1 pa-2">
        <div
          v-if="ws.reviewComments.length === 0"
          class="pa-4 text-center text-caption text-medium-emphasis"
        >
          Highlight any text in the document and click <strong>Review Note</strong> to annotate plans or specs for your AI agent.
        </div>

        <div
          v-for="c in ws.reviewComments"
          :key="c.id"
          class="amd-comment-card pa-2 mb-2 rounded"
        >
          <div class="d-flex align-center justify-space-between mb-1">
            <v-chip size="small" :color="tagColor(c.tag)" variant="flat">
              {{ tagLabel(c.tag) }}
            </v-chip>
            <v-btn
              icon
              size="x-small"
              title="Delete note"
              @click="ws.deleteReviewComment(c.id)"
            >
              <v-icon size="13">mdi-close</v-icon>
            </v-btn>
          </div>
          <div
            v-if="c.headingText"
            class="text-caption text-medium-emphasis text-truncate mb-1"
          >
            {{ c.headingText }}
          </div>
          <div class="amd-comment-quote text-caption pa-1 mb-1">
            "{{ c.selectedText }}"
          </div>
          <div class="text-body-2">{{ c.commentText }}</div>
        </div>
      </div>
    </template>

    <v-dialog v-model="clearConfirmOpen" max-width="380">
      <v-card class="pa-4">
        <div class="text-subtitle-1 font-weight-bold mb-2">Clear all review notes?</div>
        <div class="text-body-2 text-medium-emphasis mb-4">
          This will permanently remove all {{ ws.reviewComments.length }} review notes for this file.
        </div>
        <div class="d-flex justify-end ga-2">
          <v-btn variant="text" @click="clearConfirmOpen = false">Cancel</v-btn>
          <v-btn color="error" variant="flat" @click="confirmClearAll">Clear All</v-btn>
        </div>
      </v-card>
    </v-dialog>
  </aside>
</template>

<style scoped>
.amd-right-sidebar {
  width: 265px;
  min-width: 265px;
  max-width: 265px;
  flex-shrink: 0;
  border-left: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
  background: rgb(var(--v-theme-surface));
  height: 100%;
  overflow: hidden;
}

.amd-right-tabs {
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

.amd-review-actions {
  border-bottom: 1px solid rgba(var(--v-border-color), var(--v-border-opacity));
}

.amd-comment-card {
  background: rgb(var(--v-theme-surface-variant));
  border: 1px solid rgba(var(--v-border-color), 0.16);
}

.amd-comment-quote {
  border-left: 2px solid rgb(var(--v-theme-primary));
  padding-left: 6px;
  opacity: 0.8;
  font-style: italic;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
</style>
