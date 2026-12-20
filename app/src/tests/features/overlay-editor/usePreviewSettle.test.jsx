import { act, renderHook } from '@testing-library/react'
import { afterEach, describe, expect, test, vi } from 'vite-plus/test'
import { usePreviewSettle } from '@/features/overlay-editor/hooks/usePreviewSettle'

function renderSettle(initialProps) {
  return renderHook((props) => usePreviewSettle(props), { initialProps })
}

describe('usePreviewSettle', () => {
  afterEach(() => {
    vi.useRealTimers()
  })

  test('stays settling through the window resize and every viewport step, then settles once quiet', () => {
    vi.useFakeTimers()
    const small = { width: 1200, height: 600 }
    const { result, rerender } = renderSettle({ viewportSize: small, previewFullscreenMode: 'off', windowSettling: false })
    expect(result.current).toBe(false)

    rerender({ viewportSize: small, previewFullscreenMode: 'player', windowSettling: true })
    expect(result.current).toBe(true)
    act(() => vi.advanceTimersByTime(500))
    expect(result.current).toBe(true)

    rerender({ viewportSize: { width: 1500, height: 700 }, previewFullscreenMode: 'player', windowSettling: false })
    act(() => vi.advanceTimersByTime(100))
    rerender({ viewportSize: { width: 1920, height: 900 }, previewFullscreenMode: 'player', windowSettling: false })
    act(() => vi.advanceTimersByTime(100))
    expect(result.current).toBe(true)

    act(() => vi.advanceTimersByTime(20))
    expect(result.current).toBe(false)
  })
})
