import { beforeAll, describe, expect, test, vi } from 'vite-plus/test'
import { fireEvent, render, screen } from '@testing-library/react'
import '@/i18n'
import GradeBandsSection from '@/features/widget-editor/components/GradeBandsSection'
import {
  GRADE_BAND_STEP,
  addGradeBand,
  defaultGradeBands,
  gradeBandLimits,
  removeGradeBand,
  setGradeBandColor,
  setGradeBandFrom,
} from '@/features/widget-editor/utils/gradeBands'
import { normalizeTemplateConfig } from '@/lib/template/template-normalization'
import { WIDGET_TYPE_DEFINITIONS } from '@/lib/widget/widget-catalog'

beforeAll(() => {
  globalThis.ResizeObserver = class ResizeObserver {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
})

const BANDS = [
  { from: -100, color: '#5aa9e6' },
  { from: 0, color: '#4caf50' },
  { from: 6, color: '#e63946' },
]

describe('grade band edits', () => {
  test('a threshold stays between its neighbours', () => {
    expect(gradeBandLimits(BANDS, 0)).toEqual({ min: undefined, max: -GRADE_BAND_STEP })
    expect(gradeBandLimits(BANDS, 1)).toEqual({ min: -100 + GRADE_BAND_STEP, max: 6 - GRADE_BAND_STEP })
    expect(setGradeBandFrom(BANDS, 1, '3')[1].from).toBe(3)
    expect(setGradeBandFrom(BANDS, 1, '9')[1].from).toBe(6 - GRADE_BAND_STEP)
    expect(setGradeBandFrom(BANDS, 1, '-200')[1].from).toBe(-100 + GRADE_BAND_STEP)
    expect(setGradeBandFrom(BANDS, 2, '40')[2].from).toBe(40)
  })

  test('text that is not a number leaves the bands unchanged', () => {
    expect(setGradeBandFrom(BANDS, 1, '')).toBe(BANDS)
    expect(setGradeBandFrom(BANDS, 1, 'abc')).toBe(BANDS)
  })

  test('recolors one band, appends a steeper one, and keeps the minimum count', () => {
    expect(setGradeBandColor(BANDS, 2, '#000000')[2]).toEqual({ from: 6, color: '#000000' })
    expect(addGradeBand(BANDS).at(-1)).toEqual({ from: 9, color: '#e63946' })
    expect(removeGradeBand(BANDS, 0)).toEqual(BANDS.slice(1))
    const two = BANDS.slice(0, 2)
    expect(removeGradeBand(two, 0)).toBe(two)
    expect(BANDS).toHaveLength(3)
  })

  test('default bands grade descents as well as climbs and come as fresh rows', () => {
    const bands = defaultGradeBands('elevation')
    expect(bands).toEqual(WIDGET_TYPE_DEFINITIONS.elevation.defaults.grade_bands)
    expect(bands[0]).not.toBe(WIDGET_TYPE_DEFINITIONS.elevation.defaults.grade_bands[0])
    expect(bands.filter((band) => band.from < 0).length).toBeGreaterThan(1)
  })

  test('manifest defaults are solid with strictly ascending bands', () => {
    const { coloring, grade_bands, grade_color_area } = WIDGET_TYPE_DEFINITIONS.elevation.defaults
    expect(coloring).toBe('solid')
    expect(grade_color_area).toBe(true)
    for (let index = 1; index < grade_bands.length; index++) expect(grade_bands[index].from).toBeGreaterThan(grade_bands[index - 1].from)
  })

  test('elevation plots saved before grade coloring materialize its defaults and keep explicit values', () => {
    const result = normalizeTemplateConfig(
      {
        rasters: [],
        plots: [
          { id: 'plot-1', value: 'elevation', x: 30, y: 40, point_label: {} },
          { id: 'plot-2', value: 'elevation', x: 30, y: 40, point_label: {}, coloring: 'grade', grade_bands: BANDS },
        ],
      },
      {},
    )
    expect(result.plots[0].coloring).toBe('solid')
    expect(result.plots[0].grade_bands).toEqual(WIDGET_TYPE_DEFINITIONS.elevation.defaults.grade_bands)
    expect(result.plots[1].coloring).toBe('grade')
    expect(result.plots[1].grade_bands).toEqual(BANDS)
  })
})

describe('grade bands section', () => {
  function renderSection(overrides = {}) {
    const updateWidgetData = vi.fn()
    const widget = {
      id: 'elevation',
      type: 'elevation',
      category: 'plots',
      data: { ...WIDGET_TYPE_DEFINITIONS.elevation.defaults, grade_bands: BANDS, ...overrides },
    }
    render(<GradeBandsSection widget={widget} updateWidgetData={updateWidgetData} />)
    return updateWidgetData
  }

  test('solid mode shows only the toggle, which switches to grade', () => {
    const update = renderSection()
    expect(screen.queryByRole('button', { name: 'Add band' })).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('switch', { name: 'Grade Colors' }))
    expect(update).toHaveBeenLastCalledWith('elevation', { coloring: 'grade' })
  })

  test('grade mode edits bands through their rows', () => {
    const update = renderSection({ coloring: 'grade' })
    fireEvent.click(screen.getByRole('button', { name: 'Add band' }))
    expect(update.mock.calls.at(-1)[1].grade_bands).toHaveLength(4)
    fireEvent.click(screen.getAllByRole('button', { name: 'Remove band' })[0])
    expect(update.mock.calls.at(-1)[1].grade_bands).toEqual(BANDS.slice(1))
    const from = screen.getAllByRole('spinbutton', { name: 'From grade' })[1]
    fireEvent.change(from, { target: { value: '4' } })
    fireEvent.blur(from)
    expect(update.mock.calls.at(-1)[1].grade_bands[1].from).toBe(4)
    fireEvent.click(screen.getByRole('switch', { name: 'Color Area Too' }))
    expect(update).toHaveBeenLastCalledWith('elevation', { grade_color_area: false })
  })

  test('reset restores the default bands', () => {
    const update = renderSection({ coloring: 'grade' })
    fireEvent.click(screen.getByRole('button', { name: 'Reset default bands' }))
    expect(update).toHaveBeenLastCalledWith('elevation', { grade_bands: defaultGradeBands('elevation') })
  })

  test('the last two bands cannot be removed', () => {
    renderSection({ coloring: 'grade', grade_bands: BANDS.slice(0, 2) })
    for (const button of screen.getAllByRole('button', { name: 'Remove band' })) expect(button).toBeDisabled()
  })
})
