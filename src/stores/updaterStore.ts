import { defineStore } from 'pinia'
import { ref, shallowRef } from 'vue'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { relaunch } from '@tauri-apps/plugin-process'
import { useUiStore } from '@/stores/uiStore'

export const useUpdaterStore = defineStore('updater', () => {
  const checking = ref(false)
  const downloading = ref(false)
  const dialogVisible = ref(false)
  const progressPercent = ref(0)
  const downloadedBytes = ref(0)
  const totalBytes = ref(0)
  const statusText = ref('')
  const availableUpdate = shallowRef<Update | null>(null)

  async function checkForUpdate(silent = false): Promise<void> {
    if (checking.value || downloading.value) return
    checking.value = true
    const ui = useUiStore()

    try {
      const update = await check()
      if (update) {
        availableUpdate.value = update
        dialogVisible.value = true
      } else {
        availableUpdate.value = null
        if (!silent) {
          ui.showToast('Bạn đang sử dụng phiên bản mới nhất.', 'success')
        }
      }
    } catch (err) {
      if (!silent) {
        ui.showToast(
          `Không thể kiểm tra cập nhật: ${err instanceof Error ? err.message : String(err)}`,
          'error',
        )
      }
    } finally {
      checking.value = false
    }
  }

  async function installAndRestart(): Promise<void> {
    const update = availableUpdate.value
    if (!update || downloading.value) return

    const ui = useUiStore()
    downloading.value = true
    progressPercent.value = 0
    downloadedBytes.value = 0
    totalBytes.value = 0
    statusText.value = 'Đang tải bản cập nhật...'

    try {
      await update.downloadAndInstall((event) => {
        if (event.event === 'Started') {
          totalBytes.value = event.data.contentLength ?? 0
        } else if (event.event === 'Progress') {
          downloadedBytes.value += event.data.chunkLength
          if (totalBytes.value > 0) {
            progressPercent.value = Math.min(
              100,
              Math.round((downloadedBytes.value / totalBytes.value) * 100),
            )
          }
        } else if (event.event === 'Finished') {
          progressPercent.value = 100
          statusText.value = 'Đang cài đặt và khởi động lại...'
        }
      })

      await relaunch()
    } catch (err) {
      downloading.value = false
      statusText.value = ''
      ui.showToast(
        `Cập nhật thất bại: ${err instanceof Error ? err.message : String(err)}`,
        'error',
      )
    }
  }

  return {
    checking,
    downloading,
    dialogVisible,
    progressPercent,
    downloadedBytes,
    totalBytes,
    statusText,
    availableUpdate,
    checkForUpdate,
    installAndRestart,
  }
})
