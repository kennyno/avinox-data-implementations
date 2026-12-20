import { useEffect, useState } from 'react'

/** The preview counts as settled once its viewport has kept one size this long. */
const VIEWPORT_QUIET_MS = 120

/**
 * Reports whether the preview is still finding its size after a fullscreen step, so it can stay hidden
 * until it shows video and widgets once at their final scale.
 *
 * @param {object} options - Settle inputs.
 * @param {{ width: number, height: number }} options.viewportSize - Measured editor viewport.
 * @param {'off'|'player'|'clean'} options.previewFullscreenMode - Current fullscreen preview step.
 * @param {boolean} options.windowSettling - Whether the window is still entering or leaving fullscreen.
 * @returns {boolean} Whether the preview is still settling.
 */
export function usePreviewSettle({ viewportSize, previewFullscreenMode, windowSettling }) {
  const [settledMode, setSettledMode] = useState(previewFullscreenMode)
  const settling = settledMode !== previewFullscreenMode

  // Every viewport resize restarts the quiet period; it only starts once the window itself is done.
  useEffect(() => {
    if (!settling || windowSettling) return undefined
    const timer = setTimeout(() => setSettledMode(previewFullscreenMode), VIEWPORT_QUIET_MS)
    return () => clearTimeout(timer)
  }, [previewFullscreenMode, settling, viewportSize.height, viewportSize.width, windowSettling])

  return settling || windowSettling
}
