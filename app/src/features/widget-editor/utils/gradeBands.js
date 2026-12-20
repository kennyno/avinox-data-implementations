/**
 * Pure edits of an elevation profile's grade bands.
 *
 * Bands are `{ from, color }` rows in strictly ascending `from` order (grade percent); the
 * renderer rejects any other order, so every edit here keeps the order intact.
 */

import { WIDGET_TYPE_DEFINITIONS } from '@/lib/widget/widget-catalog'

/** Smallest step between neighbouring band thresholds, in grade percent. */
export const GRADE_BAND_STEP = 0.5

/** The renderer needs at least this many bands. */
export const MIN_GRADE_BANDS = 2

/** Grade added above the last band when a band is appended. */
const APPENDED_BAND_SPAN = 3

/**
 * Thresholds a band may take without passing its neighbours.
 *
 * @param {object[]} bands - Current bands.
 * @param {number} index - Edited band.
 * @returns {{ min: number|undefined, max: number|undefined }} Inclusive limits; undefined where unbounded.
 */
export function gradeBandLimits(bands, index) {
  return {
    min: index > 0 ? bands[index - 1].from + GRADE_BAND_STEP : undefined,
    max: index < bands.length - 1 ? bands[index + 1].from - GRADE_BAND_STEP : undefined,
  }
}

/**
 * Sets a band's threshold, clamped between its neighbours. Text that is not a number leaves the bands unchanged.
 *
 * @param {object[]} bands - Current bands.
 * @param {number} index - Edited band.
 * @param {string|number} value - Typed threshold.
 * @returns {object[]} Next bands.
 */
export function setGradeBandFrom(bands, index, value) {
  const typed = value === '' ? NaN : Number(value)
  if (!Number.isFinite(typed)) return bands
  const { min = -Infinity, max = Infinity } = gradeBandLimits(bands, index)
  const from = Math.min(Math.max(typed, min), max)
  return bands.map((band, position) => (position === index ? { ...band, from } : band))
}

/**
 * @param {object[]} bands - Current bands.
 * @param {number} index - Edited band.
 * @param {string} color - Picked color.
 * @returns {object[]} Next bands.
 */
export function setGradeBandColor(bands, index, color) {
  return bands.map((band, position) => (position === index ? { ...band, color } : band))
}

/**
 * Appends a band a few percent steeper than the last, in the last band's color.
 *
 * @param {object[]} bands - Current bands.
 * @returns {object[]} Next bands.
 */
export function addGradeBand(bands) {
  const last = bands[bands.length - 1]
  return [...bands, { from: last.from + APPENDED_BAND_SPAN, color: last.color }]
}

/**
 * Removes a band; the minimum band count stays.
 *
 * @param {object[]} bands - Current bands.
 * @param {number} index - Removed band.
 * @returns {object[]} Next bands.
 */
export function removeGradeBand(bands, index) {
  if (bands.length <= MIN_GRADE_BANDS) return bands
  return bands.filter((_, position) => position !== index)
}

/**
 * The manifest's default bands for a widget type, as fresh rows a widget can own.
 *
 * @param {string} type - Widget type whose defaults carry grade bands.
 * @returns {object[]} Default bands.
 */
export function defaultGradeBands(type) {
  return WIDGET_TYPE_DEFINITIONS[type].defaults.grade_bands.map((band) => ({ ...band }))
}
