import { ApiError, errorFrom } from './http'
import { decodeMasks, decodeProxy, type Masks, type Proxy } from '../editor/f16'

const enc = encodeURIComponent

async function getBinary(path: string, accept204 = false): Promise<ArrayBuffer | null> {
  let res: Response
  try {
    res = await fetch(path, { method: 'GET', credentials: 'same-origin' })
  } catch {
    throw new ApiError('NETWORK', 0)
  }
  if (accept204 && res.status === 204) return null
  if (!res.ok) {
    let body: unknown = null
    try {
      body = await res.json()
    } catch {
      body = null
    }
    throw errorFrom(res.status, body)
  }
  return res.arrayBuffer()
}

/** Proxy linear f16 của ảnh (`GET /v1/images/{id}/proxy`), đã đổi sang f32. */
export async function fetchProxy(id: string): Promise<Proxy> {
  const buf = (await getBinary(`/v1/images/${enc(id)}/proxy`)) as ArrayBuffer
  try {
    return decodeProxy(buf)
  } catch {
    throw new ApiError('PROXY_INVALID', 0)
  }
}

/**
 * Mặt nạ da và người (`GET /v1/images/{id}/masks`); `null` khi máy chủ trả 204 (Recipe không có lớp vùng).
 * `force`: luôn tính mặt nạ dù Recipe chưa có lớp (`?force=1`, để thêm lớp đầu tiên; spec GĐ1d6c3a mục 4).
 */
export async function fetchMasks(id: string, force = false): Promise<Masks | null> {
  const buf = await getBinary(`/v1/images/${enc(id)}/masks${force ? '?force=1' : ''}`, true)
  if (buf === null) return null
  try {
    return decodeMasks(buf)
  } catch {
    throw new ApiError('MASKS_INVALID', 0)
  }
}
