import { describe, expect, test } from 'vite-plus/test'
import { WIDGET_TYPE_DEFINITIONS } from '@/lib/widget/widget-catalog'

const CLIMB_METRICS = ['climb_distance_remaining', 'climb_ascent_remaining', 'climb_grade_remaining', 'climb_progress']
const locales = import.meta.glob('@/i18n/locales/*-translation.json', { eager: true, import: 'default' })

describe('climb metrics', () => {
  test.each(CLIMB_METRICS)('%s is a derived cycling metric', (type) => {
    const definition = WIDGET_TYPE_DEFINITIONS[type]
    expect(definition.category).toBe('cycling')
    expect(definition.activity.column.input).toBe(false)
    expect(definition.activity.sources).toEqual([type])
  })

  test('every locale names every climb metric', () => {
    for (const [path, translation] of Object.entries(locales)) {
      for (const type of CLIMB_METRICS) {
        expect(translation.widgets.types[type], `${path} ${type}`).toEqual({
          name: expect.any(String),
          shortName: expect.any(String),
        })
      }
    }
  })
})
