import { useId, useState } from 'react'
import { useI18n, type Key } from '../i18n'
import { EXAMPLES } from './commands/lexicon'
import { interpret, type CmdScope, type Ctx, type Interpretation, type Proposal } from './commands/interpret'
import type { HslBand } from './recipeEdit'

export type AiState = 'idle' | 'loading' | 'ready' | 'failed'

interface Props {
  /** Giá trị hiện tại và khoảng của thanh (do Editor cung cấp). */
  ctx: Ctx
  /** Trạng thái mặt nạ AI: lệnh về Da, Nền, Người cần mặt nạ (tải lười). */
  ai: AiState
  /** Ảnh không có người: ba vùng AI không dùng được. */
  noPerson: boolean
  /** Còn chỗ cho một lớp mới (tối đa 16). */
  canAddLayer: boolean
  /** Lớp của vùng đã có trong Recipe (vùng AI chưa có lớp thì cần chỗ cho lớp mới). */
  hasLayer: (scope: CmdScope) => boolean
  /** Cần mặt nạ AI (gọi khi lệnh có đề xuất trên vùng AI). */
  onNeedMasks: () => void
  /** Áp các thay đổi đã chọn trong một thao tác (một bước Undo). */
  onApply: (items: Array<{ scope: CmdScope; key: string; to: number }>) => void
  disabled?: boolean
}

type Why = 'unsupported' | 'atLimit' | 'noPerson' | 'unavailable' | 'limit' | 'pending'

/** Lý do một dòng không áp được (null = áp được). */
function whyNot(p: Proposal, props: Pick<Props, 'ai' | 'noPerson' | 'canAddLayer' | 'hasLayer'>): Why | null {
  if (p.unsupported) return 'unsupported'
  if (p.atLimit) return 'atLimit'
  if (p.scope !== 'whole') {
    if (props.ai === 'idle' || props.ai === 'loading') return 'pending'
    if (props.ai === 'failed') return 'unavailable'
    if (props.noPerson) return 'noPerson'
    if (!props.hasLayer(p.scope) && !props.canAddLayer) return 'limit'
  }
  return null
}

const num = (v: number) => (Number.isInteger(v) ? String(v) : String(Number(v.toFixed(2))))

/**
 * Lệnh câu chữ (spec GĐ1d6c4 mục 3): ô nhập một câu (tiếng Anh hoặc tiếng Việt) → danh sách thay đổi đề xuất (giá trị cũ → mới, sửa được, bỏ chọn được) → Apply hoặc Cancel.
 * **Recipe không đổi cho đến khi bấm Apply** (BR-008, AC-FR-022-01); Apply là một thao tác (một bước Undo). Bộ diễn giải chạy cục bộ trong trình duyệt, không có yêu cầu mạng.
 */
export function CommandBox({ ctx, ai, noPerson, canAddLayer, hasLayer, onNeedMasks, onApply, disabled }: Props) {
  const { t, lang } = useI18n()
  const id = useId()
  const [text, setText] = useState('')
  const [result, setResult] = useState<Interpretation | null>(null)
  const [off, setOff] = useState<Set<string>>(new Set())
  const [edited, setEdited] = useState<Record<string, number>>({})

  const run = () => {
    const r = interpret(text, ctx)
    setResult(r)
    setOff(new Set())
    setEdited({})
    if (r.proposals.some((p) => p.scope !== 'whole' && !p.unsupported)) onNeedMasks()
  }
  const cancel = () => {
    setResult(null)
    setOff(new Set())
    setEdited({})
  }

  const rows = (result?.proposals ?? []).map((p) => ({ p, why: whyNot(p, { ai, noPerson, canAddLayer, hasLayer }) }))
  const pending = rows.some((r) => r.why === 'pending')
  const chosen = rows.filter((r) => r.why === null && !off.has(r.p.id))
  const apply = () => {
    if (chosen.length === 0) return
    onApply(chosen.map(({ p }) => ({ scope: p.scope, key: p.key, to: edited[p.id] ?? p.to })))
    setText('')
    cancel()
  }

  const scopeName = (s: CmdScope) => t(`editor.scope.${s}` as Key)
  const controlName = (p: Proposal): string => {
    if (p.prop === 'hsl') return t('editor.hsl.sat', { band: t(`editor.hsl.band.${p.band as HslBand}` as Key) })
    if (p.prop === 'temp') return t(p.scope === 'whole' ? 'editor.control.kelvin' : 'editor.region.temp')
    return t(`editor.control.${p.prop}` as Key)
  }
  const examples = EXAMPLES[lang === 'vi' ? 'vi' : 'en']

  return (
    <section className="command-box" aria-label={t('editor.cmd.title')}>
      <form
        className="command-form"
        onSubmit={(e) => {
          e.preventDefault()
          if (text.trim() !== '') run()
        }}
      >
        <label htmlFor={id}>{t('editor.cmd.label')}</label>
        <div className="command-row">
          <input
            id={id}
            type="text"
            value={text}
            disabled={disabled}
            maxLength={200}
            placeholder={t('editor.cmd.placeholder')}
            autoComplete="off"
            onChange={(e) => setText(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                setText('')
                cancel()
              }
            }}
          />
          <button type="submit" className="button" disabled={disabled || text.trim() === ''}>
            {t('editor.cmd.submit')}
          </button>
        </div>
      </form>
      {result !== null ? (
        <div className="command-result" role="status">
          {rows.length === 0 ? (
            <>
              <p>{t('editor.cmd.none')}</p>
              <ul className="command-examples">
                {examples.map((ex) => (
                  <li key={ex}>
                    <button type="button" className="link-button" onClick={() => setText(ex)}>
                      {ex}
                    </button>
                  </li>
                ))}
              </ul>
            </>
          ) : (
            <>
              <p className="command-title">{t('editor.cmd.proposed')}</p>
              <ul className="command-list">
                {rows.map(({ p, why }) => {
                  const usable = why === null
                  const rid = `${id}-${p.id}`
                  return (
                    <li key={p.id} className={usable ? '' : 'is-off'}>
                      <label htmlFor={rid}>
                        <input id={rid} type="checkbox" checked={usable && !off.has(p.id)} disabled={!usable} onChange={(e) => setOff((cur) => {
                          const next = new Set(cur)
                          if (e.target.checked) next.delete(p.id)
                          else next.add(p.id)
                          return next
                        })} />
                        {scopeName(p.scope)}: {controlName(p)}
                      </label>
                      {usable ? (
                        <span className="command-values">
                          {num(p.from)} →{' '}
                          <input
                            type="number"
                            aria-label={t('editor.cmd.valueLabel', { name: `${scopeName(p.scope)}: ${controlName(p)}` })}
                            value={edited[p.id] ?? p.to}
                            step="any"
                            onChange={(e) => {
                              const v = Number(e.target.value)
                              if (Number.isFinite(v)) setEdited((cur) => ({ ...cur, [p.id]: v }))
                            }}
                          />
                        </span>
                      ) : (
                        <span className="field-hint">{t(`editor.cmd.why.${why}` as Key)}</span>
                      )}
                    </li>
                  )
                })}
              </ul>
              {result.unrecognized.length > 0 ? <p className="field-hint">{t('editor.cmd.partial', { text: result.unrecognized.join(' · ') })}</p> : null}
              {pending ? <p className="field-hint">{t('editor.region.finding')}</p> : null}
              <div className="region-actions">
                <button type="button" className="button button-primary" disabled={chosen.length === 0 || pending} onClick={apply}>
                  {t('editor.cmd.apply', { n: chosen.length })}
                </button>
                <button type="button" className="button" onClick={cancel}>
                  {t('editor.cmd.cancel')}
                </button>
              </div>
            </>
          )}
        </div>
      ) : null}
    </section>
  )
}
