import { Mountain, TrendingUp, Type } from 'lucide-react'
import FontSelectField from '@/components/ui/font-select-field'
import { SectionHeading } from '@/components/ui/section-heading'
import { useAvailableFonts } from '@/hooks/useFonts'
import { useTranslation } from 'react-i18next'
import GradeBandList from '../GradeBandList'
import { FontSection } from '../widgetEditorSections'
import { ColorField, SelectField, SliderField, TextField } from '../widgetFormControls'

/**
 * Renders climb widget configuration controls.
 *
 * @param {object} props
 * @param {object} props.widget - Climb widget configuration.
 * @param {Function} props.updateWidgetData - Updates widget data.
 * @param {Function} props.updateWidgetDraft - Applies a live widget draft, published once per frame.
 * @param {Function} props.commitWidgetDraft - Commits the live widget draft.
 * @returns {JSX.Element} Climb controls.
 */
export default function ClimbDisplaySection({ widget, updateWidgetData, updateWidgetDraft, commitWidgetDraft }) {
  const { t } = useTranslation()
  const availableFonts = useAvailableFonts()
  const { data } = widget
  const update = (patch) => updateWidgetData(widget.id, patch)
  const updateDraft = (patch) => updateWidgetDraft(widget.id, patch)
  const commit = () => commitWidgetDraft(widget.id)

  return (
    <>
      <FontSection widget={widget} updateWidgetData={updateWidgetData} updateWidgetDraft={updateWidgetDraft} commitWidgetDraft={commitWidgetDraft} />

      <div className="space-y-4">
        <SectionHeading icon={Mountain} title={t('widget-editor.climb', 'Climb')} />
        <div className="grid grid-cols-2 items-end gap-4">
          <SelectField
            label={t('widget-editor.betweenClimbs', 'Between Climbs')}
            value={data.between_climbs}
            onValueChange={(between_climbs) => update({ between_climbs })}
            options={[
              { value: 'next', label: t('widget-editor.betweenClimbsNext', 'Show next climb') },
              { value: 'hide', label: t('widget-editor.betweenClimbsHide', 'Hide') },
            ]}
          />
          <SelectField
            label={t('widget-editor.unit', 'Unit')}
            value={data.unit_system}
            onValueChange={(unit_system) => update({ unit_system })}
            options={[
              { value: 'metric', label: 'km / m' },
              { value: 'imperial', label: 'mi / ft' },
            ]}
          />
        </div>
        <div className="grid grid-cols-2 gap-4">
          <SliderField
            editable
            integerDisplay
            label={t('widget-editor.profileWidth', 'Profile Width')}
            value={data.profile_width}
            min={40}
            max={1600}
            valueDisplay={`${Math.round(data.profile_width)}`}
            suffix="px"
            onSliderChange={(profile_width) => updateDraft({ profile_width })}
            onSliderCommit={commit}
          />
          <SliderField
            editable
            integerDisplay
            label={t('widget-editor.profileHeight', 'Profile Height')}
            value={data.profile_height}
            min={10}
            max={800}
            valueDisplay={`${Math.round(data.profile_height)}`}
            suffix="px"
            onSliderChange={(profile_height) => updateDraft({ profile_height })}
            onSliderCommit={commit}
          />
        </div>
        <SliderField
          editable
          label={t('widget-editor.remainingOpacity', 'Remaining Opacity')}
          value={data.remaining_opacity}
          min={0}
          max={1}
          step={0.05}
          valueScale={100}
          valueDisplay={`${Math.round(data.remaining_opacity * 100)}`}
          suffix="%"
          onSliderChange={(remaining_opacity) => updateDraft({ remaining_opacity })}
          onSliderCommit={commit}
        />
      </div>

      <div className="space-y-4">
        <SectionHeading icon={Type} title={t('widget-editor.label', 'Label')} />
        <div className="grid grid-cols-2 items-end gap-4">
          <TextField label={t('widget-editor.climbLabel', 'Climb Label')} value={data.label} onChange={(label) => update({ label })} />
          <TextField
            label={t('widget-editor.nextClimbLabel', 'Next Climb Label')}
            value={data.next_label}
            onChange={(next_label) => update({ next_label })}
          />
        </div>
        <SliderField
          editable
          integerDisplay
          label={t('widget-editor.labelFontSize', 'Label Font Size')}
          value={data.label_font_size}
          min={6}
          max={100}
          step={0.5}
          valueDisplay={`${data.label_font_size}`}
          suffix="px"
          onSliderChange={(label_font_size) => updateDraft({ label_font_size })}
          onSliderCommit={commit}
        />
        <div className="grid grid-cols-2 items-end gap-4">
          <FontSelectField
            label={t('widget-editor.labelFont', 'Label Font')}
            value={data.label_font}
            onValueChange={(label_font) => update({ label_font })}
            recommendedFonts={availableFonts.recommendedFonts}
            systemFonts={availableFonts.systemFonts}
            triggerClassName="h-9 border-border/70 bg-surface text-xs"
            labelClassName="text-[9px] text-muted-foreground uppercase font-bold"
          />
          <ColorField
            label={t('widget-editor.labelColor', 'Label Color')}
            value={data.label_color}
            onChange={(label_color) => update({ label_color })}
          />
        </div>
      </div>

      <div className="space-y-3">
        <SectionHeading icon={TrendingUp} title={t('widget-editor.gradeColors', 'Grade Colors')} />
        <GradeBandList type={widget.type} bands={data.grade_bands} setBands={(grade_bands) => update({ grade_bands })} />
      </div>
    </>
  )
}
