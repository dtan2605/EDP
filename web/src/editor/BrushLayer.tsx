import { useRef, useState } from 'react'
import type { BrushSettings } from './useBrushSettings'
import { MAX_POINTS_PER_STROKE, pointToPt, ptDistance, sizeToRadius, type Stroke } from './regions'
import { useSpaceKey } from './ZoomStage'

interface Props {
  settings: BrushSettings
  /** Kích thước ảnh hiển thị (điểm ảnh của proxy, trước khi phóng thu): quy cỡ cọ và khoảng cách điểm. */
  imgW: number
  imgH: number
  /** Nét đang vẽ (điểm đã lọc): gọi lại mỗi khi nét dài thêm, kể cả lần đầu. */
  onStroke: (stroke: Stroke) => void
  /** Thả chuột: kết thúc nét (một nét là một bước Undo). */
  onCommit: () => void
}

/**
 * Lớp vẽ cọ (spec GĐ1d6c3b mục 6), đặt trong khung phóng thu cùng ảnh. Nhấn và kéo chuột trái để vẽ một nét; con trỏ là vòng tròn đúng cỡ cọ.
 * Giữ Space, nút chuột giữa hoặc nút chuột phải thì không vẽ mà nhường cho `ZoomStage` dịch ảnh. Điểm chỉ được thêm khi cách điểm trước tối thiểu một phần tư bán kính (đề xuất của trợ lý).
 */
export function BrushLayer({ settings, imgW, imgH, onStroke, onCommit }: Props) {
  const ref = useRef<HTMLDivElement | null>(null)
  const space = useSpaceKey(true)
  const [cursor, setCursor] = useState<[number, number] | null>(null)
  const stroke = useRef<{ id: number; pts: number[] } | null>(null)
  const latest = useRef({ settings, imgW, imgH, onStroke, onCommit })
  latest.current = { settings, imgW, imgH, onStroke, onCommit }

  const radius = sizeToRadius(settings.size)
  const diameter = (2 * radius * Math.max(imgW, imgH)) / 10000

  /** Trong lúc kéo hiện dấu cọ thường (nhanh); nét cuối (thả chuột) mang `snap` để cắt theo biên vật thể (spec GĐ1d6c3b2 mục 6). */
  const emit = (final = false) => {
    const s = stroke.current
    if (!s) return
    const { settings: st, onStroke: cb } = latest.current
    cb({ mode: st.mode, radius: sizeToRadius(st.size), hardness: st.hardness, ...(final && st.smart ? { snap: st.sensitivity } : {}), pts: s.pts.slice() })
  }

  /** Thêm điểm nếu đủ xa điểm cuối; trả true nếu nét đổi. */
  const addPoint = (pt: [number, number], force = false): boolean => {
    const s = stroke.current
    if (!s) return false
    const { settings: st, imgW: w, imgH: h } = latest.current
    if (s.pts.length / 2 >= MAX_POINTS_PER_STROKE) return false
    const last: [number, number] = [s.pts[s.pts.length - 2], s.pts[s.pts.length - 1]]
    const minDist = Math.max(1, (sizeToRadius(st.size) * Math.max(w, h)) / 10000 / 4)
    const d = ptDistance(last, pt, w, h)
    if (d === 0 || (!force && d < minDist)) return false
    s.pts.push(pt[0], pt[1])
    return true
  }

  const rectOf = () => (ref.current ? ref.current.getBoundingClientRect() : { left: 0, top: 0, width: 0, height: 0 })

  const onPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0 || space.current) return
    e.stopPropagation()
    e.currentTarget.setPointerCapture?.(e.pointerId)
    const pt = pointToPt(e.clientX, e.clientY, rectOf())
    stroke.current = { id: e.pointerId, pts: [pt[0], pt[1]] }
    emit()
  }

  const onPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const rect = rectOf()
    if (rect.width > 0) setCursor([(e.clientX - rect.left) / rect.width, (e.clientY - rect.top) / rect.height])
    const s = stroke.current
    if (!s || s.id !== e.pointerId) return
    // gộp các sự kiện con trỏ trung gian của khung hình (nét mượt khi di chuyển nhanh); không hỗ trợ thì dùng sự kiện hiện tại
    const native = e.nativeEvent as PointerEvent
    const events = typeof native.getCoalescedEvents === 'function' ? native.getCoalescedEvents() : []
    const src: Array<{ clientX: number; clientY: number }> = events.length > 0 ? events : [{ clientX: e.clientX, clientY: e.clientY }]
    let changed = false
    for (const ev of src) changed = addPoint(pointToPt(ev.clientX, ev.clientY, rect)) || changed
    if (changed) emit()
  }

  const end = (e: React.PointerEvent<HTMLDivElement>) => {
    const s = stroke.current
    if (!s || s.id !== e.pointerId) return
    addPoint(pointToPt(e.clientX, e.clientY, rectOf()), true)
    emit(true)
    stroke.current = null
    latest.current.onCommit()
  }

  return (
    <div ref={ref} className={`brush-layer is-${settings.mode}`} data-brush-layer="" onPointerDown={onPointerDown} onPointerMove={onPointerMove} onPointerUp={end} onPointerCancel={end} onPointerLeave={() => setCursor(null)}>
      {cursor && diameter > 0 ? (
        <div className="brush-cursor" aria-hidden="true" data-brush-cursor="" style={{ left: `${cursor[0] * 100}%`, top: `${cursor[1] * 100}%`, width: diameter, height: diameter }} />
      ) : null}
    </div>
  )
}
