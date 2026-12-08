import MarkdownIt from 'markdown-it'
import anchor from 'markdown-it-anchor'
import footnote from 'markdown-it-footnote'
import taskLists from 'markdown-it-task-lists'
import hljs from 'highlight.js'
import katex from 'katex'
import yaml from 'js-yaml'
import DOMPurify from 'dompurify'
import { convertFileSrc } from '@tauri-apps/api/core'
import type {
  DocumentStats,
  ParsedMarkdownResult,
  ResolvedTheme,
  SecurityFinding,
  TocItem,
} from '@/types/markdown'

export function stripVietnameseAccents(str: string): string {
  return str
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/đ/g, 'd')
    .replace(/Đ/g, 'D')
}

function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}

function slugifyHeading(text: string): string {
  return (
    text
      .toLowerCase()
      .trim()
      .replace(/[^\p{L}\p{N}\s-]/gu, '')
      .replace(/\s+/g, '-')
      .replace(/-+/g, '-') || 'section'
  )
}

function resolveLocalPath(baseDir: string, relativeSrc: string): string {
  const cleanRel = relativeSrc.split('#')[0].split('?')[0]
  if (/^(https?:|data:|blob:|asset:|mailto:|#)/i.test(relativeSrc)) {
    return relativeSrc
  }

  // Absolute Windows or Unix path
  if (/^([a-zA-Z]:[\\/]|\/)/.test(cleanRel)) {
    return convertFileSrc(cleanRel)
  }

  const normalizedBase = baseDir.replace(/\\/g, '/').replace(/\/+$/, '')
  const parts = normalizedBase.split('/')
  const relParts = cleanRel.replace(/\\/g, '/').split('/')

  for (const part of relParts) {
    if (!part || part === '.') continue
    if (part === '..') {
      if (parts.length > 1) parts.pop()
    } else {
      parts.push(part)
    }
  }

  const resolved = parts.join('/')
  return convertFileSrc(resolved)
}

function extractFrontmatter(raw: string): {
  frontmatter: Record<string, unknown> | null
  body: string
} {
  const match = raw.match(/^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)/)
  if (!match) {
    return { frontmatter: null, body: raw }
  }

  try {
    const parsed = yaml.load(match[1])
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
      return {
        frontmatter: parsed as Record<string, unknown>,
        body: raw.slice(match[0].length),
      }
    }
  } catch {
    // Malformed YAML frontmatter: render as regular markdown
  }

  return { frontmatter: null, body: raw }
}

function addMathPlugin(md: MarkdownIt): void {
  // Inline math: $...$
  md.inline.ruler.after('escape', 'math_inline', (state, silent) => {
    if (state.src[state.pos] !== '$') return false
    if (state.src[state.pos + 1] === '$') return false

    const nextChar = state.src[state.pos + 1]
    if (!nextChar || nextChar === ' ' || nextChar === '\t' || nextChar === '\n') {
      return false
    }

    let pos = state.pos + 1
    while (pos < state.posMax) {
      if (state.src[pos] === '\\') {
        pos += 2
        continue
      }
      if (state.src[pos] === '$') {
        const prevChar = state.src[pos - 1]
        if (prevChar === ' ' || prevChar === '\t' || prevChar === '\n') {
          return false
        }
        const afterChar = state.src[pos + 1]
        if (afterChar && /[0-9]/.test(afterChar)) {
          return false
        }
        const content = state.src.slice(state.pos + 1, pos)
        if (!content.trim()) return false
        if (!silent) {
          const token = state.push('math_inline', 'math', 0)
          token.content = content
        }
        state.pos = pos + 1
        return true
      }
      if (state.src[pos] === '\n') return false
      pos++
    }
    return false
  })

  // Block math: $$...$$
  md.block.ruler.after('blockquote', 'math_block', (state, startLine, endLine, silent) => {
    const startPos = state.bMarks[startLine] + state.tShift[startLine]
    const maxPos = state.eMarks[startLine]
    if (startPos + 2 > maxPos) return false
    if (state.src.slice(startPos, startPos + 2) !== '$$') return false

    const firstLineRest = state.src.slice(startPos + 2, maxPos).trim()
    // Single-line $$ ... $$
    if (firstLineRest.endsWith('$$') && firstLineRest.length > 2) {
      if (silent) return true
      const token = state.push('math_block', 'math', 0)
      token.block = true
      token.content = firstLineRest.slice(0, -2).trim()
      token.map = [startLine, startLine + 1]
      state.line = startLine + 1
      return true
    }

    let nextLine = startLine + 1
    let found = false
    while (nextLine < endLine) {
      const lineStart = state.bMarks[nextLine] + state.tShift[nextLine]
      const lineEnd = state.eMarks[nextLine]
      const lineText = state.src.slice(lineStart, lineEnd).trim()
      if (lineText === '$$' || lineText.endsWith('$$')) {
        found = true
        break
      }
      nextLine++
    }

    if (!found) return false
    if (silent) return true

    const lines: string[] = []
    if (firstLineRest) lines.push(firstLineRest)
    for (let i = startLine + 1; i < nextLine; i++) {
      lines.push(state.src.slice(state.bMarks[i], state.eMarks[i]))
    }
    const lastLineText = state.src
      .slice(state.bMarks[nextLine] + state.tShift[nextLine], state.eMarks[nextLine])
      .trim()
    if (lastLineText !== '$$') {
      lines.push(lastLineText.slice(0, -2))
    }

    const token = state.push('math_block', 'math', 0)
    token.block = true
    token.content = lines.join('\n').trim()
    token.map = [startLine, nextLine + 1]
    state.line = nextLine + 1
    return true
  })

  md.renderer.rules.math_inline = (tokens, idx) => {
    const tex = tokens[idx].content
    try {
      return katex.renderToString(tex, { throwOnError: false, displayMode: false })
    } catch {
      return `<code>${escapeHtml(tex)}</code>`
    }
  }

  md.renderer.rules.math_block = (tokens, idx) => {
    const tex = tokens[idx].content
    try {
      return `<div class="amd-math-block">${katex.renderToString(tex, {
        throwOnError: false,
        displayMode: true,
      })}</div>`
    } catch {
      return `<pre><code>${escapeHtml(tex)}</code></pre>`
    }
  }
}

function transformCallouts(html: string): string {
  const calloutMap: Record<string, { label: string; cls: string }> = {
    NOTE: { label: 'Note', cls: 'note' },
    TIP: { label: 'Tip', cls: 'tip' },
    IMPORTANT: { label: 'Important', cls: 'important' },
    WARNING: { label: 'Warning', cls: 'warning' },
    CAUTION: { label: 'Caution', cls: 'caution' },
  }

  return html.replace(
    /<blockquote>\s*<p>\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*(?:<br\s*\/?>)?([\s\S]*?)<\/blockquote>/g,
    (_match, type: string, rest: string) => {
      const meta = calloutMap[type] ?? calloutMap.NOTE
      return `<div class="amd-callout amd-callout-${meta.cls}"><div class="amd-callout-title">${meta.label}</div><div class="amd-callout-body"><p>${rest}</div></div>`
    },
  )
}

function computeStats(
  rawBody: string,
  sizeBytes: number,
  modifiedAt: string,
  lineCount: number,
): DocumentStats {
  const stripped = rawBody
    .replace(/```[\s\S]*?```/g, ' ')
    .replace(/[#>*`~\[\]()!|-]/g, ' ')
  const words = stripped.trim() ? stripped.trim().split(/\s+/).length : 0
  const characters = rawBody.length
  const readingMinutes = Math.max(1, Math.ceil(words / 220))

  return {
    words,
    characters,
    readingMinutes,
    lines: lineCount,
    sizeBytes,
    modifiedAt,
  }
}

export function parseMarkdownDocument(
  rawContent: string,
  dirPath: string,
  fileName: string,
  sizeBytes: number,
  modifiedAt: string,
  lineCount: number,
): ParsedMarkdownResult {
  const { frontmatter, body } = extractFrontmatter(rawContent)
  const toc: TocItem[] = []
  const slugCounts = new Map<string, number>()

  const md = new MarkdownIt({
    html: true,
    linkify: true,
    typographer: true,
    breaks: false,
  })

  md.use(taskLists, { enabled: false, label: true })
  md.use(footnote)
  addMathPlugin(md)

  md.use(anchor, {
    slugify: (s: string) => {
      const base = slugifyHeading(s)
      const count = slugCounts.get(base) ?? 0
      slugCounts.set(base, count + 1)
      return count === 0 ? base : `${base}-${count}`
    },
    callback: (token, info) => {
      const level = Number(token.tag.slice(1))
      if (level >= 1 && level <= 6) {
        toc.push({
          id: info.slug,
          text: info.title,
          level,
        })
      }
    },
  })

  // Custom fenced code block renderer (Mermaid, Math, Highlight.js + Copy)
  md.renderer.rules.fence = (tokens, idx) => {
    const token = tokens[idx]
    const info = token.info.trim()
    const lang = info.split(/\s+/)[0]?.toLowerCase() ?? ''
    const code = token.content

    if (lang === 'mermaid') {
      const encoded = encodeURIComponent(code)
      return `<div class="amd-mermaid" data-mermaid="${encoded}">
        <div class="amd-mermaid-toolbar">
          <span class="amd-mermaid-badge">Mermaid</span>
          <div class="amd-mermaid-actions">
            <button type="button" class="amd-mermaid-copy-png" title="Copy diagram as PNG">Copy PNG</button>
            <button type="button" class="amd-mermaid-zoom" title="Zoom diagram">Zoom</button>
          </div>
        </div>
        <div class="amd-mermaid-canvas">
          <pre class="amd-mermaid-loading">${escapeHtml(code)}</pre>
        </div>
      </div>`
    }

    if (lang === 'math' || lang === 'latex' || lang === 'katex') {
      try {
        return `<div class="amd-math-block">${katex.renderToString(code, {
          throwOnError: false,
          displayMode: true,
        })}</div>`
      } catch {
        // Fallback to code block
      }
    }

    let highlighted = ''
    let resolvedLang = lang || 'text'
    if (lang && hljs.getLanguage(lang)) {
      highlighted = hljs.highlight(code, { language: lang, ignoreIllegals: true }).value
    } else if (lang) {
      const auto = hljs.highlightAuto(code)
      highlighted = auto.value
      resolvedLang = lang
    } else {
      highlighted = escapeHtml(code)
    }

    const lines = highlighted.split('\n')
    if (lines[lines.length - 1] === '') lines.pop()
    const lineHtml = lines
      .map((line, i) => `<span class="amd-code-line" data-line="${i + 1}">${line || ' '}</span>`)
      .join('\n')

    const rawEncoded = encodeURIComponent(code)
    return `<div class="amd-code-block">
      <div class="amd-code-header">
        <span class="amd-code-lang">${escapeHtml(resolvedLang)}</span>
        <button type="button" class="amd-copy-btn" data-copy-code="${rawEncoded}">Copy</button>
      </div>
      <pre class="hljs"><code>${lineHtml}</code></pre>
    </div>`
  }

  // Local image resolution
  const defaultImageRender =
    md.renderer.rules.image ??
    ((tokens, idx, options, _env, self) => self.renderToken(tokens, idx, options))

  md.renderer.rules.image = (tokens, idx, options, env, self) => {
    const token = tokens[idx]
    const src = token.attrGet('src')
    if (src && dirPath) {
      token.attrSet('src', resolveLocalPath(dirPath, src))
    }
    token.attrSet('loading', 'lazy')
    return defaultImageRender(tokens, idx, options, env, self)
  }

  // Open external links safely
  const defaultLinkOpen =
    md.renderer.rules.link_open ??
    ((tokens, idx, options, _env, self) => self.renderToken(tokens, idx, options))

  md.renderer.rules.link_open = (tokens, idx, options, env, self) => {
    const token = tokens[idx]
    const href = token.attrGet('href')
    if (href && /^https?:\/\//i.test(href)) {
      token.attrSet('target', '_blank')
      token.attrSet('rel', 'noopener noreferrer')
    }
    return defaultLinkOpen(tokens, idx, options, env, self)
  }

  const rawHtml = md.render(body)
  const calloutHtml = transformCallouts(rawHtml)
  const wrappedTablesHtml = wrapTablesWithToolbar(calloutHtml)
  const { sanitizedHtml, securityFindings } = scanAndSanitizeHtml(wrappedTablesHtml)

  const fmTitle =
    frontmatter && typeof frontmatter.title === 'string' ? frontmatter.title : null
  const h1Title = toc.find((item) => item.level === 1)?.text ?? null
  const title = fmTitle || h1Title || fileName

  const stats = computeStats(body, sizeBytes, modifiedAt, lineCount)

  return {
    html: sanitizedHtml,
    rawHtml: wrappedTablesHtml,
    securityFindings,
    toc,
    frontmatter,
    title,
    stats,
  }
}

function wrapTablesWithToolbar(html: string): string {
  return html.replace(/<table>([\s\S]*?)<\/table>/g, (_match, inner: string) => {
    return `<div class="amd-table-wrap">
      <div class="amd-table-toolbar">
        <button type="button" class="amd-table-copy-btn">Copy Table</button>
        <button type="button" class="amd-table-expand-btn">Expand</button>
      </div>
      <div class="amd-table-scroll"><table>${inner}</table></div>
    </div>`
  })
}

function scanAndSanitizeHtml(html: string): {
  sanitizedHtml: string
  securityFindings: SecurityFinding[]
} {
  const findings: SecurityFinding[] = []
  const doc = new DOMParser().parseFromString(html, 'text/html')

  const dangerousTags = ['script', 'iframe', 'object', 'embed', 'form']
  for (const tag of dangerousTags) {
    const els = doc.body.querySelectorAll(tag)
    els.forEach((el) => {
      if (findings.length < 20) {
        findings.push({
          kind: `<${tag}>`,
          reason: `Executable or embedded <${tag}> tag`,
          snippet: el.outerHTML.slice(0, 140),
        })
      }
    })
  }

  const allEls = doc.body.querySelectorAll('*')
  allEls.forEach((el) => {
    for (const attr of Array.from(el.attributes)) {
      const name = attr.name.toLowerCase()
      const val = attr.value.trim()
      if (name.startsWith('on') && findings.length < 20) {
        findings.push({
          kind: `${name}=`,
          reason: 'Inline JavaScript event handler',
          snippet: `<${el.tagName.toLowerCase()} ${name}="${val.slice(0, 80)}">`,
        })
      } else if (
        (name === 'href' || name === 'src') &&
        /^javascript:/i.test(val) &&
        findings.length < 20
      ) {
        findings.push({
          kind: 'javascript:',
          reason: 'JavaScript URI execution link',
          snippet: `${name}="${val.slice(0, 90)}"`,
        })
      }
    }
  })

  const sanitizedHtml = DOMPurify.sanitize(html, {
    ADD_TAGS: ['math', 'semantics', 'mrow', 'mi', 'mo', 'mn', 'msup', 'msub', 'mfrac', 'mtext', 'annotation'],
    ADD_ATTR: [
      'data-mermaid',
      'data-copy-code',
      'data-line',
      'target',
      'rel',
      'loading',
      'open',
      'xmlns',
    ],
    ALLOW_UNKNOWN_PROTOCOLS: true,
  })

  return { sanitizedHtml, securityFindings: findings }
}

export const DEMO_MARKDOWN_CONTENT = `---
title: August Md — Interactive Demo
author: August Desktop Ecosystem
version: 1.4.0
tags: [markdown, viewer, mermaid, katex]
---

# Welcome to August Md

**August Md** là trình đọc Markdown desktop siêu nhẹ, tối ưu tốc độ mở tức thì và hỗ trợ đầy đủ tài liệu kỹ thuật hiện đại.

> [!TIP]
> Bạn có thể bôi đen bất kỳ đoạn chữ nào ở đây để thử **Ghi chú Review**, hoặc bấm vào bảng, ảnh, sơ đồ Mermaid để trải nghiệm các tính năng phóng to & copy nhanh!

## 1. Bảng biểu chuẩn GFM (Copy & Phóng to)

| Tính năng | Công nghệ | Trạng thái | Ghi chú |
|---|---|---|---|
| Desktop Shell | Tauri 2 + Rust | Sẵn sàng | Dung lượng ~6.5 MB |
| Database | SQLite (WAL) | Sẵn sàng | Tự chọn thư mục lưu |
| Math Formula | KaTeX | Sẵn sàng | Inline & Block |
| Diagrams | Mermaid.js | Sẵn sàng | Copy PNG / Save SVG |

## 2. Code Block (Syntax Highlight & Copy)

\`\`\`typescript
export function greet(name: string): string {
  return \`Hello from August Md, \${name}!\`
}
\`\`\`

## 3. Công thức toán học (KaTeX)

Công thức năng lượng: $E = mc^2$ hoặc phương trình bậc hai:

$$
x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}
$$

## 4. Sơ đồ kiến trúc (Mermaid)

\`\`\`mermaid
flowchart LR
  A[Markdown File] --> B[markdown-it + KaTeX]
  B --> C[DOMPurify Guard]
  C --> D[August Md Canvas]
\`\`\`
`

export function buildStandaloneHtml(
  title: string,
  bodyHtml: string,
  theme: ResolvedTheme,
): string {
  const palette: Record<ResolvedTheme, { bg: string; fg: string; muted: string; border: string; codeBg: string; accent: string }> = {
    augustDark: {
      bg: '#0F1117',
      fg: '#E6E8EE',
      muted: '#9CA3AF',
      border: '#2B3040',
      codeBg: '#161922',
      accent: '#FF6B35',
    },
    augustLight: {
      bg: '#FAFAFA',
      fg: '#1E2430',
      muted: '#64748B',
      border: '#E2E8F0',
      codeBg: '#F1F5F9',
      accent: '#E85A2A',
    },
    githubLight: {
      bg: '#FFFFFF',
      fg: '#1F2328',
      muted: '#656D76',
      border: '#D0D7DE',
      codeBg: '#F6F8FA',
      accent: '#0969DA',
    },
    sepia: {
      bg: '#F4ECD8',
      fg: '#3B2E1E',
      muted: '#78664E',
      border: '#DCCBA8',
      codeBg: '#EAE0C8',
      accent: '#B45309',
    },
  }
  const c = palette[theme]

  return `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>${escapeHtml(title)}</title>
  <style>
    body {
      margin: 0;
      padding: 40px 24px;
      background: ${c.bg};
      color: ${c.fg};
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      line-height: 1.7;
    }
    article {
      max-width: 840px;
      margin: 0 auto;
    }
    h1, h2, h3, h4 { margin-top: 1.6em; margin-bottom: 0.6em; line-height: 1.3; }
    h1, h2 { padding-bottom: 0.3em; border-bottom: 1px solid ${c.border}; }
    a { color: ${c.accent}; text-decoration: none; }
    a:hover { text-decoration: underline; }
    code { font-family: "Cascadia Code", "JetBrains Mono", Consolas, monospace; font-size: 0.9em; background: ${c.codeBg}; padding: 2px 5px; border-radius: 4px; }
    pre { background: ${c.codeBg}; padding: 14px 16px; border-radius: 8px; overflow-x: auto; border: 1px solid ${c.border}; }
    pre code { background: transparent; padding: 0; }
    .amd-code-header { display: flex; justify-content: space-between; font-size: 12px; color: ${c.muted}; margin-bottom: 6px; }
    .amd-copy-btn { display: none; }
    blockquote { margin: 1em 0; padding: 8px 16px; border-left: 4px solid ${c.accent}; background: ${c.codeBg}; border-radius: 0 6px 6px 0; }
    table { width: 100%; border-collapse: collapse; margin: 1.2em 0; }
    th, td { border: 1px solid ${c.border}; padding: 8px 12px; text-align: left; }
    th { background: ${c.codeBg}; }
    img { max-width: 100%; border-radius: 6px; }
    .amd-callout { padding: 12px 16px; border-left: 4px solid ${c.accent}; background: ${c.codeBg}; border-radius: 0 6px 6px 0; margin: 1em 0; }
    .amd-callout-title { font-weight: 700; margin-bottom: 4px; }
  </style>
</head>
<body>
  <article>${bodyHtml}</article>
</body>
</html>`
}
