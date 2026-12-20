import { beforeAll, describe, expect, test, vi } from 'vite-plus/test'
import { fireEvent, render, screen } from '@testing-library/react'
import '@/i18n'
import ClimbDisplaySection from '@/features/widget-editor/components/metricWidget/ClimbDisplaySection'
import { defaultGradeBands } from '@/features/widget-editor/utils/gradeBands'
import { normalizeTemplateConfig } from '@/lib/template/template-normalization'
import { WIDGET_TYPE_DEFINITIONS } from '@/lib/widget/widget-catalog'

beforeAll(() => {
  globalThis.ResizeObserver = class ResizeObserver {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
})

describe('climb widget', () => {
  test('is a cycling widget showing the next climb, with the elevation grade bands', () => {
    const definition = WIDGET_TYPE_DEFINITIONS.climb
    expect(definition.category).toBe('cycling')
    expect(definition.defaults).toMatchObject({ display_type: 'climb', between_climbs: 'next', unit_system: 'metric' })
    expect(defaultGradeBands('climb')).toEqual(WIDGET_TYPE_DEFINITIONS.elevation.defaults.grade_bands)
  })

  test('saved climb widgets materialize their defaults and inherit the text font and color', () => {
    const result = normalizeTemplateConfig(
      { rasters: [], values: [{ id: 'climb-1', value: 'climb', x: 10, y: 20 }] },
      { font_text: 'Teko.ttf', color_text: '#123456' },
    )
    const [climb] = result.values
    expect(climb).toMatchObject({ display_type: 'climb', label_font: 'Teko.ttf', label_color: '#123456', between_climbs: 'next' })
    expect(climb.grade_bands).toEqual(defaultGradeBands('climb'))
  })
})

describe('climb display section', () => {
  function renderSection(overrides = {}) {
    const updateWidgetData = vi.fn()
    const widget = {
      id: 'climb-1',
      type: 'climb',
      category: 'values',
      data: { ...WIDGET_TYPE_DEFINITIONS.climb.defaults, font: 'Inter.ttf', label_font: 'Inter.ttf', ...overrides },
    }
    render(<ClimbDisplaySection widget={widget} updateWidgetData={updateWidgetData} updateWidgetDraft={vi.fn()} commitWidgetDraft={vi.fn()} />)
    return updateWidgetData
  }

  test('edits both labels', () => {
    const update = renderSection()
    const field = screen.getByDisplayValue('NEXT CLIMB')
    fireEvent.change(field, { target: { value: 'NEXT UP' } })
    fireEvent.blur(field)
    expect(update).toHaveBeenLastCalledWith('climb-1', { next_label: 'NEXT UP' })
  })

  test('reset restores the climb default bands', () => {
    const update = renderSection({
      grade_bands: [
        { from: -100, color: '#000000' },
        { from: 0, color: '#ffffff' },
      ],
    })
    fireEvent.click(screen.getByRole('button', { name: 'Reset default bands' }))
    expect(update).toHaveBeenLastCalledWith('climb-1', { grade_bands: defaultGradeBands('climb') })
  })
})
