<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import mermaid from 'mermaid'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'

const ui = useUiStore()
const ws = useWorkspaceStore()

const scrollContainer = ref<HTMLElement | null>(null)
const articleEl = ref<HTMLElement | null>(null)
const findInputRef = ref<HTMLInputElement | null>(null)

const readingProgress = ref(0)
const frontmatterExpanded = ref(false)
const findMatches = ref<HTMLElement[]>([])
const findIndex = ref(0)

let mermaidObserver: IntersectionObserver | null = null
let scrollRaf = 0
let saveScrollTimer: number | null = null
let mermaidRenderCounter = 0

const activeTab = computed(() => ws.activeTab)

const contentMaxWidth = computed(() => {
  switch (ui.settings.contentWidth) {
    case 'narrow':
      return '720px'
    case 'medium':
      return '940px'
    case 'wide':
      return '1180px'
    case 'full':
      return '100%'
  }
})

const fontFamilyCss = computed(() => {
  switch (ui.settings.fontFamily) {
    case 'serif':
      return 'Georgia, "Times New Roman", Cambria, serif'
    case 'mono':
      return '"Cascadia Code", "JetBrains Mono", Consolas, monospace'
    case 'sans':
      return '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, sans-serif'
  }
})

const readerStyle = computed(() => ({
  maxWidth: contentMaxWidth.value,
  fontFamily: fontFamilyCss.value,
  fontSize: `${ui.settings.fontSize}px`,
  lineHeight: String(ui.settings.lineHeight),
}))

function initMermaidTheme() {
  const isDark = ui.settings.theme === 'augustDark'
  mermaid.initialize({
    startOnLoad: false,
    theme: isDark ? 'dark' : 'default',
    securityLevel: 'loose',
    fontFamily: 'Segoe UI, Inter, sans-serif',
  })
}

async function renderMermaidBlock(container: HTMLElement) {
  if (container.dataset.rendered === 'true') return
  const encoded = container.dataset.mermaid
  if (!encoded) return

  container.dataset.rendered = 'true'
  const canvas = container.querySelector('.amd-mermaid-canvas')
  if (!canvas) return

  const source = decodeURIComponent(encoded)
  const id = `amd_mermaid_${++mermaidRenderCounter}`

  try {
    const { svg } = await mermaid.render(id, source)
    canvas.innerHTML = svg
  } catch (err) {
    canvas.innerHTML = `<pre class="amd-mermaid-error">Mermaid render error:\n${String(err)}</pre>`
  }
}

function setupMermaidObserver() {
  mermaidObserver?.disconnect()
  if (!articleEl.value || !scrollContainer.value) return

  initMermaidTheme()

  mermaidObserver = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          const el = entry.target as HTMLElement
          mermaidObserver?.unobserve(el)
          renderMermaidBlock(el)
        }
      }
    },
    {
      root: scrollContainer.value,
      rootMargin: '320px 0px',
    },
  )

  const blocks = articleEl.value.querySelectorAll<HTMLElement>('.amd-mermaid')
  blocks.forEach((b) => {
    b.dataset.rendered = 'false'
    mermaidObserver?.observe(b)
  })
}

function clearFindHighlights() {
  if (!articleEl.value) return
  const marks = articleEl.value.querySelectorAll('mark.amd-find-hit')
  marks.forEach((mark) => {
    const parent = mark.parentNode
    if (!parent) return
    parent.replaceChild(document.createTextNode(mark.textContent ?? ''), mark)
    parent.normalize()
  })
  findMatches.value = []
  findIndex.value = 0
}

function runFindInFile() {
  clearFindHighlights()
  const q = ui.findQuery.trim()
  if (!q || !articleEl.value) return

  const qLower = q.toLowerCase()
  const walker = document.createTreeWalker(articleEl.value, NodeFilter.SHOW_TEXT)
  const textNodes: Text[] = []
  let node: Node | null = walker.nextNode()
  while (node) {
    const parentEl = node.parentElement
    if (
      parentEl &&
      !parentEl.closest('.amd-mermaid') &&
      !parentEl.closest('.katex') &&
      node.nodeValue &&
      node.nodeValue.toLowerCase().includes(qLower)
    ) {
      textNodes.push(node as Text)
    }
    node = walker.nextNode()
  }

  const hits: HTMLElement[] = []
  for (const textNode of textNodes) {
    const text = textNode.nodeValue ?? ''
    const lower = text.toLowerCase()
    let startIdx = 0
    let idx = lower.indexOf(qLower, startIdx)
    if (idx === -1) continue

    const frag = document.createDocumentFragment()
    while (idx !== -1) {
      if (idx > startIdx) {
        frag.appendChild(document.createTextNode(text.slice(startIdx, idx)))
      }
      const mark = document.createElement('mark')
      mark.className = 'amd-find-hit'
      mark.textContent = text.slice(idx, idx + q.length)
      frag.appendChild(mark)
      hits.push(mark)
      startIdx = idx + q.length
      idx = lower.indexOf(qLower, startIdx)
    }
    if (startIdx < text.length) {
      frag.appendChild(document.createTextNode(text.slice(startIdx)))
    }
    textNode.parentNode?.replaceChild(frag, textNode)
  }

  findMatches.value = hits
  if (hits.length > 0) {
    findIndex.value = 0
    focusFindHit(0)
  }
}

function focusFindHit(idx: number) {
  findMatches.value.forEach((el) => el.classList.remove('active'))
  const target = findMatches.value[idx]
  if (!target) return
  target.classList.add('active')
  target.scrollIntoView({ block: 'center', behavior: 'smooth' })
}

function nextFindHit() {
  if (findMatches.value.length === 0) return
  findIndex.value = (findIndex.value + 1) % findMatches.value.length
  focusFindHit(findIndex.value)
}

function prevFindHit() {
  if (findMatches.value.length === 0) return
  findIndex.value =
    (findIndex.value - 1 + findMatches.value.length) % findMatches.value.length
  focusFindHit(findIndex.value)
}

function closeFind() {
  ui.findOpen = false
  ui.findQuery = ''
  clearFindHighlights()
}

function handleArticleClick(e: MouseEvent) {
  const target = e.target as HTMLElement | null
  if (!target) return

  const copyBtn = target.closest('.amd-copy-btn') as HTMLElement | null
  if (copyBtn) {
    const encoded = copyBtn.dataset.copyCode
    if (encoded) {
      navigator.clipboard.writeText(decodeURIComponent(encoded))
      const original = copyBtn.textContent
      copyBtn.textContent = 'Copied!'
      setTimeout(() => {
        copyBtn.textContent = original
      }, 1400)
    }
    return
  }

  const zoomBtn = target.closest('.amd-mermaid-zoom') as HTMLElement | null
  if (zoomBtn) {
    const mermaidBox = zoomBtn.closest('.amd-mermaid')
    const svgEl = mermaidBox?.querySelector('.amd-mermaid-canvas svg')
    if (svgEl) {
      ui.openMermaidZoom(svgEl.outerHTML)
    }
    return
  }

  const anchorEl = target.closest('a') as HTMLAnchorElement | null
  if (anchorEl) {
    const href = anchorEl.getAttribute('href')
    if (href?.startsWith('#')) {
      e.preventDefault()
      const heading = articleEl.value?.querySelector(
        `#${CSS.escape(decodeURIComponent(href.slice(1)))}`,
      )
      heading?.scrollIntoView({ behavior: 'smooth', block: 'start' })
    }
  }
}

function updateScrollSpyAndProgress() {
  const container = scrollContainer.value
  if (!container) return

  const maxScroll = container.scrollHeight - container.clientHeight
  readingProgress.value =
    maxScroll > 0 ? Math.min(100, Math.round((container.scrollTop / maxScroll) * 100)) : 0

  if (articleEl.value) {
    const headings = Array.from(
      articleEl.value.querySelectorAll<HTMLElement>(
        'h1[id], h2[id], h3[id], h4[id], h5[id], h6[id]',
      ),
    )
    if (headings.length > 0) {
      const isAtBottom =
        container.scrollTop + container.clientHeight >= container.scrollHeight - 16
      if (isAtBottom) {
        ws.activeHeadingId = headings[headings.length - 1].id
      } else {
        const topOffset = container.getBoundingClientRect().top + 150
        let currentId: string | null = headings[0].id
        for (const h of headings) {
          if (h.getBoundingClientRect().top <= topOffset) {
            currentId = h.id
          } else {
            break
          }
        }
        ws.activeHeadingId = currentId
      }
    }
  }

  if (activeTab.value) {
    const filePath = activeTab.value.filePath
    const scrollTop = container.scrollTop
    if (saveScrollTimer) window.clearTimeout(saveScrollTimer)
    saveScrollTimer = window.setTimeout(() => {
      ws.saveScrollPosition(filePath, scrollTop)
    }, 400)
  }
}

function onScroll() {
  if (scrollRaf) return
  scrollRaf = requestAnimationFrame(() => {
    scrollRaf = 0
    updateScrollSpyAndProgress()
  })
}

function scrollToHeading(id: string) {
  ws.activeHeadingId = id
  const el = articleEl.value?.querySelector(`#${CSS.escape(id)}`)
  el?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

defineExpose({ scrollToHeading })

watch(
  () => [activeTab.value?.id, activeTab.value?.parsed?.html],
  async () => {
    await nextTick()
    if (scrollContainer.value && activeTab.value) {
      scrollContainer.value.scrollTop = activeTab.value.scrollY || 0
    }
    setupMermaidObserver()
    if (ui.findOpen && ui.findQuery) {
      runFindInFile()
    }
    updateScrollSpyAndProgress()
  },
  { immediate: true },
)

watch(
  () => ui.settings.theme,
  async () => {
    await nextTick()
    if (!articleEl.value) return
    // Re-render mermaid diagrams to match new theme
    const blocks = articleEl.value.querySelectorAll<HTMLElement>('.amd-mermaid')
    blocks.forEach((b) => {
      b.dataset.rendered = 'false'
    })
    setupMermaidObserver()
  },
)

watch(
  () => ui.findFocusTick,
  async () => {
    if (ui.findOpen) {
      await nextTick()
      findInputRef.value?.focus()
      findInputRef.value?.select()
    }
  },
)

watch(
  () => ui.findOpen,
  async (open) => {
    if (open) {
      await nextTick()
      findInputRef.value?.focus()
      findInputRef.value?.select()
    } else {
      clearFindHighlights()
    }
  },
)

onMounted(() => {
  setupMermaidObserver()
})

onBeforeUnmount(() => {
  mermaidObserver?.disconnect()
  if (scrollRaf) cancelAnimationFrame(scrollRaf)
  if (saveScrollTimer) window.clearTimeout(saveScrollTimer)
})
</script>

<template>
  <div class="amd-viewer-wrapper d-flex flex-column flex-grow-1 position-relative">
    <!-- Reading Progress Bar -->
    <div class="amd-progress-track">
      <div class="amd-progress-bar" :style="{ width: `${readingProgress}%` }" />
    </div>

    <!-- In-file Find Bar -->
    <div v-if="ui.findOpen" class="amd-find-bar d-flex align-center ga-2 px-3 py-1">
      <input
        ref="findInputRef"
        v-model="ui.findQuery"
        type="text"
        class="amd-find-input"
        placeholder="Find in document..."
        @input="runFindInFile"
        @keydown.enter.exact.prevent="nextFindHit"
        @keydown.enter.shift.prevent="prevFindHit"
        @keydown.escape.prevent="closeFind"
      />
      <span class="text-caption text-medium-emphasis">
        {{ findMatches.length > 0 ? `${findIndex + 1} / ${findMatches.length}` : '0 / 0' }}
      </span>
      <v-btn icon size="x-small" @click="prevFindHit">
        <v-icon size="16">mdi-chevron-up</v-icon>
      </v-btn>
      <v-btn icon size="x-small" @click="nextFindHit">
        <v-icon size="16">mdi-chevron-down</v-icon>
      </v-btn>
      <v-btn icon size="x-small" @click="closeFind">
        <v-icon size="16">mdi-close</v-icon>
      </v-btn>
    </div>

    <!-- Loading / Error -->
    <v-progress-linear v-if="activeTab?.loading" indeterminate color="primary" />

    <div
      v-if="activeTab?.error"
      class="d-flex flex-column align-center justify-center flex-grow-1 pa-6 text-center"
    >
      <v-icon size="48" color="error" class="mb-3">mdi-alert-circle-outline</v-icon>
      <div class="text-h6 mb-1">Could not open file</div>
      <div class="text-body-2 text-medium-emphasis mb-4">{{ activeTab.error }}</div>
      <v-btn color="primary" variant="tonal" @click="ws.closeTab(activeTab.id)">
        Close Tab
      </v-btn>
    </div>

    <!-- Main Scrollable Reading Canvas -->
    <div
      v-else-if="activeTab?.parsed"
      ref="scrollContainer"
      class="amd-scroll-canvas flex-grow-1"
      @scroll.passive="onScroll"
    >
      <div class="amd-reader-column mx-auto px-6 py-8" :style="readerStyle">
        <!-- YAML Frontmatter Card -->
        <div
          v-if="ui.settings.showFrontmatter && activeTab.parsed.frontmatter"
          class="amd-frontmatter-card mb-6"
        >
          <div
            class="d-flex align-center justify-space-between px-3 py-2 cursor-pointer"
            @click="frontmatterExpanded = !frontmatterExpanded"
          >
            <div class="d-flex align-center ga-2 text-caption font-weight-bold">
              <v-icon size="15" color="primary">mdi-tag-multiple-outline</v-icon>
              <span>DOCUMENT METADATA</span>
            </div>
            <v-icon size="16">
              {{ frontmatterExpanded ? 'mdi-chevron-up' : 'mdi-chevron-down' }}
            </v-icon>
          </div>
          <div v-if="frontmatterExpanded" class="amd-frontmatter-body px-3 pb-3">
            <div
              v-for="(val, key) in activeTab.parsed.frontmatter"
              :key="String(key)"
              class="amd-fm-row text-caption py-1"
            >
              <span class="amd-fm-key">{{ key }}</span>
              <span class="amd-fm-val">{{ Array.isArray(val) ? val.join(', ') : String(val) }}</span>
            </div>
          </div>
        </div>

        <!-- Rendered Markdown Article -->
        <article
          ref="articleEl"
          class="amd-markdown-body"
          :class="{ 'amd-show-lines': ui.settings.showLineNumbers }"
          @click="handleArticleClick"
          v-html="activeTab.parsed.html"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.amd-viewer-wrapper {
  height: 100%;
  overflow: hidden;
  background: rgb(var(--v-theme-background));
}

.amd-progress-track {
  height: 2px;
  width: 100%;
  background: transparent;
  flex-shrink: 0;
}

.amd-progress-bar {
  height: 100%;
  background: rgb(var(--v-theme-primary));
  transition: width 0.08s linear;
}

.amd-find-bar {
  position: absolute;
  top: 10px;
  right: 24px;
  z-index: 20;
  background: rgb(var(--v-theme-surface));
  border: 1px solid rgba(var(--v-border-color), 0.28);
  border-radius: 8px;
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.25);
}

.amd-find-input {
  width: 210px;
  border: none;
  outline: none;
  background: transparent;
  color: rgb(var(--v-theme-on-surface));
  font-size: 13px;
}

.amd-scroll-canvas {
  overflow-y: auto;
  overflow-x: hidden;
  scroll-behavior: auto;
}

.amd-frontmatter-card {
  border: 1px solid rgba(var(--v-border-color), 0.2);
  border-radius: 8px;
  background: rgb(var(--v-theme-surface));
}

.amd-fm-row {
  display: grid;
  grid-template-columns: 140px 1fr;
  gap: 12px;
  border-top: 1px solid rgba(var(--v-border-color), 0.1);
}

.amd-fm-key {
  font-weight: 600;
  color: rgb(var(--v-theme-primary));
}

.amd-fm-val {
  color: rgba(var(--v-theme-on-surface), 0.85);
  word-break: break-word;
}
</style>
