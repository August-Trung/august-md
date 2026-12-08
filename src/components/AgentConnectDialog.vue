<script setup lang="ts">
import { ref, watch } from 'vue'
import { tauriCommands } from '@/services/tauriCommands'
import { useUiStore } from '@/stores/uiStore'
import type { AgentConfigStatus } from '@/types/markdown'

const ui = useUiStore()
const agents = ref<AgentConfigStatus[]>([])
const loading = ref(false)
const installingId = ref<string | null>(null)

const ruleSnippet = `# Markdown & Plan Review
When presenting implementation plans, technical specs, or long Markdown reports to the user:
- Use the \`august-md\` MCP tool \`present_markdown\` with \`mode: "review"\` to open the plan in August Md and wait for user approval/feedback before coding.
- Use \`present_markdown\` with \`mode: "read"\` to display rich reports, tables, or Mermaid diagrams cleanly instead of dumping long walls of text in chat.`

async function refresh() {
  loading.value = true
  try {
    agents.value = await tauriCommands.detectAgentConfigs()
  } finally {
    loading.value = false
  }
}

async function connectAgent(id: string) {
  installingId.value = id
  try {
    const path = await tauriCommands.installMcpForAgent(id)
    ui.showToast(`Đã kết nối MCP vào ${path}`, 'success')
    await refresh()
  } catch (err) {
    ui.showToast(
      `Kết nối thất bại: ${err instanceof Error ? err.message : String(err)}`,
      'error',
    )
  } finally {
    installingId.value = null
  }
}

async function copyRuleSnippet() {
  await navigator.clipboard.writeText(ruleSnippet)
  ui.showToast('Đã copy Agent Rule — dán vào GEMINI.md / CLAUDE.md / AGENTS.md', 'success')
}

watch(
  () => ui.agentConnectVisible,
  (visible) => {
    if (visible) {
      refresh()
    }
  },
)
</script>

<template>
  <v-dialog v-model="ui.agentConnectVisible" max-width="580">
    <v-card class="pa-5" elevation="12">
      <div class="d-flex align-center justify-space-between mb-3">
        <div class="d-flex align-center ga-3">
          <v-avatar color="primary" variant="tonal" size="40">
            <v-icon>mdi-robot-outline</v-icon>
          </v-avatar>
          <div>
            <div class="text-h6 font-weight-bold">Kết nối AI Agents (MCP)</div>
            <div class="text-caption text-medium-emphasis">
              1-click kết nối để Antigravity, Claude Code, Cursor &amp; Codex tự mở plan/file .md sang August Md cho bạn đọc &amp; duyệt
            </div>
          </div>
        </div>
        <v-btn icon size="small" @click="ui.agentConnectVisible = false">
          <v-icon>mdi-close</v-icon>
        </v-btn>
      </div>

      <v-progress-linear v-if="loading" indeterminate color="primary" class="mb-3" />

      <div class="d-flex flex-column ga-2 mb-4">
        <div
          v-for="ag in agents"
          :key="ag.id"
          class="amd-agent-row d-flex align-center justify-space-between pa-3 rounded-lg"
        >
          <div class="overflow-hidden mr-3">
            <div class="d-flex align-center ga-2">
              <span class="font-weight-bold text-body-2">{{ ag.name }}</span>
              <v-chip
                size="x-small"
                :color="ag.connected ? 'success' : ag.detected ? 'warning' : 'default'"
                variant="tonal"
              >
                {{ ag.connected ? 'Connected' : ag.detected ? 'Detected' : 'Not Installed' }}
              </v-chip>
            </div>
            <div class="text-caption text-medium-emphasis text-truncate" :title="ag.configPath">
              {{ ag.configPath }}
            </div>
          </div>

          <v-btn
            size="small"
            :color="ag.connected ? 'secondary' : 'primary'"
            :variant="ag.connected ? 'tonal' : 'flat'"
            :loading="installingId === ag.id"
            @click="connectAgent(ag.id)"
          >
            {{ ag.connected ? 'Re-sync' : 'Connect' }}
          </v-btn>
        </div>
      </div>

      <div class="amd-howto-box pa-3 rounded mb-4 text-caption">
        <div class="font-weight-bold mb-1">Cách dùng sau khi bấm Connect:</div>
        <div>1. Bấm <strong>Connect</strong> ở trên rồi <strong>mở cuộc trò chuyện mới</strong> (hoặc reload Agent) để Agent nạp tool <code>august-md</code>.</div>
        <div>2. Bấm <strong>Copy Rule</strong> bên dưới dán vào Global Rules (hoặc dặn Agent mở plan bằng <code>august-md</code>).</div>
        <div>3. Khi Agent gọi <code>present_markdown</code>, app tự bật lên để bạn đọc, gắn ghi chú rồi bấm <strong>Approve / Send Feedback</strong>.</div>
      </div>

      <v-divider class="mb-3" />

      <div class="d-flex align-center justify-space-between mb-2">
        <span class="text-caption font-weight-bold text-uppercase text-medium-emphasis">
          Recommended Global Rule (GEMINI.md / CLAUDE.md / AGENTS.md)
        </span>
        <v-btn
          size="x-small"
          color="primary"
          variant="tonal"
          prepend-icon="mdi-content-copy"
          @click="copyRuleSnippet"
        >
          Copy Rule
        </v-btn>
      </div>
      <pre class="amd-rule-box pa-3 rounded text-caption">{{ ruleSnippet }}</pre>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.amd-agent-row {
  background: rgb(var(--v-theme-surface-variant));
  border: 1px solid rgba(var(--v-border-color), 0.16);
}

.amd-howto-box {
  background: rgba(var(--v-theme-primary), 0.08);
  border: 1px solid rgba(var(--v-theme-primary), 0.25);
  line-height: 1.55;
}

.amd-rule-box {
  margin: 0;
  white-space: pre-wrap;
  background: rgb(var(--v-theme-background));
  border: 1px solid rgba(var(--v-border-color), 0.2);
  font-family: 'Cascadia Code', 'JetBrains Mono', Consolas, monospace;
}
</style>
