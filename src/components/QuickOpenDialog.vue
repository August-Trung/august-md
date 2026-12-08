<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'

const ui = useUiStore()
const ws = useWorkspaceStore()

const query = ref('')
const selectedIndex = ref(0)

interface QuickItem {
  name: string
  path: string
  badge: string
}

const candidates = computed<QuickItem[]>(() => {
  const seen = new Set<string>()
  const list: QuickItem[] = []

  for (const path of ws.allWorkspaceFilePaths) {
    const key = path.toLowerCase()
    if (seen.has(key)) continue
    seen.add(key)
    const name = path.split(/[\\/]/).pop() ?? path
    list.push({ name, path, badge: 'Workspace' })
  }

  for (const rec of ws.recentFiles) {
    const key = rec.filePath.toLowerCase()
    if (seen.has(key)) continue
    seen.add(key)
    const name = rec.filePath.split(/[\\/]/).pop() ?? rec.filePath
    list.push({ name, path: rec.filePath, badge: rec.isPinned ? 'Pinned' : 'Recent' })
  }

  const q = query.value.trim().toLowerCase()
  if (!q) return list.slice(0, 30)
  return list
    .filter(
      (item) =>
        item.name.toLowerCase().includes(q) || item.path.toLowerCase().includes(q),
    )
    .slice(0, 30)
})

watch(
  () => ui.quickOpenVisible,
  (visible) => {
    if (visible) {
      query.value = ''
      selectedIndex.value = 0
    }
  },
)

watch(candidates, () => {
  selectedIndex.value = 0
})

async function openSelected(path?: string) {
  const target = path ?? candidates.value[selectedIndex.value]?.path
  if (!target) return
  ui.quickOpenVisible = false
  await ws.openFile(target)
}

function moveSelection(delta: number) {
  if (candidates.value.length === 0) return
  selectedIndex.value =
    (selectedIndex.value + delta + candidates.value.length) %
    candidates.value.length
}
</script>

<template>
  <v-dialog v-model="ui.quickOpenVisible" max-width="600" location="top">
    <v-card class="mt-12" elevation="12">
      <div class="pa-3">
        <v-text-field
          v-model="query"
          autofocus
          placeholder="Type a file name or path to open..."
          density="compact"
          variant="outlined"
          hide-details
          prepend-inner-icon="mdi-magnify"
          @keydown.down.prevent="moveSelection(1)"
          @keydown.up.prevent="moveSelection(-1)"
          @keydown.enter.prevent="openSelected()"
        />
      </div>

      <v-divider />

      <v-list density="compact" max-height="360" class="overflow-y-auto">
        <v-list-item
          v-if="candidates.length === 0"
          title="No matching Markdown files"
          disabled
        />
        <v-list-item
          v-for="(item, idx) in candidates"
          :key="item.path"
          :active="idx === selectedIndex"
          color="primary"
          @click="openSelected(item.path)"
        >
          <template #prepend>
            <v-icon size="18">mdi-language-markdown-outline</v-icon>
          </template>
          <v-list-item-title>{{ item.name }}</v-list-item-title>
          <v-list-item-subtitle class="text-truncate">{{ item.path }}</v-list-item-subtitle>
          <template #append>
            <v-chip size="x-small" variant="tonal">{{ item.badge }}</v-chip>
          </template>
        </v-list-item>
      </v-list>
    </v-card>
  </v-dialog>
</template>
