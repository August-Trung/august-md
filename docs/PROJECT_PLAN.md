# August Md — Project Plan

## 1. Vision
**August Md** is a fast, offline-first, privacy-first desktop Markdown reader and workspace viewer built on the August desktop ecosystem (`Tauri 2 + Rust + Vue 3 + TypeScript + Vuetify 3 + SQLite`). It is designed to render technical documentation, notes, and long-form Markdown files with accuracy, speed, and zero lag.

## 2. Core Scope (v1.0.0)
- **Multi-Tab Reading & Session Restore:** Open multiple `.md`/`.markdown`/`.mdx` files in tabs, reorder/close tabs, and restore open tabs and scroll positions via SQLite on restart.
- **Workspace Explorer:** Open any folder, browse `.md` files with fast Rust directory scanning (ignoring `.git`, `node_modules`, `target`, `dist`, etc.), quick filename filter, and pinned/recent files.
- **High-Speed, Accurate Markdown Rendering:**
  - Full GitHub Flavored Markdown (GFM): tables, task lists, strikethrough, autolinks, footnotes.
  - GitHub-style Callouts (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`).
  - Syntax-highlighted code blocks (`highlight.js`) with language badge, 1-click Copy button, and optional line numbers.
  - Math formulas (`KaTeX` inline & block).
  - Diagrams (`Mermaid`) rendered lazily via `IntersectionObserver` with theme synchronization and click-to-zoom modal.
  - YAML Frontmatter parsed into a clean collapsible metadata card.
  - Local relative image resolution (`./`, `../`) via Tauri asset protocol.
- **Navigation & Search:**
  - Auto-generated Table of Contents (TOC) with active-heading scroll spy.
  - Document stats (word count, character count, reading time, file size, modified date).
  - In-file find (`Ctrl+F`) with match highlighting and next/prev navigation.
  - Workspace full-text search (`Ctrl+Shift+F`) executed in Rust with line-level previews.
  - Quick Open (`Ctrl+P`) across workspace and recent files.
- **Reading Customization & Themes:**
  - 4 curated themes: `August Dark`, `August Light`, `GitHub Light`, `Sepia`.
  - Configurable font family (Sans / Serif / Mono), font size, line height, and reading column width.
- **Desktop Integration & Export:**
  - Live file watching (`notify`, debounced 150ms) with scroll preservation.
  - Drag-and-drop files or folders into the window.
  - Single-instance handling + CLI argument support (`august-md.exe <file.md>`) for Windows Explorer "Open with".
  - Export to standalone self-contained HTML and Print / Save as PDF.

## 3. Tech Stack
- **Desktop Shell & Backend:** Tauri 2, Rust (2021 edition), `rusqlite` (bundled SQLite), `notify`, `walkdir`, `serde`, `thiserror`.
- **Frontend:** Vue 3.5+, TypeScript, Vuetify 3+, Pinia, `@mdi/font`, Vite.
- **Markdown Pipeline:** `markdown-it`, `markdown-it-anchor`, `markdown-it-task-lists`, `markdown-it-footnote`, `highlight.js`, `katex`, `mermaid`, `js-yaml`.
