import { useCallback, useEffect, useRef, useState } from 'react'
import { ApiError } from '../api/http'
import { fetchMasks, fetchProxy } from '../api/masks'
import type { EditorEngine, EngineFactory } from './engine'
import type { Masks } from './f16'
import type { Recipe } from './recipeEdit'
import { getNumber } from './recipeEdit'
import { needsAiMasks } from './regions'
import type { WbEstimate } from './wb'

/** Mặt nạ vùng của phiên (spec GĐ1d6c3a mục 4): `idle` chưa tải, `loading`, `ready` (đã nạp vào động cơ), `failed`. `epoch` tăng mỗi lần nạp thêm sau khi mở. */
export interface MasksApi {
  status: 'idle' | 'loading' | 'ready' | 'failed'
  data: Masks | null
  epoch: number
  /** Tải mặt nạ theo yêu cầu (luôn tính, kể cả khi Recipe chưa có lớp); không làm gì khi đang tải hoặc đã có. */
  load: () => void
}

export type SessionState =
  | { status: 'nogpu' }
  | { status: 'loading'; step: 'engine' | 'proxy' | 'masks' }
  | { status: 'ready'; engine: EditorEngine; estimate: WbEstimate | null; sizes: number[]; masks: MasksApi }
  | { status: 'error'; error: ApiError }

type Core = Exclude<SessionState, { status: 'ready' }> | { status: 'ready'; engine: EditorEngine; estimate: WbEstimate | null; sizes: number[] }
interface MasksState {
  status: MasksApi['status']
  data: Masks | null
  epoch: number
}
const NO_MASKS: MasksState = { status: 'idle', data: null, epoch: 0 }

/**
 * Phiên Editor (spec GĐ1d6c1 mục 4.5): tạo động cơ, tải proxy, đặt kích thước ảnh gốc, tải mặt nạ AI nếu Recipe có lớp cần AI, ước lượng cân bằng trắng.
 * Chạy một lần cho mỗi ảnh (`imageId`); `initialRecipe` chỉ dùng lúc khởi tạo (EV cho mặt nạ và ước lượng, có lớp hay không).
 * Mặt nạ lỗi thì vẫn dùng được (`masks.status === 'failed'`: xem trước bỏ qua lớp vùng, giao diện báo). Từ GĐ1d6c3a mặt nạ cũng được tải theo yêu cầu (`masks.load`).
 */
export function useEditorSession(imageId: string, initialRecipe: Recipe | null, factory: EngineFactory, sourceSize?: { width: number; height: number } | null): SessionState {
  const [core, setCore] = useState<Core>(() => (factory.available() ? { status: 'loading', step: 'engine' } : { status: 'nogpu' }))
  const [ms, setMs] = useState<MasksState>(NO_MASKS)
  const recipeRef = useRef(initialRecipe)
  recipeRef.current = initialRecipe
  const sizeRef = useRef(sourceSize)
  sizeRef.current = sourceSize
  const hasRecipe = initialRecipe !== null
  const engineRef = useRef<EditorEngine | null>(null)
  /** Trạng thái mặt nạ đồng bộ (tránh tải hai lần khi `load` được gọi liên tiếp trước khi React vẽ lại). */
  const statusRef = useRef<MasksApi['status']>('idle')
  /** Đổi mỗi lần phiên khởi tạo lại hoặc bị hủy: kết quả tải mặt nạ của phiên cũ bị bỏ. */
  const genRef = useRef(0)

  useEffect(() => {
    const recipe = recipeRef.current
    if (!recipe) return
    if (!factory.available()) {
      setCore({ status: 'nogpu' })
      return
    }
    let cancelled = false
    let engine: EditorEngine | null = null
    ++genRef.current
    statusRef.current = 'idle'
    engineRef.current = null
    setMs(NO_MASKS)
    setCore({ status: 'loading', step: 'engine' })
    ;(async () => {
      try {
        engine = await factory.create()
        if (cancelled) return engine.dispose()
        setCore({ status: 'loading', step: 'proxy' })
        const proxy = await fetchProxy(imageId)
        if (cancelled) return engine.dispose()
        engine.setImage(proxy.width, proxy.height, proxy.data)
        const src = sizeRef.current
        if (src && src.width > 0 && src.height > 0) engine.setSourceSize(src.width, src.height)
        let initial: MasksState = NO_MASKS
        // mặt nạ AI chỉ cần khi có lớp bật thuộc loại AI (GĐ1d6c3b): Recipe chỉ có vùng tự vẽ thì không tải
        if (needsAiMasks(recipe)) {
          setCore({ status: 'loading', step: 'masks' })
          try {
            const m = await fetchMasks(imageId)
            if (cancelled) return engine.dispose()
            if (m) {
              engine.setMasks(m.width, m.height, m.skin, m.person)
              initial = { status: 'ready', data: m, epoch: 0 }
            }
          } catch {
            initial = { status: 'failed', data: null, epoch: 0 }
          }
        }
        const ev = getNumber(recipe, ['base', 'exposure'], 0)
        let estimate: WbEstimate | null = null
        try {
          estimate = engine.estimateWb(ev)
        } catch {
          estimate = null
        }
        if (cancelled) return engine.dispose()
        engineRef.current = engine
        statusRef.current = initial.status
        setMs(initial)
        setCore({ status: 'ready', engine, estimate, sizes: engine.imageSizes() })
      } catch (e) {
        if (cancelled) return
        engine?.dispose()
        setCore({ status: 'error', error: e instanceof ApiError ? e : new ApiError('ENGINE_FAILED', 0) })
      }
    })()
    return () => {
      cancelled = true
      genRef.current++
      engineRef.current = null
      engine?.dispose()
    }
    // chỉ khởi tạo lại khi đổi ảnh hoặc khi Recipe vừa có (lần đầu)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [imageId, hasRecipe, factory])

  const load = useCallback(() => {
    const engine = engineRef.current
    if (!engine || statusRef.current === 'loading' || statusRef.current === 'ready') return
    const gen = genRef.current
    statusRef.current = 'loading'
    setMs((s) => ({ ...s, status: 'loading' }))
    fetchMasks(imageId, true)
      .then((m) => {
        if (genRef.current !== gen) return
        if (!m) throw new ApiError('MASKS_INVALID', 0)
        engine.setMasks(m.width, m.height, m.skin, m.person)
        statusRef.current = 'ready'
        setMs((s) => ({ status: 'ready', data: m, epoch: s.epoch + 1 }))
      })
      .catch(() => {
        if (genRef.current !== gen) return
        statusRef.current = 'failed'
        setMs((s) => ({ ...s, status: 'failed' }))
      })
  }, [imageId])

  return core.status === 'ready' ? { ...core, masks: { ...ms, load } } : core
}
