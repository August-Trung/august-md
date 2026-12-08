<script setup lang="ts">
import { computed } from 'vue'
import { useUiStore } from '@/stores/uiStore'

const ui = useUiStore()

const imageOpen = computed({
  get: () => Boolean(ui.imageModalSrc),
  set: (v: boolean) => {
    if (!v) ui.imageModalSrc = null
  },
})

const tableOpen = computed({
  get: () => Boolean(ui.expandedTableHtml),
  set: (v: boolean) => {
    if (!v) ui.expandedTableHtml = null
  },
})
</script>

<template>
  <!-- Image Lightbox -->
  <v-dialog v-model="imageOpen" max-width="92vw">
    <v-card class="pa-4">
      <div class="d-flex align-center justify-space-between mb-3">
        <span class="text-subtitle-2 font-weight-bold">Image Preview</span>
        <v-btn icon size="small" @click="ui.imageModalSrc = null">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </div>
      <div class="amd-media-box">
        <img v-if="ui.imageModalSrc" :src="ui.imageModalSrc" class="amd-lightbox-img" />
      </div>
    </v-card>
  </v-dialog>

  <!-- Expanded Wide Table Modal -->
  <v-dialog v-model="tableOpen" max-width="94vw">
    <v-card class="pa-4">
      <div class="d-flex align-center justify-space-between mb-3">
        <span class="text-subtitle-2 font-weight-bold">Table View</span>
        <v-btn icon size="small" @click="ui.expandedTableHtml = null">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </div>
      <div class="amd-expanded-table amd-markdown-body" v-html="ui.expandedTableHtml ?? ''" />
    </v-card>
  </v-dialog>
</template>

<style scoped>
.amd-media-box {
  max-height: 82vh;
  overflow: auto;
  display: flex;
  justify-content: center;
  align-items: center;
}

.amd-lightbox-img {
  max-width: 100%;
  max-height: 78vh;
  object-fit: contain;
  border-radius: 6px;
}

.amd-expanded-table {
  max-height: 80vh;
  overflow: auto;
}
</style>
