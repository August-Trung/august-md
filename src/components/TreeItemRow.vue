<script setup lang="ts">
import { computed, ref } from 'vue'
import type { TreeNode } from '@/types/markdown'

const props = defineProps<{
  node: TreeNode
  depth: number
  activeFilePath: string | null
  filterText: string
}>()

const emit = defineEmits<{
  openFile: [path: string]
  contextFile: [payload: { event: MouseEvent; path: string; isDir: boolean }]
}>()

const expanded = ref(props.depth < 1)

const isMatch = computed(() => {
  if (!props.filterText) return true
  const q = props.filterText.toLowerCase()
  if (!props.node.isDir) {
    return props.node.name.toLowerCase().includes(q)
  }
  const hasMatch = (children: TreeNode[]): boolean =>
    children.some((c) =>
      c.isDir ? hasMatch(c.children) : c.name.toLowerCase().includes(q),
    )
  return hasMatch(props.node.children)
})

const isExpanded = computed(() => {
  if (props.filterText) return true
  return expanded.value
})

const isActive = computed(
  () =>
    !props.node.isDir &&
    props.activeFilePath?.toLowerCase() === props.node.path.toLowerCase(),
)

function handleClick() {
  if (props.node.isDir) {
    expanded.value = !expanded.value
  } else {
    emit('openFile', props.node.path)
  }
}
</script>

<template>
  <template v-if="isMatch">
    <div
      class="amd-tree-row d-flex align-center"
      :class="{ active: isActive }"
      :style="{ paddingLeft: `${depth * 14 + 10}px` }"
      :title="node.path"
      @click="handleClick"
      @contextmenu.prevent.stop="emit('contextFile', { event: $event, path: node.path, isDir: node.isDir })"
    >
      <v-icon v-if="node.isDir" size="16" class="mr-1 opacity-75">
        {{ isExpanded ? 'mdi-chevron-down' : 'mdi-chevron-right' }}
      </v-icon>
      <v-icon
        v-if="node.isDir"
        size="16"
        class="mr-2"
        color="amber-darken-2"
      >
        {{ isExpanded ? 'mdi-folder-open' : 'mdi-folder' }}
      </v-icon>
      <v-icon
        v-else
        size="16"
        class="mr-2"
        :color="isActive ? 'primary' : undefined"
      >
        mdi-language-markdown-outline
      </v-icon>
      <span class="text-truncate amd-tree-label">{{ node.name }}</span>
    </div>

    <template v-if="node.isDir && isExpanded">
      <TreeItemRow
        v-for="child in node.children"
        :key="child.path"
        :node="child"
        :depth="depth + 1"
        :active-file-path="activeFilePath"
        :filter-text="filterText"
        @open-file="emit('openFile', $event)"
        @context-file="emit('contextFile', $event)"
      />
    </template>
  </template>
</template>

<style scoped>
.amd-tree-row {
  height: 30px;
  padding-right: 10px;
  border-radius: 5px;
  margin: 1px 6px;
  cursor: pointer;
  font-size: 13px;
  user-select: none;
  color: rgba(var(--v-theme-on-surface), 0.84);
}

.amd-tree-row:hover {
  background: rgba(var(--v-theme-on-surface), 0.06);
}

.amd-tree-row.active {
  background: rgba(var(--v-theme-primary), 0.16);
  color: rgb(var(--v-theme-primary));
  font-weight: 600;
}

.amd-tree-label {
  flex: 1;
}
</style>
