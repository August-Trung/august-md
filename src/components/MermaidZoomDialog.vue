<script setup lang="ts">
import { computed } from 'vue'
import { save as saveDialog } from '@tauri-apps/plugin-dialog'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'

const ui = useUiStore()

const isOpen = computed({
  get: () => Boolean(ui.mermaidModalSvg),
  set: (val: boolean) => {
    if (!val) ui.closeMermaidZoom()
  },
})

async function copyAsPng() {
  if (!ui.mermaidModalSvg) return
  try {
    const parser = new DOMParser()
    const doc = parser.parseFromString(ui.mermaidModalSvg, 'image/svg+xml')
    const svgEl = doc.documentElement
    const vb = svgEl.getAttribute('viewBox')?.split(/\s+/).map(Number)
    const width = vb && vb.length === 4 ? vb[2] : Number(svgEl.getAttribute('width')) || 800
    const height = vb && vb.length === 4 ? vb[3] : Number(svgEl.getAttribute('height')) || 500
    const scale = 2

    const canvas = document.createElement('canvas')
    canvas.width = Math.ceil(width * scale)
    canvas.height = Math.ceil(height * scale)
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    ctx.fillStyle = ui.settings.theme === 'augustDark' ? '#0F1117' : '#FFFFFF'
    ctx.fillRect(0, 0, canvas.width, canvas.height)

    const svgBlob = new Blob([ui.mermaidModalSvg], { type: 'image/svg+xml;charset=utf-8' })
    const url = URL.createObjectURL(svgBlob)
    const img = new Image()
    await new Promise<void>((resolve, reject) => {
      img.onload = () => resolve()
      img.onerror = () => reject(new Error('Failed to render SVG'))
      img.src = url
    })
    ctx.drawImage(img, 0, 0, canvas.width, canvas.height)
    URL.revokeObjectURL(url)

    const pngBlob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'))
    if (pngBlob) {
      await navigator.clipboard.write([new ClipboardItem({ 'image/png': pngBlob })])
      ui.showToast('Đã copy ảnh PNG sơ đồ vào Clipboard!', 'success')
    }
  } catch (err) {
    ui.showToast(`Không thể copy PNG: ${err instanceof Error ? err.message : String(err)}`, 'error')
  }
}

async function saveAsSvg() {
  if (!ui.mermaidModalSvg) return
  const dest = await saveDialog({
    defaultPath: 'diagram.svg',
    filters: [{ name: 'SVG Image', extensions: ['svg'] }],
  })
  if (!dest) return
  await tauriCommands.exportHtmlFile(dest, ui.mermaidModalSvg)
  ui.showToast('Đã lưu file SVG thành công!', 'success')
}
</script>

<template>
  <v-dialog v-model="isOpen" max-width="92vw">
    <v-card class="pa-4">
      <div class="d-flex align-center justify-space-between mb-3">
        <span class="text-subtitle-2 font-weight-bold">Diagram Preview</span>
        <div class="d-flex align-center ga-2">
          <v-btn size="small" variant="tonal" color="primary" prepend-icon="mdi-content-copy" @click="copyAsPng">
            Copy PNG
          </v-btn>
          <v-btn size="small" variant="tonal" prepend-icon="mdi-download" @click="saveAsSvg">
            Save SVG
          </v-btn>
          <v-btn icon size="small" @click="ui.closeMermaidZoom">
            <v-icon>mdi-close</v-icon>
          </v-btn>
        </div>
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
