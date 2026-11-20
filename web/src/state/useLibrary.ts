import { useCallback, useEffect, useRef, useState } from 'react'
import { ApiError } from '../api/http'
import { deleteImage, getImage, listImages, retryImage, type ImageItem } from '../api/images'

export const PAGE_SIZE = 50
export const POLL_MS = 3000
export const DELETE_CONCURRENCY = 3

export interface LibraryApi {
  list: typeof listImages
  get: typeof getImage
  remove: typeof deleteImage
  retry: typeof retryImage
}

export const realApi: LibraryApi = { list: listImages, get: getImage, remove: deleteImage, retry: retryImage }

const isPending = (i: ImageItem) => i.status === 'queued' || i.status === 'processing'

export interface RemoveResult {
  ok: number
  failed: string[]
}

/** Trạng thái Thư viện (spec mục 4.5): trang đầu, "Load more" theo con trỏ, chọn nhiều, xóa, thử lại, làm mới chỉ các ảnh đang xử lý. */
export function useLibrary(api: LibraryApi = realApi) {
  const [items, setItems] = useState<ImageItem[]>([])
  const [cursor, setCursor] = useState<string | null>(null)
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('loading')
  const [loadError, setLoadError] = useState<ApiError | null>(null)
  const [loadingMore, setLoadingMore] = useState(false)
  const [offline, setOffline] = useState(false)
  const [selected, setSelected] = useState<Set<string>>(new Set())
  const alive = useRef(true)

  useEffect(() => {
    alive.current = true
    return () => {
      alive.current = false
    }
  }, [])

  const load = useCallback(async () => {
    setStatus('loading')
    try {
      const page = await api.list(PAGE_SIZE)
      if (!alive.current) return
      setItems(page.items)
      setCursor(page.next_cursor)
      setStatus('ready')
      setLoadError(null)
    } catch (e) {
      if (!alive.current) return
      setLoadError(e instanceof ApiError ? e : new ApiError('NETWORK', 0))
      setStatus('error')
    }
  }, [api])

  useEffect(() => {
    void load()
  }, [load])

  const loadMore = useCallback(async () => {
    if (!cursor || loadingMore) return
    setLoadingMore(true)
    try {
      const page = await api.list(PAGE_SIZE, cursor)
      if (!alive.current) return
      setItems((cur) => {
        const have = new Set(cur.map((i) => i.id))
        return [...cur, ...page.items.filter((i) => !have.has(i.id))]
      })
      setCursor(page.next_cursor)
    } catch (e) {
      if (alive.current) setLoadError(e instanceof ApiError ? e : new ApiError('NETWORK', 0))
    } finally {
      if (alive.current) setLoadingMore(false)
    }
  }, [api, cursor, loadingMore])

  /** Ảnh mới vừa tải lên: đặt lên đầu (nếu đã có thì cập nhật). */
  const addImage = useCallback((img: ImageItem) => {
    setItems((cur) => (cur.some((i) => i.id === img.id) ? cur.map((i) => (i.id === img.id ? img : i)) : [img, ...cur]))
  }, [])

  const replace = useCallback((img: ImageItem) => {
    setItems((cur) => cur.map((i) => (i.id === img.id ? { ...i, ...img } : i)))
  }, [])

  // Làm mới chỉ các ảnh đang chờ hoặc xử lý, mỗi 3 giây, và dừng khi thẻ trình duyệt bị ẩn.
  const pendingIds = items.filter(isPending).map((i) => i.id).join(',')
  useEffect(() => {
    if (!pendingIds) return
    const tick = async () => {
      if (document.visibilityState === 'hidden') return
      for (const id of pendingIds.split(',')) {
        try {
          const img = await api.get(id)
          if (!alive.current) return
          replace(img)
          setOffline(false)
        } catch (e) {
          if (!alive.current) return
          if (e instanceof ApiError && e.code === 'NOT_FOUND') {
            setItems((cur) => cur.filter((i) => i.id !== id))
            setSelected((s) => {
              const n = new Set(s)
              n.delete(id)
              return n
            })
          } else if (e instanceof ApiError && e.status === 0) {
            setOffline(true)
          }
        }
      }
    }
    const h = window.setInterval(() => void tick(), POLL_MS)
    return () => window.clearInterval(h)
  }, [pendingIds, api, replace])

  const toggle = useCallback((id: string) => {
    setSelected((s) => {
      const n = new Set(s)
      if (n.has(id)) n.delete(id)
      else n.add(id)
      return n
    })
  }, [])
  const selectAll = useCallback(() => setSelected(new Set(items.map((i) => i.id))), [items])
  const clearSelection = useCallback(() => setSelected(new Set()), [])

  const remove = useCallback(
    async (ids: string[]): Promise<RemoveResult> => {
      const failed: string[] = []
      let ok = 0
      const queue = [...ids]
      const worker = async () => {
        for (let id = queue.shift(); id !== undefined; id = queue.shift()) {
          try {
            await api.remove(id)
            ok++
            if (alive.current) setItems((cur) => cur.filter((i) => i.id !== id))
          } catch (e) {
            // đã không còn thì coi như xóa xong
            if (e instanceof ApiError && e.code === 'NOT_FOUND') {
              ok++
              if (alive.current) setItems((cur) => cur.filter((i) => i.id !== id))
            } else failed.push(id)
          }
        }
      }
      await Promise.all(Array.from({ length: Math.min(DELETE_CONCURRENCY, ids.length) }, worker))
      if (alive.current) setSelected(new Set(failed))
      return { ok, failed }
    },
    [api],
  )

  const retry = useCallback(
    async (id: string) => {
      const img = await api.retry(id)
      if (alive.current) replace(img)
    },
    [api, replace],
  )

  return { items, status, loadError, hasMore: cursor !== null, loadingMore, offline, selected, load, loadMore, addImage, toggle, selectAll, clearSelection, remove, retry }
}
