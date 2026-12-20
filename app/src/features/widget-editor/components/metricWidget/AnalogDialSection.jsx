import { Gauge } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { SectionHeading } from '@/components/ui/section-heading'
import { ColorField, SliderField } from '../widgetFormControls'

/**
 * Analog dial controls: scale ticks, the redline band and the needle.
 *
 * @param {object} props
 * @param {object} props.data Analog gauge display variant.
 * @param {(patch: object) => void} props.updateVariant Applies a committed variant change.
 * @param {(patch: object) => void} props.updateVariantDraft Applies a live variant change during a drag.
 * @param {() => void} props.onCommit Commits the pending draft.
 */
export default function AnalogDialSection({ data, updateVariant, updateVariantDraft, onCommit }) {
  const { t } = useTranslation()
  return (
    <div className="space-y-4">
      <SectionHeading icon={Gauge} title={t('widget-editor.analogDial', 'Dial')} />
      <div className="grid grid-cols-2 gap-4">
        <SliderField
          editable
          label={t('widget-editor.tickLength', 'Tick Length')}
          value={data.tick_length}
          min={0}
          max={100}
          step={1}
          integerDisplay
          valueDisplay={`${data.tick_length}`}
          suffix="px"
          onSliderChange={(tick_length) => updateVariantDraft({ tick_length })}
          onSliderCommit={onCommit}
        />
        <ColorField
          label={t('widget-editor.tickColor', 'Tick Color')}
          value={data.tick_color}
          onChange={(tick_color) => updateVariant({ tick_color })}
        />
        <SliderField
          editable
          label={t('widget-editor.needleWidth', 'Needle Width')}
          value={data.needle_width}
          min={1}
          max={100}
          step={1}
          integerDisplay
          valueDisplay={`${data.needle_width}`}
          suffix="px"
          onSliderChange={(needle_width) => updateVariantDraft({ needle_width })}
          onSliderCommit={onCommit}
        />
        <ColorField
          label={t('widget-editor.needleColor', 'Needle Color')}
          value={data.needle_color}
          onChange={(needle_color) => updateVariant({ needle_color })}
        />
        <SliderField
          editable
          label={t('widget-editor.redlineStart', 'Redline Start')}
          value={data.redline_start}
          min={0}
          max={1}
          step={0.01}
          valueScale={100}
          valueDisplay={`${Math.round(data.redline_start * 100)}`}
          suffix="%"
          onSliderChange={(redline_start) => updateVariantDraft({ redline_start })}
          onSliderCommit={onCommit}
        />
        <ColorField
          label={t('widget-editor.redlineColor', 'Redline Color')}
          value={data.redline_color}
          onChange={(redline_color) => updateVariant({ redline_color })}
        />
      </div>
    </div>
  )
}
