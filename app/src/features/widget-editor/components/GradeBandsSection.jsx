/**
 * Grade coloring controls for the elevation profile: the mode toggle and its grade bands.
 */

import { TrendingUp } from 'lucide-react'
import { Label } from '@/components/ui/label'
import { SectionHeading } from '@/components/ui/section-heading'
import { useTranslation } from 'react-i18next'
import GradeBandList from './GradeBandList'
import { ToggleField } from './widgetFormControls'

const TOGGLE_LABEL_CLASS = 'p-0 text-[0.667rem] text-muted-foreground uppercase font-bold'

/**
 * Renders the grade coloring section of the elevation editor.
 *
 * @param {object} props - Component props.
 * @param {object} props.widget - Elevation widget.
 * @param {Function} props.updateWidgetData - Updates widget data.
 * @returns {JSX.Element} Rendered section.
 */
export default function GradeBandsSection({ widget, updateWidgetData }) {
  const { t } = useTranslation()
  const { coloring, grade_bands: bands, grade_color_area: colorArea } = widget.data
  const byGrade = coloring === 'grade'
  const setBands = (next) => updateWidgetData(widget.id, { grade_bands: next })

  return (
    <div className="space-y-3">
      <SectionHeading
        icon={TrendingUp}
        title={t('widget-editor.gradeColors', 'Grade Colors')}
        trailing={
          <ToggleField
            label={t('widget-editor.gradeColors', 'Grade Colors')}
            checked={byGrade}
            onCheckedChange={(checked) => updateWidgetData(widget.id, { coloring: checked ? 'grade' : 'solid' })}
          />
        }
      />
      {byGrade ? (
        <>
          <div className="flex items-center justify-between gap-2 px-1">
            <Label className={TOGGLE_LABEL_CLASS}>{t('widget-editor.gradeColorArea', 'Color Area Too')}</Label>
            <ToggleField
              label={t('widget-editor.gradeColorArea', 'Color Area Too')}
              checked={colorArea}
              onCheckedChange={(checked) => updateWidgetData(widget.id, { grade_color_area: checked })}
            />
          </div>
          <GradeBandList type={widget.type} bands={bands} setBands={setBands} />
          <p className="px-1 text-[0.741rem] text-muted-foreground">
            {t(
              'widget-editor.gradeBandsHint',
              'Grades below the first band use its color. Stretches without grade data keep the line and area colors.',
            )}
          </p>
        </>
      ) : null}
    </div>
  )
}
