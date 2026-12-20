/**
 * Editable grade bands: threshold and color per band, with add, remove and reset controls.
 */

import { Plus, RotateCcw, Trash2 } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { BlurInput } from '@/components/ui/blur-input'
import HexColorPicker from '@/components/ui/hex-color-picker'
import { Label } from '@/components/ui/label'
import { useTranslation } from 'react-i18next'
import {
  GRADE_BAND_STEP,
  MIN_GRADE_BANDS,
  addGradeBand,
  defaultGradeBands,
  gradeBandLimits,
  removeGradeBand,
  setGradeBandColor,
  setGradeBandFrom,
} from '../utils/gradeBands'
import { CONTROL_CLASS } from './widgetFormControls'

const LABEL_CLASS = 'p-0 text-[0.667rem] text-muted-foreground uppercase font-bold'
const ROW_BUTTON_CLASS = 'text-muted-foreground hover:text-foreground'
const ADD_BUTTON_CLASS = 'shadow-none text-muted-foreground hover:bg-surface-elevated hover:text-foreground [&_svg]:size-[0.9rem]'

/**
 * One grade band: its starting grade, color and remove control.
 *
 * @param {object} props - Component props.
 * @param {object} props.band - Band row.
 * @param {{ min: number|undefined, max: number|undefined }} props.limits - Thresholds the band may take.
 * @param {boolean} props.removable - Whether removing keeps the minimum band count.
 * @param {Function} props.onFromChange - Receives the typed threshold.
 * @param {Function} props.onColorChange - Receives the picked color.
 * @param {Function} props.onRemove - Removes the band.
 * @returns {JSX.Element} Rendered row.
 */
function GradeBandRow({ band, limits, removable, onFromChange, onColorChange, onRemove }) {
  const { t } = useTranslation()
  return (
    <div className="flex items-center gap-1">
      <div className="relative min-w-0 flex-1">
        <BlurInput
          type="number"
          value={band.from}
          min={limits.min}
          max={limits.max}
          step={GRADE_BAND_STEP}
          onChange={(event) => onFromChange(event.target.value)}
          aria-label={t('widget-editor.gradeBandFrom', 'From grade')}
          className={`${CONTROL_CLASS} pr-16`}
        />
        <span className="pointer-events-none absolute inset-y-0 right-8 flex items-center text-[0.741rem] font-mono text-muted-foreground">%</span>
      </div>
      <HexColorPicker
        value={band.color}
        onChange={onColorChange}
        showValue={false}
        className="shrink-0"
        triggerClassName="w-9 flex-none justify-center px-0"
      />
      <Button
        variant="ghost"
        size="toolbar-icon"
        className={ROW_BUTTON_CLASS}
        disabled={!removable}
        onClick={onRemove}
        aria-label={t('widget-editor.removeGradeBand', 'Remove band')}
      >
        <Trash2 />
      </Button>
    </div>
  )
}

/**
 * Renders a widget's grade bands.
 *
 * @param {object} props - Component props.
 * @param {string} props.type - Widget type whose manifest defaults the reset restores.
 * @param {object[]} props.bands - Current bands.
 * @param {Function} props.setBands - Receives the next bands.
 * @returns {JSX.Element} Rendered list.
 */
export default function GradeBandList({ type, bands, setBands }) {
  const { t } = useTranslation()
  return (
    <>
      <div className="flex items-center justify-between gap-2 px-1">
        <Label className={LABEL_CLASS}>{t('widget-editor.gradeBands', 'Bands (from grade)')}</Label>
        <div className="flex items-center gap-1">
          <Button
            variant="outline"
            size="toolbar-icon"
            className={ADD_BUTTON_CLASS}
            onClick={() => setBands(defaultGradeBands(type))}
            aria-label={t('widget-editor.resetGradeBands', 'Reset default bands')}
            title={t('widget-editor.resetGradeBands', 'Reset default bands')}
          >
            <RotateCcw />
          </Button>
          <Button
            variant="outline"
            size="toolbar-icon"
            className={ADD_BUTTON_CLASS}
            onClick={() => setBands(addGradeBand(bands))}
            aria-label={t('widget-editor.addGradeBand', 'Add band')}
          >
            <Plus />
          </Button>
        </div>
      </div>
      {bands.map((band, index) => (
        <GradeBandRow
          key={index}
          band={band}
          limits={gradeBandLimits(bands, index)}
          removable={bands.length > MIN_GRADE_BANDS}
          onFromChange={(value) => setBands(setGradeBandFrom(bands, index, value))}
          onColorChange={(color) => setBands(setGradeBandColor(bands, index, color))}
          onRemove={() => setBands(removeGradeBand(bands, index))}
        />
      ))}
    </>
  )
}
