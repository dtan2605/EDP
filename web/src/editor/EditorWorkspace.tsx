import { AlertCircle, Download, History as HistoryIcon, Loader2, Palette, Redo2, RotateCcw, Undo2, WifiOff } from 'lucide-react'
import { useCallback, useEffect, useMemo, useReducer, useRef, useState } from 'react'
import { Link } from 'react-router'
import type { ImageItem } from '../api/images'
import { apiErrorMessage } from '../api/errors'
import { getHistory, restoreRevision, type HistoryItem, type RecipeEnvelope } from '../api/recipe'
import { previewUrl } from '../api/previews'
import { useI18n } from '../i18n'
import { useToast } from '../state/Toast'
import { BrushLayer } from './BrushLayer'
import { ConflictDialog } from './ConflictDialog'
import { CommandBox } from './CommandBox'
import { ControlsPanel } from './ControlsPanel'
import { MaskTools } from './MaskTools'
import { RegionOverlay } from './RegionOverlay'
import { RegionPanel } from './RegionPanel'
import { ScopeBar } from './ScopeBar'
import { typingIn } from './typingIn'
import { ZoomStage } from './ZoomStage'
import { canRedo, canUndo, initialState, reducer } from './editorState'
import type { EditorEngine } from './engine'
import { HistoryPanel } from './HistoryPanel'
import { setCurve, type Point } from './curve'
import { type CmdScope, type Ctx } from './commands/interpret'
import { clampControl, controlSpec, detailPart, getControl, getWb, resetControl, sameRecipe, setControl, setControls, setWb, type ControlId, type DetailPart, type Recipe, type Wb } from './recipeEdit'
import {
  addArea,
  addStroke,
  areaId,
  areaScope,
  areasOf,
  BRUSH_SIZE_SPEC,
  canCreateLayer,
  clearStrokes,
  findRegionLayer,
  getRegionValue,
  getInvert,
  hasMaskEdits,
  isArea,
  MASK_SPECS,
  needsAiMasks,
  NO_PERSON_LIMIT,
  personFraction,
  regionPlane,
  regionSpec,
  removeRegionLayer,
  renameArea,
  setInvert,
  setMaskValue,
  setRegionEnabled,
  setRegionValue,
  type MaskKey,
  type RegionKey,
  type Scope,
  type Stroke,
  type Target,
} from './regions'
import { useAutosave, type SaveApi } from './useAutosave'
import { useBrushSettings } from './useBrushSettings'
import type { MasksApi } from './useEditorSession'
import { useRenderLoop } from './useRenderLoop'
import { chooseWb, displayWb, wbFromSlider, type WbEstimate } from './wb'

interface Props {
  image: ImageItem
  initial: RecipeEnvelope
  themeLabel: string
  engine: EditorEngine
  estimate: WbEstimate | null
  /** Mặt nạ vùng của phiên (tải theo yêu cầu; spec GĐ1d6c3a). */
  masks: MasksApi
  /** Chỉ để test: thay cách lưu. */
  saveApi?: SaveApi
}

/**
 * Editor cơ bản (spec GĐ1d6c1): canvas xem trước realtime do WASM vẽ, thanh kéo Cơ bản, Tông, Màu, Undo, Redo, Reset to auto, Before/After (giữ phím `\`),
 * tự lưu, lịch sử và Restore, xung đột phiên bản; HSL và Chi tiết (GĐ1d6c2a); bộ chọn phạm vi Toàn ảnh, Da, Nền, Người với lớp phủ vùng (GĐ1d6c3a);
 * cọ, vùng tự vẽ, Feather, Expand, Invert (GĐ1d6c3b).
 */
export function EditorWorkspace({ image, initial, themeLabel, engine, estimate, masks, saveApi }: Props) {
  const { t, tk, date } = useI18n()
  const notify = useToast()
  const [state, dispatch] = useReducer(reducer, initial, (i: RecipeEnvelope) => initialState(i.recipe, i.revision))
  const canvas = useRef<HTMLCanvasElement | null>(null)
  const [before, setBefore] = useState(false)
  const [beforeEver, setBeforeEver] = useState(false)
  const [heldKey, setHeldKey] = useState(false)
  const [wbNotice, setWbNotice] = useState(false)
  const [showHistory, setShowHistory] = useState(false)
  const [history, setHistory] = useState<HistoryItem[] | null>(null)
  const [busy, setBusy] = useState(false)
  const [drawn, setDrawn] = useState<'half' | 'full' | null>(null)
  const [renderError, setRenderError] = useState(false)
  /** Một lần render treo quá lâu (xem `STALL_MS`); hết khi vẽ được ảnh kế tiếp. */
  const [stalled, setStalled] = useState(false)
  /** Thanh Chi tiết đang kéo thuộc phần nào của `detail` (khung tạm chỉ giữ phần này; spec GĐ1d6c2a mục 4.4). */
  const [dragPart, setDragPart] = useState<DetailPart | null>(null)
  /** Phạm vi chỉnh (chỉ giao diện, không nằm trong Recipe) và nút "Hiện vùng" (mặc định bật; spec GĐ1d6c3a mục 3). */
  const [scope, setScope] = useState<Scope>('whole')
  const [showRegion, setShowRegion] = useState(true)
  /** Đang bật cọ (Paint); chỉ giao diện. Cài đặt cọ nhớ theo trình duyệt. */
  const [painting, setPainting] = useState(false)
  const [brush, setBrush] = useBrushSettings()
  const areas = areasOf(state.recipe)
  // không có người, hoặc mặt nạ không tải được: ba nút vùng AI khóa và phạm vi về Toàn ảnh (vùng tự vẽ không phụ thuộc người nên không khóa)
  const noPerson = masks.data !== null && personFraction(masks.data) < NO_PERSON_LIMIT
  const regionsLocked = noPerson || masks.status === 'failed'
  // vùng tự vẽ đã bị xóa (Remove, Undo, Lịch sử) cũng về Toàn ảnh
  const scopeOk = scope === 'whole' ? true : isArea(scope) ? areas.some((a) => areaScope(a.id) === scope) : !regionsLocked
  const effScope: Scope = scopeOk ? scope : 'whole'
  const target: Target | null = effScope === 'whole' ? null : effScope
  const aiTarget = target !== null && !isArea(target)
  /** Vùng AI đang chờ mặt nạ AI (chưa chỉnh được). */
  const finding = aiTarget && masks.status !== 'ready'
  const paintActive = painting && target !== null && !finding

  const fullLong = Math.max(image.width ?? 0, image.height ?? 0) || 1
  useRenderLoop({
    engine,
    canvas,
    recipe: state.recipe,
    dragging: state.gesture !== null,
    keepDetail: state.gesture !== null ? dragPart : null,
    fullLongEdge: fullLong,
    maskEpoch: masks.epoch,
    onDrawn: (i) => {
      setDrawn(i.half ? 'half' : 'full')
      setRenderError(false)
      setStalled(false)
    },
    onError: () => setRenderError(true),
    onStall: () => setStalled(true),
  })
  /**
   * Mọi thao tác chỉnh của người dùng (kéo, nhập số, Undo, Redo, Restore, Reset) đưa ảnh Trước (nút Before) về ảnh đã chỉnh: nếu Before còn bật thì ảnh Trước phủ lên canvas
   * và kéo thanh trông như không có tác dụng. Tự lưu và các việc nền không đi qua đây. Giữ phím `\` là tạm thời nên không bị ảnh hưởng.
   */
  const userDispatch = useCallback((a: Parameters<typeof dispatch>[0]) => {
    setBefore(false)
    dispatch(a)
  }, [])
  useAutosave(image.id, state, dispatch, saveApi)

  // lịch sử: nạp khi mở và mỗi khi revision đổi
  const loadHistory = useCallback(() => {
    getHistory(image.id).then(setHistory, () => setHistory(null))
  }, [image.id])
  useEffect(() => {
    loadHistory()
  }, [loadHistory, state.baseRevision])

  const showBefore = before || heldKey
  useEffect(() => {
    if (showBefore) setBeforeEver(true)
  }, [showBefore])

  // phím tắt: Ctrl/Cmd+Z, Shift+Ctrl/Cmd+Z (Ctrl+Y), giữ `\` để xem ảnh Trước
  useEffect(() => {
    const down = (e: KeyboardEvent) => {
      if (e.key === '\\' && !typingIn(e.target) && !e.repeat) {
        setHeldKey(true)
        return
      }
      if ((e.ctrlKey || e.metaKey) && !typingIn(e.target)) {
        const k = e.key.toLowerCase()
        if (k === 'z' && !e.shiftKey) {
          e.preventDefault()
          userDispatch({ type: 'undo' })
        } else if ((k === 'z' && e.shiftKey) || k === 'y') {
          e.preventDefault()
          userDispatch({ type: 'redo' })
        }
      }
    }
    const up = (e: KeyboardEvent) => {
      if (e.key === '\\') setHeldKey(false)
    }
    // mất focus cửa sổ khi đang giữ `\`: không nhận được keyup nên phải tự thả, nếu không ảnh Trước kẹt phủ lên canvas
    const release = () => setHeldKey(false)
    window.addEventListener('keydown', down)
    window.addEventListener('keyup', up)
    window.addEventListener('blur', release)
    return () => {
      window.removeEventListener('keydown', down)
      window.removeEventListener('keyup', up)
      window.removeEventListener('blur', release)
    }
  }, [userDispatch])

  const apply = useCallback(
    (id: ControlId, v: number, base: Recipe): Recipe => (id === 'kelvin' || id === 'tint' ? wbFromSlider(base, estimate, id, v) : setControl(base, id, v)),
    [estimate],
  )
  const onDrag = (id: ControlId, v: number) => {
    setDragPart(detailPart(id))
    userDispatch({ type: 'drag', recipe: apply(id, v, state.gesture ?? state.recipe) })
  }
  const onSet = (id: ControlId, v: number) => userDispatch({ type: 'edit', recipe: apply(id, v, state.recipe) })
  const onReset = (id: ControlId) => {
    if (id === 'kelvin' || id === 'tint') {
      // về As shot (giữ giá trị Kelvin và tint hiện hành trong Recipe)
      userDispatch({ type: 'edit', recipe: setWb(state.recipe, { ...getWb(state.recipe), mode: 'as_shot' }) })
      return
    }
    userDispatch({ type: 'edit', recipe: resetControl(state.recipe, id) })
  }
  // Color grading (đĩa màu, Reset) và đường cong (spec GĐ1d6c2b): cùng đường kéo → drag, thả → commit, một lần đặt → edit; phép đặt là giá trị tuyệt đối nên dùng được với gesture
  const onEditMany = (updates: Array<[ControlId, number]>, mode: 'drag' | 'set') => {
    if (mode === 'drag') {
      setDragPart(null)
      userDispatch({ type: 'drag', recipe: setControls(state.gesture ?? state.recipe, updates) })
    } else userDispatch({ type: 'edit', recipe: setControls(state.recipe, updates) })
  }
  const onCurve = (points: Point[] | null, mode: 'drag' | 'set') => {
    if (mode === 'drag') {
      setDragPart(null)
      userDispatch({ type: 'drag', recipe: setCurve(state.gesture ?? state.recipe, points) })
    } else userDispatch({ type: 'edit', recipe: setCurve(state.recipe, points) })
  }
  // lệnh câu chữ (spec GĐ1d6c4): giá trị và khoảng của thanh cho bộ diễn giải; Apply ghi mọi dòng đã chọn trong MỘT thao tác `edit` (một bước Undo)
  const cmdCtx: Ctx = {
    value: (sc, key) => (sc === 'whole' ? (key === 'kelvin' ? displayWb(state.recipe, estimate).kelvin : getControl(state.recipe, key as ControlId)) : getRegionValue(state.recipe, sc, key as RegionKey)),
    spec: (sc, key) => (sc === 'whole' ? controlSpec(key as ControlId) : regionSpec(key as RegionKey)),
  }
  const onCommand = (items: Array<{ scope: CmdScope; key: string; to: number }>) => {
    let r = state.recipe
    for (const it of items) r = it.scope === 'whole' ? apply(it.key as ControlId, it.to, r) : setRegionValue(r, it.scope, it.key as RegionKey, it.to)
    if (!sameRecipe(r, state.recipe)) userDispatch({ type: 'edit', recipe: r })
  }
  const onWbMode = (mode: Wb['mode']) => {
    const r = chooseWb(state.recipe, mode, estimate)
    setWbNotice(!r.ok)
    if (r.ok) userDispatch({ type: 'edit', recipe: r.recipe })
  }

  // chỉnh theo vùng: cùng đường với thanh toàn cục (kéo → drag, thả → commit, nhập số hoặc nhấp đúp → edit), không có phần Chi tiết nên khung tạm bỏ hết `detail`
  const onScope = (next: Scope) => {
    setScope(next)
    setPainting(false)
    if (next !== 'whole' && !isArea(next)) masks.load()
  }
  const onRegionDrag = (key: RegionKey, v: number) => {
    if (!target) return
    setDragPart(null)
    userDispatch({ type: 'drag', recipe: setRegionValue(state.gesture ?? state.recipe, target, key, v) })
  }
  const onRegionSet = (key: RegionKey, v: number) => target && userDispatch({ type: 'edit', recipe: setRegionValue(state.recipe, target, key, v) })
  const onRegionReset = (key: RegionKey) => target && userDispatch({ type: 'edit', recipe: setRegionValue(state.recipe, target, key, regionSpec(key).def) })
  const onRegionToggle = (enabled: boolean) => target && userDispatch({ type: 'edit', recipe: setRegionEnabled(state.recipe, target, enabled) })
  const onRegionRemove = () => {
    if (!target) return
    setPainting(false)
    userDispatch({ type: 'edit', recipe: removeRegionLayer(state.recipe, target) })
  }

  // vùng tự vẽ (spec GĐ1d6c3b mục 6): thêm, đổi tên; thêm xong thì chọn vùng đó và bật cọ
  const onAddArea = () => {
    const r = addArea(state.recipe)
    if (!r) return
    userDispatch({ type: 'edit', recipe: r.recipe })
    setScope(areaScope(r.id))
    setPainting(true)
  }
  const onRename = (name: string) => target && isArea(target) && userDispatch({ type: 'edit', recipe: renameArea(state.recipe, areaId(target), name) })
  // mặt nạ: Feather, Expand (thanh kéo như các thanh khác), Invert, xóa nét; vẽ: mỗi lần di chuyển là hành động `drag`, thả là `commit` (một nét là một bước Undo)
  const onMaskDrag = (key: MaskKey, v: number) => {
    if (!target) return
    setDragPart(null)
    userDispatch({ type: 'drag', recipe: setMaskValue(state.gesture ?? state.recipe, target, key, v) })
  }
  const onMaskSet = (key: MaskKey, v: number) => target && userDispatch({ type: 'edit', recipe: setMaskValue(state.recipe, target, key, v) })
  const onMaskReset = (key: MaskKey) => target && userDispatch({ type: 'edit', recipe: setMaskValue(state.recipe, target, key, MASK_SPECS[key].def) })
  const onInvert = (on: boolean) => target && userDispatch({ type: 'edit', recipe: setInvert(state.recipe, target, on) })
  const onClear = () => target && userDispatch({ type: 'edit', recipe: clearStrokes(state.recipe, target) })
  const onStroke = (stroke: Stroke) => {
    if (!target) return
    setDragPart(null)
    userDispatch({ type: 'drag', recipe: addStroke(state.gesture ?? state.recipe, target, stroke) })
  }

  // phím tắt khi đang vẽ: `[` và `]` đổi cỡ cọ, `X` đổi Add và Erase, `Esc` tắt Paint
  useEffect(() => {
    if (!paintActive) return
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey || typingIn(e.target) || document.querySelector('dialog[open]')) return
      if (e.key === '[' || e.key === ']') {
        setBrush({ size: clampControl(BRUSH_SIZE_SPEC, brush.size * (e.key === ']' ? 1.25 : 0.8)) })
      } else if (e.key === 'x' || e.key === 'X') {
        setBrush({ mode: brush.mode === 'add' ? 'erase' : 'add' })
      } else if (e.key === 'Escape') {
        setPainting(false)
      } else return
      e.preventDefault()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [paintActive, brush.size, brush.mode, setBrush])

  // Recipe có lớp cần mặt nạ AI mà chưa có (Undo, Redo hay khôi phục Lịch sử đưa về bản có lớp AI): tự tải, nếu không render báo LAYER_MASK_MISSING.
  // Recipe chỉ có vùng tự vẽ thì không cần mặt nạ AI.
  const aiNeeded = needsAiMasks(state.recipe)
  const loadMasks = masks.load
  useEffect(() => {
    if (aiNeeded && masks.status === 'idle') loadMasks()
  }, [aiNeeded, masks.status, loadMasks])

  // lớp phủ của đích đang chọn: lớp có chỉnh sửa mặt nạ thì lấy mặt nạ cuối do WASM dựng (đúng thứ engine dùng), không thì mặt phẳng AI thô; `invert` tính ở đây
  const overlay = useMemo(() => {
    if (!target || !showRegion || showBefore) return null
    const layer = findRegionLayer(state.recipe, target)
    const inv = getInvert(state.recipe, target)
    const flip = (p: Float32Array) => (inv ? p.map((v) => 1 - v) : p)
    if (layer && hasMaskEdits(layer)) {
      try {
        const grid = engine.maskGrid()
        return { plane: flip(engine.layerMask(JSON.stringify(state.recipe), String(layer.id))), width: grid[0], height: grid[1] }
      } catch {
        return null
      }
    }
    if (isArea(target) || !masks.data) return null
    return { plane: flip(regionPlane(masks.data, target)), width: masks.data.width, height: masks.data.height }
  }, [state.recipe, target, showRegion, showBefore, masks.data, engine])

  const restore = async (revision: number) => {
    setBusy(true)
    try {
      const r = await restoreRevision(image.id, revision, state.baseRevision)
      userDispatch({ type: 'restored', revision: r.revision, recipe: r.recipe })
    } catch (e) {
      notify(apiErrorMessage(tk, e), 'error')
    } finally {
      setBusy(false)
    }
  }
  const lastAuto = useMemo(() => history?.find((h) => h.label === 'auto') ?? null, [history])
  const canReset = lastAuto !== null && lastAuto.revision !== state.baseRevision

  // `imageSizes()` trả mảng rỗng khi một lần render đang chạy (ảnh đang được động cơ mượn qua `await`): giữ kích thước hợp lệ gần nhất, nếu không khung phóng thu
  // mất kích thước đúng lúc kéo và ảnh nhảy về cỡ bitmap (lỗi chủ dự án báo 2026-11-17).
  const sizesRef = useRef<number[]>([])
  const nowSizes = engine.imageSizes()
  if (nowSizes.length >= 4 && nowSizes[0] > 0 && nowSizes[1] > 0) sizesRef.current = nowSizes
  const sizes = sizesRef.current
  const alt = t('editor.canvasLabel', { name: image.filename })
  const saveKey = `editor.save.${state.save}` as const

  return (
    <div className="editor">
      <div className="editor-toolbar" role="toolbar" aria-label={t('editor.toolbar')}>
        <button type="button" className="button" onClick={() => userDispatch({ type: 'undo' })} disabled={!canUndo(state)} aria-keyshortcuts="Control+Z">
          <Undo2 aria-hidden="true" size={16} />
          {t('editor.undo')}
        </button>
        <button type="button" className="button" onClick={() => userDispatch({ type: 'redo' })} disabled={!canRedo(state)} aria-keyshortcuts="Control+Shift+Z">
          <Redo2 aria-hidden="true" size={16} />
          {t('editor.redo')}
        </button>
        <button type="button" className="button" onClick={() => lastAuto && void restore(lastAuto.revision)} disabled={!canReset || busy}>
          <RotateCcw aria-hidden="true" size={16} />
          {t('editor.reset')}
        </button>
        <button type="button" className="button" aria-pressed={showBefore} onClick={() => setBefore((b) => !b)} aria-keyshortcuts="\">
          {t('editor.before')}
        </button>
        <button type="button" className="button" aria-expanded={showHistory} onClick={() => setShowHistory((s) => !s)}>
          <HistoryIcon aria-hidden="true" size={16} />
          {t('editor.history')}
        </button>
        <span className={`save-status save-${state.save}`} role="status" aria-live="polite">
          {state.save === 'saving' ? <Loader2 aria-hidden="true" size={14} className="spin" /> : state.save === 'offline' ? <WifiOff aria-hidden="true" size={14} /> : null}
          {t(saveKey)} · {t('editor.revision', { n: state.baseRevision })}
        </span>
        <span className="toolbar-spacer" />
        <Link to={`/images/${encodeURIComponent(image.id)}/theme`} className="button">
          <Palette aria-hidden="true" size={16} />
          {t('result.change')}
        </Link>
        <Link to={`/export?image=${encodeURIComponent(image.id)}`} className="button button-primary">
          <Download aria-hidden="true" size={16} />
          {t('result.export')}
        </Link>
      </div>

      {masks.status === 'failed' && aiNeeded ? (
        <div className="banner banner-warn" role="status">
          <AlertCircle aria-hidden="true" size={16} />
          {t('editor.masksFailed')}
        </div>
      ) : null}
      {stalled ? (
        <div className="banner banner-warn" role="alert">
          <AlertCircle aria-hidden="true" size={16} />
          {t('editor.stalled')}
        </div>
      ) : null}
      {renderError ? (
        <div className="banner banner-error" role="alert">
          <AlertCircle aria-hidden="true" size={16} />
          {t('editor.renderError')}
        </div>
      ) : null}
      {state.clamped.length > 0 ? (
        <div className="banner banner-warn" role="status">
          <span>{t('editor.clamped', { fields: state.clamped.join(', ') })}</span>
          <button type="button" className="button" onClick={() => dispatch({ type: 'dismissClamped' })}>
            {t('common.close')}
          </button>
        </div>
      ) : null}
      {state.save === 'error' ? (
        <div className="banner banner-error" role="alert">
          <AlertCircle aria-hidden="true" size={16} />
          {t('editor.save.errorHint')}
        </div>
      ) : null}

      <div className="editor-body">
        <ZoomStage
          imgW={sizes[0] ?? 0}
          imgH={sizes[1] ?? 0}
          drawing={paintActive}
          extra={{ 'data-drawn': drawn ?? 'none', 'data-sizes': sizes.join('x') }}
          overlay={
            <>
              {drawn === null ? (
                <p className="result-status">
                  <Loader2 aria-hidden="true" size={18} className="spin" />
                  {t('editor.rendering')}
                </p>
              ) : null}
              {showBefore ? <p className="before-badge">{t('editor.beforeBadge')}</p> : null}
            </>
          }
        >
          <canvas ref={canvas} className="editor-canvas" role="img" aria-label={alt} />
          {beforeEver ? <img className={`editor-before${showBefore ? '' : ' is-hidden'}`} src={previewUrl(image.id, { base: true })} alt={showBefore ? t('result.beforeAlt', { name: image.filename }) : ''} aria-hidden={showBefore ? undefined : true} decoding="async" /> : null}
          {target && overlay ? <RegionOverlay plane={overlay.plane} width={overlay.width} height={overlay.height} tint={isArea(target) ? 'area' : target} dim={state.gesture !== null} /> : null}
          {paintActive ? <BrushLayer settings={brush} imgW={sizes[0] ?? 0} imgH={sizes[1] ?? 0} onStroke={onStroke} onCommit={() => dispatch({ type: 'commit' })} /> : null}
        </ZoomStage>

        <aside className="editor-panel" aria-label={t('editor.panel')}>
          <dl className="facts">
            <dt>{t('result.theme')}</dt>
            <dd>{themeLabel}</dd>
          </dl>
          <CommandBox
            ctx={cmdCtx}
            ai={masks.status}
            noPerson={regionsLocked && masks.status !== 'failed'}
            canAddLayer={canCreateLayer(state.recipe)}
            hasLayer={(sc) => sc !== 'whole' && findRegionLayer(state.recipe, sc) !== null}
            onNeedMasks={masks.load}
            onApply={onCommand}
          />
          <ScopeBar scope={effScope} recipe={state.recipe} regionsLocked={regionsLocked} onChange={onScope} onAddArea={onAddArea} canAddArea={canCreateLayer(state.recipe)} />
          {noPerson ? (
            <p className="field-hint" role="status">
              {t('editor.region.noPerson')}
            </p>
          ) : null}
          {masks.status === 'failed' && !aiNeeded ? (
            <p className="field-hint" role="status">
              {t('editor.region.failed')}
            </p>
          ) : null}
          {target ? (
            <>
              <button type="button" className="button region-show" aria-pressed={showRegion} onClick={() => setShowRegion((s) => !s)}>
                {t('editor.region.show')}
              </button>
              <RegionPanel
                recipe={state.recipe}
                target={target}
                finding={finding}
                onDrag={onRegionDrag}
                onCommit={() => dispatch({ type: 'commit' })}
                onSet={onRegionSet}
                onReset={onRegionReset}
                onToggle={onRegionToggle}
                onRemove={onRegionRemove}
                areaName={isArea(target) ? (areas.find((a) => areaScope(a.id) === target)?.name ?? '') : undefined}
                onRename={isArea(target) ? onRename : undefined}
              />
              {finding ? null : (
                <MaskTools
                  recipe={state.recipe}
                  target={target}
                  settings={brush}
                  onSettings={setBrush}
                  painting={paintActive}
                  onPaint={setPainting}
                  onMaskDrag={onMaskDrag}
                  onMaskCommit={() => dispatch({ type: 'commit' })}
                  onMaskSet={onMaskSet}
                  onMaskReset={onMaskReset}
                  onInvert={onInvert}
                  onClear={onClear}
                />
              )}
            </>
          ) : (
            <ControlsPanel recipe={state.recipe} estimate={estimate} wbNotice={wbNotice} onDrag={onDrag} onCommit={() => dispatch({ type: 'commit' })} onSet={onSet} onReset={onReset} onWbMode={onWbMode} onEditMany={onEditMany} onCurve={onCurve} />
          )}
          {showHistory ? <HistoryPanel items={history} currentRevision={state.baseRevision} busy={busy} onRestore={(r) => void restore(r)} /> : null}
          <p className="hint">{t('editor.zoom.hint')}</p>
          <p className="hint">
            {t('result.note')} {state.save === 'saved' && history?.[0] ? t('editor.lastSaved', { date: date(history[0].created_at) }) : ''}
          </p>
        </aside>
      </div>

      <ConflictDialog open={state.save === 'conflict' && state.conflict !== null} latestRevision={state.conflict?.revision ?? 0} onKeepMine={() => dispatch({ type: 'keepMine' })} onUseLatest={() => dispatch({ type: 'useLatest' })} />
    </div>
  )
}
