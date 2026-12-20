import { act, renderHook } from '@testing-library/react'
import { afterEach, describe, expect, test, vi } from 'vite-plus/test'
import usePreviewFullscreenWindow from '@/features/app-shell/hooks/usePreviewFullscreenWindow'

describe('usePreviewFullscreenWindow', () => {
  afterEach(() => {
    vi.useRealTimers()
  })

  test('reports the window as settling from each switch until it has had time to resize', async () => {
    vi.useFakeTimers()
    const { result, rerender } = renderHook(({ fullscreen }) => usePreviewFullscreenWindow(fullscreen), { initialProps: { fullscreen: false } })
    expect(result.current).toBe(false)

    rerender({ fullscreen: true })
    expect(result.current).toBe(true)
    await act(() => vi.runAllTimersAsync())
    expect(result.current).toBe(false)

    rerender({ fullscreen: false })
    expect(result.current).toBe(true)
    await act(() => vi.runAllTimersAsync())
    expect(result.current).toBe(false)
  })
})
