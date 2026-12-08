# August Md

Fast, offline-first, privacy-first Markdown desktop reader and workspace viewer built with **Tauri 2 + Rust + Vue 3 + Vuetify 3 + SQLite**.

## Features

- **Multi-Tab Reading & Session Restore:** Open multiple `.md`, `.markdown`, and `.mdx` files in tabs; tabs and scroll positions are automatically restored on restart via SQLite (`august_md.db`).
- **Workspace Explorer:** Browse any folder with fast Rust directory scanning, filename filtering, pinned/recent history, and full-text workspace search (`Ctrl+Shift+F`).
- **Accurate, High-Speed Rendering:**
  - Full GitHub Flavored Markdown (tables, task lists, footnotes, autolinks, strikethrough)
  - GitHub Callouts (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`)
  - Syntax-highlighted code blocks (`highlight.js`) with language badge, 1-click Copy, and optional line numbers
  - Inline & block math (`KaTeX`)
  - Lazy-hydrated `Mermaid` diagrams with theme sync and click-to-zoom preview
  - Collapsible YAML Frontmatter metadata card
  - Automatic local image resolution (`./`, `../`)
- **4 Reading Themes:** `August Dark`, `August Light`, `GitHub Light`, and `Sepia Paper`, plus customizable font family, font size, line height, and reading width.
- **Desktop Integration:** Live file watching, drag-and-drop files/folders, single-instance CLI/Explorer support, Export to standalone HTML, and Print / Save as PDF.

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+O` | Open Markdown file |
| `Ctrl+Shift+O` | Open workspace folder |
| `Ctrl+P` | Quick Open |
| `Ctrl+F` | Find in current document |
| `Ctrl+Shift+F` | Search across workspace |
| `Ctrl+B` | Toggle left sidebar |
| `Ctrl+W` | Close active tab |
| `Ctrl+Tab` | Next tab |
