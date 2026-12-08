<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import mermaid from 'mermaid'
import { diffLines } from 'diff'
import { stripVietnameseAccents } from '@/services/markdownEngine'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'
import { useWorkspaceStore } from '@/stores/workspaceStore'
import type { OpenTabState, ReviewTag } from '@/types/markdown'

const props = defineProps<{
  tabOverride?: OpenTabState | null
}>()

const ui = useUiStore()
const ws = useWorkspaceStore()

const scrollContainer = ref<HTMLElement | null>(null)
const viewerWrapperRef = ref<HTMLElement | null>(null)
const articleEl = ref<HTMLElement | null>(null)
const findInputRef = ref<HTMLInputElement | null>(null)

const readingProgress = ref(0)
const showBackToTop = ref(false)
const frontmatterExpanded = ref(false)
const findMatches = ref<HTMLElement[]>([])
const findIndex = ref(0)

// Inline Review Annotation state
const selectionPopup = ref<{
  x: number
  y: number
  belowY: number
  text: string
  heading: string
} | null>(null)
const composerExpanded = ref(false)
const inlineCommentInputRef = ref<HTMLTextAreaElement | null>(null)
const commentTag = ref<ReviewTag>('FIX')
const commentText = ref('')
const reviewSummaryNote = ref('')
const editDraft = ref('')
const reviewTags: { value: ReviewTag; label: string; color: string }[] = [
  { value: 'FIX', label: 'Sửa lại', color: 'error' },
  { value: 'CUT', label: 'Cắt bỏ', color: 'warning' },
  { value: 'CLARIFY', label: 'Làm rõ', color: 'info' },
  { value: 'NOTE', label: 'Ghi chú', color: 'secondary' },
]

const computedDiff = computed(() => {
  const tab = activeTab.value
  if (!tab?.diffMode || tab.previousContent === null) return []
  return diffLines(tab.previousContent, tab.content)
})

interface SideBySideRow {
  leftNum: number | null
  leftText: string
  leftType: 'same' | 'removed' | 'empty'
  rightNum: number | null
  rightText: string
  rightType: 'same' | 'added' | 'empty'
}

const diffLayout = ref<'split' | 'unified'>('split')

const sideBySideRows = computed<SideBySideRow[]>(() => {
  const parts = computedDiff.value
  if (parts.length === 0) return []

  const rows: SideBySideRow[] = []
  let leftLine = 1
  let rightLine = 1

  const splitPartLines = (val: string): string[] => {
    const lines = val.split(/\r?\n/)
    if (lines.length > 0 && lines[lines.length - 1] === '') lines.pop()
    return lines
  }

  for (let i = 0; i < parts.length; i++) {
    const part = parts[i]
    if (!part.added && !part.removed) {
      for (const line of splitPartLines(part.value)) {
        rows.push({
          leftNum: leftLine++,
          leftText: line,
          leftType: 'same',
          rightNum: rightLine++,
          rightText: line,
          rightType: 'same',
        })
      }
      continue
    }

    if (part.removed) {
      const removedLines = splitPartLines(part.value)
      const next = parts[i + 1]
      const addedLines = next?.added ? splitPartLines(next.value) : []
      if (next?.added) i++

      const maxLen = Math.max(removedLines.length, addedLines.length)
      for (let k = 0; k < maxLen; k++) {
        const hasLeft = k < removedLines.length
        const hasRight = k < addedLines.length
        rows.push({
          leftNum: hasLeft ? leftLine++ : null,
          leftText: hasLeft ? removedLines[k] : '',
          leftType: hasLeft ? 'removed' : 'empty',
          rightNum: hasRight ? rightLine++ : null,
          rightText: hasRight ? addedLines[k] : '',
          rightType: hasRight ? 'added' : 'empty',
        })
      }
      continue
    }

    if (part.added) {
      for (const line of splitPartLines(part.value)) {
        rows.push({
          leftNum: null,
          leftText: '',
          leftType: 'empty',
          rightNum: rightLine++,
          rightText: line,
          rightType: 'added',
        })
      }
    }
  }

  return rows
})

let mermaidObserver: IntersectionObserver | null = null
let scrollRaf = 0
let saveScrollTimer: number | null = null
let mermaidRenderCounter = 0

const activeTab = computed(() => props.tabOverride ?? ws.activeTab)

const renderedHtml = computed(() => {
  const tab = activeTab.value
  if (!tab?.parsed) return ''
  if (tab.trustUnsafeHtml || !ui.settings.securityGuard) {
    return tab.parsed.rawHtml
  }
  return tab.parsed.html
})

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
  const qRaw = ui.findQuery.trim()
  if (!qRaw || !articleEl.value) return

  const ignoreAccents = ui.settings.accentInsensitiveSearch
  const qNorm = (ignoreAccents ? stripVietnameseAccents(qRaw) : qRaw).toLowerCase()
  const walker = document.createTreeWalker(articleEl.value, NodeFilter.SHOW_TEXT)
  const textNodes: Text[] = []
  let node: Node | null = walker.nextNode()
  while (node) {
    const parentEl = node.parentElement
    if (
      parentEl &&
      !parentEl.closest('.amd-mermaid') &&
      !parentEl.closest('.katex') &&
      !parentEl.closest('.amd-h-toggle') &&
      node.nodeValue
    ) {
      const hay = (ignoreAccents ? stripVietnameseAccents(node.nodeValue) : node.nodeValue).toLowerCase()
      if (hay.includes(qNorm)) {
        textNodes.push(node as Text)
      }
    }
    node = walker.nextNode()
  }

  const hits: HTMLElement[] = []
  for (const textNode of textNodes) {
    const text = textNode.nodeValue ?? ''
    const hay = (ignoreAccents ? stripVietnameseAccents(text) : text).toLowerCase()
    let startIdx = 0
    let idx = hay.indexOf(qNorm, startIdx)
    if (idx === -1) continue

    const frag = document.createDocumentFragment()
    while (idx !== -1) {
      if (idx > startIdx) {
        frag.appendChild(document.createTextNode(text.slice(startIdx, idx)))
      }
      const mark = document.createElement('mark')
      mark.className = 'amd-find-hit'
      mark.textContent = text.slice(idx, idx + qRaw.length)
      frag.appendChild(mark)
      hits.push(mark)
      startIdx = idx + qRaw.length
      idx = hay.indexOf(qNorm, startIdx)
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

function findNearestHeading(node: Node | null): string {
  if (!node || !articleEl.value) return ''
  let el: HTMLElement | null =
    node.nodeType === Node.ELEMENT_NODE ? (node as HTMLElement) : node.parentElement
  while (el && el !== articleEl.value) {
    let prev = el.previousElementSibling
    while (prev) {
      if (/^H[1-6]$/.test(prev.tagName)) {
        return prev.textContent?.trim() ?? ''
      }
      prev = prev.previousElementSibling
    }
    el = el.parentElement
  }
  return ws.activeTab?.parsed?.toc.find((t) => t.id === ws.activeHeadingId)?.text ?? ''
}

function handleArticleMouseUp() {
  const sel = window.getSelection()
  const text = sel?.toString().trim() ?? ''
  if (!sel || text.length < 3 || sel.rangeCount === 0 || !viewerWrapperRef.value) {
    selectionPopup.value = null
    return
  }

  const range = sel.getRangeAt(0)
  if (!articleEl.value?.contains(range.commonAncestorContainer)) {
    selectionPopup.value = null
    return
  }

  let rect = range.getBoundingClientRect()
  if (rect.width === 0 && rect.height === 0) {
    const firstRect = range.getClientRects()[0]
    if (firstRect) rect = firstRect
  }
  const wrapRect = viewerWrapperRef.value.getBoundingClientRect()
  const popupWidth = composerExpanded.value ? 340 : 148
  const x = Math.max(
    16,
    Math.min(wrapRect.width - popupWidth - 16, rect.left - wrapRect.left + rect.width / 2 - popupWidth / 2),
  )
  const y = Math.max(12, rect.top - wrapRect.top - 44)
  const belowY = Math.min(wrapRect.height - 200, rect.bottom - wrapRect.top + 8)

  composerExpanded.value = false
  selectionPopup.value = {
    x,
    y,
    belowY,
    text: text.slice(0, 400),
    heading: findNearestHeading(range.startContainer),
  }
}

async function openInlineComposer() {
  if (!selectionPopup.value || !viewerWrapperRef.value) return
  const wrapWidth = viewerWrapperRef.value.getBoundingClientRect().width
  selectionPopup.value.x = Math.max(
    16,
    Math.min(wrapWidth - 356, selectionPopup.value.x - 95),
  )
  commentTag.value = 'FIX'
  commentText.value = ''
  composerExpanded.value = true
  await nextTick()
  inlineCommentInputRef.value?.focus()
}

function closeInlineComposer() {
  composerExpanded.value = false
  selectionPopup.value = null
}

async function submitReviewComment() {
  if (!selectionPopup.value || !commentText.value.trim()) return
  await ws.addReviewComment(
    selectionPopup.value.heading,
    selectionPopup.value.text,
    commentTag.value,
    commentText.value.trim(),
  )
  if (!ui.settings.rightSidebarOpen) {
    ui.updateSetting('rightSidebarOpen', true)
  }
  composerExpanded.value = false
  selectionPopup.value = null
  window.getSelection()?.removeAllRanges()
  ui.showToast('Đã thêm ghi chú Review', 'success')
}

function toggleDiffMode() {
  if (!activeTab.value) return
  activeTab.value.diffMode = !activeTab.value.diffMode
  activeTab.value.hasUnseenDiff = false
}

function dismissDiff() {
  if (!activeTab.value) return
  activeTab.value.previousContent = null
  activeTab.value.hasUnseenDiff = false
  activeTab.value.diffMode = false
}

watch(
  () => activeTab.value?.editMode,
  (editing) => {
    if (editing && activeTab.value) {
      editDraft.value = activeTab.value.content
    }
  },
)

async function saveQuickEdit() {
  if (!activeTab.value) return
  await ws.saveQuickEdit(activeTab.value, editDraft.value)
}

async function handleApproveReview() {
  if (!activeTab.value) return
  const note = reviewSummaryNote.value.trim()
  reviewSummaryNote.value = ''
  await ws.submitReviewDecision(activeTab.value, 'approved', note)
}

async function handleRequestChangesReview() {
  if (!activeTab.value) return
  const note = reviewSummaryNote.value.trim()
  reviewSummaryNote.value = ''
  await ws.submitReviewDecision(activeTab.value, 'changes_requested', note)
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

  const copyPngBtn = target.closest('.amd-mermaid-copy-png') as HTMLElement | null
  if (copyPngBtn) {
    const mermaidBox = copyPngBtn.closest('.amd-mermaid')
    const svgEl = mermaidBox?.querySelector('.amd-mermaid-canvas svg')
    if (svgEl) {
      copyMermaidSvgAsPng(svgEl.outerHTML)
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

  const tableCopyBtn = target.closest('.amd-table-copy-btn') as HTMLElement | null
  if (tableCopyBtn) {
    const tableEl = tableCopyBtn.closest('.amd-table-wrap')?.querySelector('table')
    if (tableEl) {
      copyTableData(tableEl as HTMLTableElement, tableCopyBtn)
    }
    return
  }

  const tableExpandBtn = target.closest('.amd-table-expand-btn') as HTMLElement | null
  if (tableExpandBtn) {
    const tableEl = tableExpandBtn.closest('.amd-table-wrap')?.querySelector('table')
    if (tableEl) {
      ui.expandedTableHtml = tableEl.outerHTML
    }
    return
  }

  const hToggleBtn = target.closest('.amd-h-toggle') as HTMLElement | null
  if (hToggleBtn) {
    const heading = hToggleBtn.closest('h1, h2, h3') as HTMLElement | null
    if (heading) {
      toggleHeadingCollapse(heading, hToggleBtn)
    }
    return
  }

  const imgEl = target.closest('img') as HTMLImageElement | null
  if (imgEl?.src) {
    ui.imageModalSrc = imgEl.src
    return
  }

  const anchorEl = target.closest('a') as HTMLAnchorElement | null
  if (anchorEl) {
    const href = anchorEl.getAttribute('href')
    if (!href) return
    if (href.startsWith('#')) {
      e.preventDefault()
      const heading = articleEl.value?.querySelector(
        `#${CSS.escape(decodeURIComponent(href.slice(1)))}`,
      )
      heading?.scrollIntoView({ behavior: 'smooth', block: 'start' })
      return
    }
    if (/^(https?:|mailto:)/i.test(href)) {
      e.preventDefault()
      tauriCommands.openExternalUrl(href)
      return
    }
    if (!/^(data:|blob:)/i.test(href) && activeTab.value?.dirPath) {
      const [filePart] = href.split('#')
      if (/\.(md|markdown|mdx|mkd|mdown)$/i.test(filePart)) {
        e.preventDefault()
        const resolved = resolveRelativeFilePath(activeTab.value.dirPath, filePart)
        ws.openFile(resolved)
      }
    }
  }
}

function resolveRelativeFilePath(baseDir: string, relPath: string): string {
  const cleanRel = decodeURIComponent(relPath.split('?')[0])
  if (/^([a-zA-Z]:[\\/]|\/)/.test(cleanRel)) {
    return cleanRel
  }
  const sep = baseDir.includes('\\') ? '\\' : '/'
  const parts = baseDir.replace(/[\\/]+$/, '').split(/[\\/]/)
  for (const seg of cleanRel.replace(/\\/g, '/').split('/')) {
    if (!seg || seg === '.') continue
    if (seg === '..') {
      if (parts.length > 1) parts.pop()
    } else {
      parts.push(seg)
    }
  }
  return parts.join(sep)
}

async function copyMermaidSvgAsPng(svgHtml: string) {
  try {
    const parser = new DOMParser()
    const doc = parser.parseFromString(svgHtml, 'image/svg+xml')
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
    const blob = new Blob([svgHtml], { type: 'image/svg+xml;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const img = new Image()
    await new Promise<void>((resolve, reject) => {
      img.onload = () => resolve()
      img.onerror = () => reject(new Error('SVG render failed'))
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
    ui.showToast(`Copy PNG thất bại: ${err instanceof Error ? err.message : String(err)}`, 'error')
  }
}

function scrollToTop() {
  scrollContainer.value?.scrollTo({ top: 0, behavior: 'smooth' })
}

async function copyTableData(tableEl: HTMLTableElement, btn: HTMLElement) {
  const rows = Array.from(tableEl.querySelectorAll('tr')).map((tr) =>
    Array.from(tr.querySelectorAll('th, td'))
      .map((cell) => cell.textContent?.trim().replace(/\s+/g, ' ') ?? '')
      .join('\t'),
  )
  const tsv = rows.join('\n')
  try {
    await navigator.clipboard.write([
      new ClipboardItem({
        'text/html': new Blob([tableEl.outerHTML], { type: 'text/html' }),
        'text/plain': new Blob([tsv], { type: 'text/plain' }),
      }),
    ])
    const orig = btn.textContent
    btn.textContent = 'Copied!'
    setTimeout(() => {
      btn.textContent = orig
    }, 1400)
  } catch {
    await navigator.clipboard.writeText(tsv)
  }
}

function setupHeadingCollapsers() {
  if (!articleEl.value) return
  const headings = articleEl.value.querySelectorAll<HTMLElement>('h1, h2, h3')
  headings.forEach((h) => {
    if (h.querySelector('.amd-h-toggle')) return
    const btn = document.createElement('button')
    btn.type = 'button'
    btn.className = 'amd-h-toggle amd-no-print'
    btn.textContent = '▾'
    btn.title = 'Thu gọn / Mở rộng mục'
    h.prepend(btn)
  })
}

function toggleHeadingCollapse(heading: HTMLElement, btn: HTMLElement) {
  const level = Number(heading.tagName.slice(1))
  const collapsed = !heading.classList.contains('amd-collapsed')
  heading.classList.toggle('amd-collapsed', collapsed)
  btn.textContent = collapsed ? '▸' : '▾'

  let sib = heading.nextElementSibling as HTMLElement | null
  while (sib) {
    if (/^H[1-6]$/.test(sib.tagName)) {
      const sibLevel = Number(sib.tagName.slice(1))
      if (sibLevel <= level) break
    }
    sib.classList.toggle('amd-section-hidden', collapsed)
    sib = sib.nextElementSibling as HTMLElement | null
  }
}

function updateScrollSpyAndProgress() {
  const container = scrollContainer.value
  if (!container) return

  const maxScroll = container.scrollHeight - container.clientHeight
  showBackToTop.value = container.scrollTop > 420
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
  () => [activeTab.value?.id, renderedHtml.value],
  async () => {
    await nextTick()
    if (scrollContainer.value && activeTab.value) {
      scrollContainer.value.scrollTop = activeTab.value.scrollY || 0
    }
    setupMermaidObserver()
    setupHeadingCollapsers()
    if (ui.findOpen && ui.findQuery) {
      runFindInFile()
    }
    updateScrollSpyAndProgress()
  },
  { immediate: true },
)

watch(
  () => ui.resolvedTheme,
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
  <div ref="viewerWrapperRef" class="amd-viewer-wrapper d-flex flex-column flex-grow-1 position-relative">
    <!-- Reading Progress Bar -->
    <div class="amd-progress-track">
      <div class="amd-progress-bar" :style="{ width: `${readingProgress}%` }" />
    </div>

    <!-- Agent Review Gate Banner -->
    <div
      v-if="activeTab?.pendingReviewId"
      class="amd-review-gate d-flex align-center justify-space-between px-4 py-2 ga-3 flex-wrap"
    >
      <div class="d-flex align-center ga-2">
        <v-icon size="18" color="primary">mdi-robot-outline</v-icon>
        <div>
          <div class="text-caption font-weight-bold">
            Agent is waiting for your review: {{ activeTab.pendingReviewTitle || activeTab.fileName }}
          </div>
          <div class="text-caption text-medium-emphasis">
            Highlight text to add Review Notes ({{ ws.reviewComments.length }} notes), Quick Edit, or Approve.
          </div>
        </div>
      </div>
      <div class="d-flex align-center ga-2 flex-grow-1 justify-end">
        <input
          v-model="reviewSummaryNote"
          type="text"
          class="amd-review-summary-input"
          placeholder="Optional summary note for agent..."
        />
        <v-btn
          size="small"
          color="warning"
          variant="tonal"
          prepend-icon="mdi-comment-edit-outline"
          @click="handleRequestChangesReview"
        >
          Send Feedback
        </v-btn>
        <v-btn
          size="small"
          color="success"
          variant="flat"
          prepend-icon="mdi-check"
          @click="handleApproveReview"
        >
          Approve
        </v-btn>
      </div>
    </div>

    <!-- Security Guard Banner -->
    <div
      v-if="
        activeTab?.parsed &&
        ui.settings.securityGuard &&
        activeTab.parsed.securityFindings.length > 0
      "
      class="amd-security-banner d-flex align-center justify-space-between px-4 py-2 text-caption"
    >
      <div class="d-flex align-center ga-2">
        <v-icon size="17" color="warning">mdi-shield-alert-outline</v-icon>
        <span>
          {{
            activeTab.trustUnsafeHtml
              ? 'Đang hiển thị nguyên bản (đã tin tưởng file này).'
              : `Đã chặn ${activeTab.parsed.securityFindings.length} đoạn HTML/Script có nguy cơ gây hại.`
          }}
        </span>
      </div>
      <v-btn
        size="small"
        variant="tonal"
        color="warning"
        @click="ui.securityWarningVisible = true"
      >
        Xem chi tiết
      </v-btn>
    </div>

    <!-- Diff Banner when file changed on disk -->
    <div
      v-if="activeTab && activeTab.previousContent !== null"
      class="amd-diff-banner d-flex align-center justify-space-between px-4 py-2 text-caption"
    >
      <div class="d-flex align-center ga-2">
        <v-icon size="16" color="primary">mdi-file-compare</v-icon>
        <span>File was updated on disk</span>
      </div>
      <div class="d-flex align-center ga-2">
        <v-btn
          size="small"
          :variant="activeTab.diffMode ? 'flat' : 'tonal'"
          color="primary"
          @click="toggleDiffMode"
        >
          {{ activeTab.diffMode ? 'Back to Reader' : 'View Diff' }}
        </v-btn>
        <v-btn size="small" variant="text" @click="dismissDiff">
          Dismiss
        </v-btn>
      </div>
    </div>

    <!-- Floating Selection Review Pill / Inline Composer -->
    <div
      v-if="selectionPopup"
      class="amd-selection-popup"
      :style="{
        left: `${selectionPopup.x}px`,
        top: `${composerExpanded ? selectionPopup.belowY : selectionPopup.y}px`,
      }"
      @mousedown.stop
    >
      <v-btn
        v-if="!composerExpanded"
        size="small"
        color="primary"
        variant="flat"
        class="amd-review-pill-btn"
        prepend-icon="mdi-comment-plus-outline"
        @mousedown.prevent
        @click="openInlineComposer"
      >
        Review Note
      </v-btn>

      <v-card v-else width="380" class="pa-3 amd-inline-composer" elevation="12">
        <div class="d-flex align-center justify-space-between mb-2">
          <div class="d-flex flex-wrap ga-2">
            <v-chip
              v-for="t in reviewTags"
              :key="t.value"
              size="small"
              :color="commentTag === t.value ? t.color : undefined"
              :variant="commentTag === t.value ? 'flat' : 'outlined'"
              @click="commentTag = t.value"
            >
              {{ t.label }}
            </v-chip>
          </div>
          <v-btn icon size="x-small" @click="closeInlineComposer">
            <v-icon size="14">mdi-close</v-icon>
          </v-btn>
        </div>

        <textarea
          ref="inlineCommentInputRef"
          v-model="commentText"
          rows="3"
          class="amd-inline-textarea mb-2"
          placeholder="Nhập ghi chú sửa cho Agent... (Ctrl+Enter để lưu)"
          @keydown.ctrl.enter.prevent="submitReviewComment"
          @keydown.escape.prevent="closeInlineComposer"
        />

        <div class="d-flex justify-end ga-2">
          <v-btn size="small" variant="text" @click="closeInlineComposer">
            {{ ui.t.cancel }}
          </v-btn>
          <v-btn
            size="small"
            color="primary"
            variant="flat"
            :disabled="!commentText.trim()"
            @click="submitReviewComment"
          >
            {{ ui.t.saveNote }}
          </v-btn>
        </div>
      </v-card>
    </div>

    <!-- In-file Find Bar -->
    <div v-if="ui.findOpen" class="amd-find-bar d-flex align-center ga-2 px-3 py-2">
      <input
        ref="findInputRef"
        v-model="ui.findQuery"
        type="text"
        class="amd-find-input"
        :placeholder="ui.t.findPlaceholder"
        @input="runFindInFile"
        @keydown.enter.exact.prevent="nextFindHit"
        @keydown.enter.shift.prevent="prevFindHit"
        @keydown.escape.prevent="closeFind"
      />
      <v-btn
        size="small"
        :variant="ui.settings.accentInsensitiveSearch ? 'tonal' : 'text'"
        :color="ui.settings.accentInsensitiveSearch ? 'primary' : undefined"
        @click="ui.updateSetting('accentInsensitiveSearch', !ui.settings.accentInsensitiveSearch); runFindInFile()"
      >
        {{ ui.t.accentInsensitive }}
      </v-btn>
      <span class="text-caption text-medium-emphasis">
        {{ findMatches.length > 0 ? `${findIndex + 1} / ${findMatches.length}` : '0 / 0' }}
      </span>
      <v-btn icon size="small" @click="prevFindHit">
        <v-icon size="17">mdi-chevron-up</v-icon>
      </v-btn>
      <v-btn icon size="small" @click="nextFindHit">
        <v-icon size="17">mdi-chevron-down</v-icon>
      </v-btn>
      <v-btn icon size="small" @click="closeFind">
        <v-icon size="17">mdi-close</v-icon>
      </v-btn>
    </div>

    <!-- Loading / Error -->
    <v-progress-linear
      v-if="activeTab?.loading"
      indeterminate
      color="primary"
      height="2"
      class="amd-loading-overlay"
    />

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

    <!-- Quick Edit Mode -->
    <div
      v-else-if="activeTab?.editMode"
      class="amd-edit-shell d-flex flex-column flex-grow-1 pa-4"
    >
      <div class="d-flex align-center justify-space-between mb-2">
        <span class="text-caption font-weight-bold text-uppercase text-medium-emphasis">
          Quick Edit — {{ activeTab.fileName }}
        </span>
        <div class="d-flex ga-2">
          <v-btn size="small" variant="text" @click="activeTab.editMode = false">
            Cancel
          </v-btn>
          <v-btn
            size="small"
            color="primary"
            variant="flat"
            prepend-icon="mdi-content-save"
            @click="saveQuickEdit"
          >
            Save (Ctrl+S)
          </v-btn>
        </div>
      </div>
      <textarea
        v-model="editDraft"
        class="amd-edit-textarea flex-grow-1"
        spellcheck="false"
        @keydown.ctrl.s.prevent="saveQuickEdit"
      />
    </div>

    <!-- Diff View Mode -->
    <div
      v-else-if="activeTab?.diffMode && activeTab.previousContent !== null"
      class="amd-scroll-canvas flex-grow-1 pa-4"
    >
      <div class="amd-diff-toolbar d-flex align-center justify-space-between mb-3 mx-auto">
        <span class="text-caption font-weight-bold text-uppercase text-medium-emphasis">
          So sánh thay đổi ({{ sideBySideRows.length }} dòng)
        </span>
        <v-btn-toggle
          v-model="diffLayout"
          mandatory
          density="compact"
          color="primary"
        >
          <v-btn value="split" size="x-small">2 Cột (Side-by-Side)</v-btn>
          <v-btn value="unified" size="x-small">1 Cột (Unified)</v-btn>
        </v-btn-toggle>
      </div>

      <!-- 2-Column Side-by-Side Diff -->
      <div v-if="diffLayout === 'split'" class="amd-diff-split mx-auto">
        <div class="amd-diff-split-head">
          <div class="amd-diff-head-cell">Bản trước (Before)</div>
          <div class="amd-diff-head-cell">Bản mới (After)</div>
        </div>
        <div
          v-for="(row, idx) in sideBySideRows"
          :key="idx"
          class="amd-diff-split-row"
        >
          <div class="amd-diff-cell" :class="row.leftType">
            <span class="amd-diff-ln">{{ row.leftNum ?? '' }}</span>
            <pre class="amd-diff-code">{{ row.leftText || ' ' }}</pre>
          </div>
          <div class="amd-diff-cell" :class="row.rightType">
            <span class="amd-diff-ln">{{ row.rightNum ?? '' }}</span>
            <pre class="amd-diff-code">{{ row.rightText || ' ' }}</pre>
          </div>
        </div>
      </div>

      <!-- Unified Diff -->
      <div v-else class="amd-diff-container mx-auto">
        <div
          v-for="(part, idx) in computedDiff"
          :key="idx"
          class="amd-diff-chunk"
          :class="{
            added: part.added,
            removed: part.removed,
          }"
        >
          <pre>{{ part.value }}</pre>
        </div>
      </div>
    </div>

    <!-- Main Scrollable Reading Canvas -->
    <div
      v-else-if="activeTab?.parsed"
      ref="scrollContainer"
      class="amd-scroll-canvas flex-grow-1"
      @scroll.passive="onScroll"
      @mouseup="handleArticleMouseUp"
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
          v-html="renderedHtml"
        />
      </div>
    </div>

    <!-- Back to Top Floating Button -->
    <v-btn
      v-if="showBackToTop && !activeTab?.editMode && !activeTab?.diffMode"
      icon
      size="small"
      color="primary"
      variant="tonal"
      class="amd-back-to-top amd-no-print"
      title="Lên đầu trang"
      @click="scrollToTop"
    >
      <v-icon size="18">mdi-arrow-up</v-icon>
    </v-btn>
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

.amd-diff-banner {
  background: rgba(var(--v-theme-primary), 0.1);
  border-bottom: 1px solid rgba(var(--v-theme-primary), 0.25);
  flex-shrink: 0;
}

.amd-selection-popup {
  position: absolute;
  z-index: 30;
  filter: drop-shadow(0 6px 16px rgba(0, 0, 0, 0.28));
}

.amd-review-pill-btn {
  height: 34px !important;
  padding: 0 14px !important;
  font-size: 13px !important;
  font-weight: 600 !important;
  letter-spacing: 0.01em !important;
  border-radius: 8px !important;
}

.amd-inline-composer {
  border: 1px solid rgba(var(--v-theme-primary), 0.4);
  border-radius: 10px !important;
}

.amd-inline-textarea {
  width: 100%;
  resize: vertical;
  padding: 8px 10px;
  border-radius: 6px;
  border: 1px solid rgba(var(--v-border-color), 0.3);
  background: rgb(var(--v-theme-background));
  color: rgb(var(--v-theme-on-surface));
  font-size: 13px;
  line-height: 1.45;
  outline: none;
}

.amd-inline-textarea:focus {
  border-color: rgb(var(--v-theme-primary));
}

.amd-quote-preview {
  max-height: 90px;
  overflow-y: auto;
  background: rgb(var(--v-theme-surface-variant));
  border-left: 3px solid rgb(var(--v-theme-primary));
  font-style: italic;
}

.amd-diff-container {
  max-width: 1120px;
  border: 1px solid rgba(var(--v-border-color), 0.22);
  border-radius: 8px;
  overflow: hidden;
  background: rgb(var(--v-theme-surface));
  font-family: 'Cascadia Code', 'JetBrains Mono', Consolas, monospace;
  font-size: 13px;
  line-height: 1.5;
}

.amd-diff-chunk pre {
  margin: 0;
  padding: 2px 14px;
  white-space: pre-wrap;
  word-break: break-word;
}

.amd-diff-chunk.added {
  background: rgba(46, 213, 115, 0.14);
  border-left: 3px solid #2ed573;
}

.amd-diff-chunk.removed {
  background: rgba(255, 71, 87, 0.14);
  border-left: 3px solid #ff4757;
  text-decoration: line-through;
  opacity: 0.82;
}

.amd-diff-toolbar {
  max-width: 1360px;
}

.amd-diff-split {
  max-width: 1360px;
  border: 1px solid rgba(var(--v-border-color), 0.22);
  border-radius: 8px;
  overflow: hidden;
  background: rgb(var(--v-theme-surface));
  font-family: 'Cascadia Code', 'JetBrains Mono', Consolas, monospace;
  font-size: 12.5px;
  line-height: 1.5;
}

.amd-diff-split-head {
  display: grid;
  grid-template-columns: 1fr 1fr;
  background: rgb(var(--v-theme-surface-variant));
  border-bottom: 1px solid rgba(var(--v-border-color), 0.2);
  font-weight: 700;
  font-size: 12px;
}

.amd-diff-head-cell {
  padding: 6px 12px;
}

.amd-diff-head-cell:first-child {
  border-right: 1px solid rgba(var(--v-border-color), 0.2);
}

.amd-diff-split-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  border-bottom: 1px solid rgba(var(--v-border-color), 0.06);
}

.amd-diff-cell {
  display: flex;
  min-width: 0;
}

.amd-diff-cell:first-child {
  border-right: 1px solid rgba(var(--v-border-color), 0.2);
}

.amd-diff-cell.removed {
  background: rgba(255, 71, 87, 0.14);
}

.amd-diff-cell.added {
  background: rgba(46, 213, 115, 0.14);
}

.amd-diff-cell.empty {
  background: rgba(var(--v-theme-surface-variant), 0.25);
}

.amd-diff-ln {
  width: 42px;
  flex-shrink: 0;
  text-align: right;
  padding: 2px 8px;
  opacity: 0.45;
  user-select: none;
  border-right: 1px solid rgba(var(--v-border-color), 0.1);
}

.amd-diff-code {
  margin: 0;
  padding: 2px 10px;
  white-space: pre-wrap;
  word-break: break-word;
  flex: 1;
  min-width: 0;
}

.amd-review-gate {
  background: rgba(var(--v-theme-primary), 0.12);
  border-bottom: 1px solid rgba(var(--v-theme-primary), 0.35);
  flex-shrink: 0;
}

.amd-review-summary-input {
  width: 240px;
  max-width: 100%;
  height: 30px;
  padding: 0 10px;
  border-radius: 6px;
  border: 1px solid rgba(var(--v-border-color), 0.3);
  background: rgb(var(--v-theme-surface));
  color: rgb(var(--v-theme-on-surface));
  font-size: 12.5px;
  outline: none;
}

.amd-edit-shell {
  min-height: 0;
  overflow: hidden;
}

.amd-edit-textarea {
  width: 100%;
  resize: none;
  padding: 16px;
  border-radius: 8px;
  border: 1px solid rgba(var(--v-border-color), 0.25);
  background: rgb(var(--v-theme-surface));
  color: rgb(var(--v-theme-on-surface));
  font-family: 'Cascadia Code', 'JetBrains Mono', Consolas, monospace;
  font-size: 14px;
  line-height: 1.6;
  outline: none;
}

.amd-back-to-top {
  position: absolute;
  right: 20px;
  bottom: 20px;
  z-index: 20;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.22);
}

.amd-security-banner {
  background: rgba(255, 165, 2, 0.14);
  border-bottom: 1px solid rgba(255, 165, 2, 0.35);
  flex-shrink: 0;
}

.amd-loading-overlay {
  position: absolute !important;
  top: 2px;
  left: 0;
  right: 0;
  z-index: 25;
}
</style>
