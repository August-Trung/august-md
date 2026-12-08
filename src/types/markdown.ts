export type ReadingTheme = 'system' | 'augustDark' | 'augustLight' | 'githubLight' | 'sepia'
export type ResolvedTheme = 'augustDark' | 'augustLight' | 'githubLight' | 'sepia'
export type FontFamilyOption = 'sans' | 'serif' | 'mono'
export type ContentWidthOption = 'narrow' | 'medium' | 'wide' | 'full'

export interface ReaderSettings {
  language: 'vi' | 'en'
  theme: ReadingTheme
  fontFamily: FontFamilyOption
  fontSize: number
  lineHeight: number
  contentWidth: ContentWidthOption
  showFrontmatter: boolean
  showLineNumbers: boolean
  leftSidebarOpen: boolean
  rightSidebarOpen: boolean
  securityGuard: boolean
  accentInsensitiveSearch: boolean
}

export interface MarkdownFilePayload {
  path: string
  fileName: string
  dirPath: string
  content: string
  sizeBytes: number
  modifiedAt: string
  lineCount: number
}

export interface TreeNode {
  name: string
  path: string
  isDir: boolean
  children: TreeNode[]
}

export interface SearchMatchLine {
  lineNumber: number
  lineText: string
}

export interface SearchFileResult {
  filePath: string
  fileName: string
  relativePath: string
  matches: SearchMatchLine[]
}

export interface WorkspaceRecord {
  id: string
  name: string
  rootPath: string
  isPinned: boolean
  lastOpenedAt: string
}

export interface RecentFileRecord {
  id: string
  filePath: string
  title: string
  isPinned: boolean
  lastScrollY: number
  lastOpenedAt: string
}

export interface OpenTabRecord {
  id: string
  filePath: string
  tabOrder: number
  scrollY: number
  isActive: boolean
}

export interface OpenTabInput {
  id: string
  filePath: string
  tabOrder: number
  scrollY: number
  isActive: boolean
}

export interface AppBootstrap {
  settings: Record<string, string>
  workspaces: WorkspaceRecord[]
  recentFiles: RecentFileRecord[]
  openTabs: OpenTabRecord[]
  initialFiles: string[]
}

export interface TocItem {
  id: string
  text: string
  level: number
}

export interface DocumentStats {
  words: number
  characters: number
  readingMinutes: number
  lines: number
  sizeBytes: number
  modifiedAt: string
}

export interface SecurityFinding {
  kind: string
  reason: string
  snippet: string
}

export interface ParsedMarkdownResult {
  html: string
  rawHtml: string
  securityFindings: SecurityFinding[]
  toc: TocItem[]
  frontmatter: Record<string, unknown> | null
  title: string
  stats: DocumentStats
}

export interface OpenTabState {
  id: string
  filePath: string
  fileName: string
  dirPath: string
  content: string
  previousContent: string | null
  hasUnseenDiff: boolean
  diffMode: boolean
  editMode: boolean
  userEdited: boolean
  trustUnsafeHtml: boolean
  securityDismissed: boolean
  pendingReviewId: string | null
  pendingReviewTitle: string | null
  parsed: ParsedMarkdownResult | null
  scrollY: number
  loading: boolean
  error: string | null
  modifiedAt: string
  sizeBytes: number
  lineCount: number
}

export interface AgentConfigStatus {
  id: string
  name: string
  configPath: string
  detected: boolean
  connected: boolean
}

export interface DataLocationInfo {
  currentDir: string
  defaultDir: string
  isCustom: boolean
}

export interface AgentArtifactItem {
  path: string
  fileName: string
  source: string
  modifiedAt: string
  modifiedMs: number
  sizeBytes: number
}

export type ReviewTag = 'FIX' | 'CUT' | 'CLARIFY' | 'NOTE'

export interface ReviewCommentRecord {
  id: string
  filePath: string
  headingText: string
  selectedText: string
  tag: ReviewTag
  commentText: string
  createdAt: string
}
