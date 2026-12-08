import { invoke } from '@tauri-apps/api/core'
import type {
  AppBootstrap,
  MarkdownFilePayload,
  OpenTabInput,
  RecentFileRecord,
  SearchFileResult,
  TreeNode,
  WorkspaceRecord,
} from '@/types/markdown'

export const tauriCommands = {
  getAppBootstrap(): Promise<AppBootstrap> {
    return invoke('get_app_bootstrap')
  },

  readMarkdownFile(path: string): Promise<MarkdownFilePayload> {
    return invoke('read_markdown_file', { path })
  },

  scanWorkspaceTree(rootPath: string): Promise<TreeNode[]> {
    return invoke('scan_workspace_tree', { rootPath })
  },

  searchWorkspace(
    rootPath: string,
    query: string,
    maxResults = 50,
  ): Promise<SearchFileResult[]> {
    return invoke('search_workspace', { rootPath, query, maxResults })
  },

  exportHtmlFile(path: string, htmlContent: string): Promise<void> {
    return invoke('export_html_file', { path, htmlContent })
  },

  watchPaths(paths: string[]): Promise<void> {
    return invoke('watch_paths', { paths })
  },

  checkPathType(path: string): Promise<'dir' | 'markdown' | 'other'> {
    return invoke('check_path_type', { path })
  },

  saveSetting(key: string, value: string): Promise<void> {
    return invoke('save_setting', { key, value })
  },

  upsertWorkspace(rootPath: string): Promise<WorkspaceRecord> {
    return invoke('upsert_workspace', { rootPath })
  },

  toggleWorkspacePin(id: string, isPinned: boolean): Promise<void> {
    return invoke('toggle_workspace_pin', { id, isPinned })
  },

  removeWorkspace(id: string): Promise<void> {
    return invoke('remove_workspace', { id })
  },

  recordRecentFile(filePath: string, title: string): Promise<RecentFileRecord> {
    return invoke('record_recent_file', { filePath, title })
  },

  toggleRecentPin(id: string, isPinned: boolean): Promise<void> {
    return invoke('toggle_recent_pin', { id, isPinned })
  },

  removeRecentFile(id: string): Promise<void> {
    return invoke('remove_recent_file', { id })
  },

  syncOpenTabs(tabs: OpenTabInput[]): Promise<void> {
    return invoke('sync_open_tabs', { tabs })
  },

  updateTabScroll(filePath: string, scrollY: number): Promise<void> {
    return invoke('update_tab_scroll', { filePath, scrollY })
  },
}
