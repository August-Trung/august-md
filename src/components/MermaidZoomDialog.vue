<script setup lang="ts">
import { computed } from 'vue'
import { useUiStore } from '@/stores/uiStore'

const ui = useUiStore()

const isOpen = computed({
  get: () => Boolean(ui.mermaidModalSvg),
  set: (val: boolean) => {
    if (!val) ui.closeMermaidZoom()
  },
})
</script>

<template>
  <v-dialog v-model="isOpen" max-width="92vw">
    <v-card class="pa-4">
      <div class="d-flex align-center justify-space-between mb-3">
        <span class="text-subtitle-2 font-weight-bold">Diagram Preview</span>
        <v-btn icon size="small" @click="ui.closeMermaidZoom">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </div>
      <div class="amd-mermaid-zoom-body" v-html="ui.mermaidModalSvg ?? ''" />
    </v-card>
  </v-dialog>
</template>

<style scoped>
.amd-mermaid-zoom-body {
  max-height: 78vh;
  overflow: auto;
  display: flex;
  justify-content: center;
  align-items: center;
}

.amd-mermaid-zoom-body :deep(svg) {
  max-width: 100%;
  height: auto;
}
</style>
