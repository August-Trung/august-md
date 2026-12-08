import { invoke } from '@tauri-apps/api/core'
import type {
  AgentArtifactItem,
  AgentConfigStatus,
  AppBootstrap,
  DataLocationInfo,
  MarkdownFilePayload,
  OpenTabInput,
  RecentFileRecord,
  ReviewCommentRecord,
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

  saveMarkdownFile(path: string, content: string): Promise<void> {
    return invoke('save_markdown_file', { path, content })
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

  scanAgentArtifacts(extraRoots: string[]): Promise<AgentArtifactItem[]> {
    return invoke('scan_agent_artifacts', { extraRoots })
  },

  showInExplorer(path: string): Promise<void> {
    return invoke('show_in_explorer', { path })
  },

  openExternalUrl(url: string): Promise<void> {
    return invoke('open_external_url', { url })
  },

  listReviewComments(filePath: string): Promise<ReviewCommentRecord[]> {
    return invoke('list_review_comments', { filePath })
  },

  addReviewComment(
    filePath: string,
    headingText: string,
    selectedText: string,
    tag: string,
    commentText: string,
  ): Promise<ReviewCommentRecord> {
    return invoke('add_review_comment', {
      filePath,
      headingText,
      selectedText,
      tag,
      commentText,
    })
  },

  deleteReviewComment(id: string): Promise<void> {
    return invoke('delete_review_comment', { id })
  },

  clearReviewComments(filePath: string): Promise<void> {
    return invoke('clear_review_comments', { filePath })
  },

  submitReviewDecision(
    reviewId: string,
    status: string,
    summaryNote: string,
    userEdited: boolean,
  ): Promise<void> {
    return invoke('submit_review_decision', {
      reviewId,
      status,
      summaryNote,
      userEdited,
    })
  },

  detectAgentConfigs(): Promise<AgentConfigStatus[]> {
    return invoke('detect_agent_configs')
  },

  installMcpForAgent(agentId: string): Promise<string> {
    return invoke('install_mcp_for_agent', { agentId })
  },

  getDataLocation(): Promise<DataLocationInfo> {
    return invoke('get_data_location')
  },

  changeDataLocation(newDir: string | null): Promise<DataLocationInfo> {
    return invoke('change_data_location', { newDir })
  },
}
