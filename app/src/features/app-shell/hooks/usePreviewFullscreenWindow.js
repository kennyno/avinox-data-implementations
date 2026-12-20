import { useEffect, useState } from 'react'
import * as backend from '@/api/backend'

/** Time the window is given to finish resizing after it enters or leaves fullscreen. */
const WINDOW_SETTLE_MS = 150

function setWindowFullscreen(fullscreen) {
  if (!backend.hasTauriRuntime()) return Promise.resolve()
  return import('@tauri-apps/api/window')
    .then(({ getCurrentWindow }) => getCurrentWindow().setFullscreen(fullscreen))
    .catch((error) => console.error('Failed to change window fullscreen:', error))
}

/**
 * Keeps the desktop window fullscreen while the preview is fullscreen, and restores it on exit.
 *
 * @param {boolean} previewFullscreen - Whether the preview fills the screen.
 * @returns {boolean} Whether the window is still resizing to match, so the preview can stay hidden meanwhile.
 */
export default function usePreviewFullscreenWindow(previewFullscreen) {
  const [settledFullscreen, setSettledFullscreen] = useState(previewFullscreen)

  useEffect(() => {
    if (settledFullscreen === previewFullscreen) return undefined

    let cancelled = false
    setWindowFullscreen(previewFullscreen)
      .then(() => new Promise((resolve) => setTimeout(resolve, WINDOW_SETTLE_MS)))
      .then(() => {
        if (!cancelled) setSettledFullscreen(previewFullscreen)
      })
    return () => {
      cancelled = true
    }
  }, [previewFullscreen, settledFullscreen])

  return settledFullscreen !== previewFullscreen
}
