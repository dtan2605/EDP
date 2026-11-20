import type { Page } from '@playwright/test'
import { expect, expectNoSeriousA11y, rawFiles, readyUser, test } from './helpers'

// GĐ1d6c3b: cọ, vùng tự vẽ, Feather, Expand, Invert trên RAW thật, máy chủ thật, chuột thật
// (spec docs/superpowers/specs/2026-11-19-edp-gd1d6c3b-brush-design.md). RAW thứ nhất (có người) và RAW thứ ba (không có người).

const OVERLAY_ALPHA = 0.45

const rangeOf = (page: Page, label: string) => page.getByLabel(label, { exact: true }).and(page.locator('input[type="range"]'))
const numberOf = (page: Page, label: string) => page.getByRole('textbox', { name: new RegExp(`^${label} `) })
const scopeRadio = (page: Page, name: RegExp | string) => page.getByRole('radiogroup', { name: 'Area to adjust' }).getByRole('radio', { name })
const imageId = (page: Page) => new URL(page.url()).pathname.split('/')[2]
const savedRecipe = async (page: Page) => (await (await page.request.get(`/v1/images/${imageId(page)}/recipe`)).json()).recipe as Record<string, any>
const toolbarOf = (page: Page) => page.getByRole('toolbar', { name: 'Editor tools' })

async function noHorizontalScroll(page: Page, where: string) {
  for (const width of [768, 1024, 1280, 1440]) {
    await page.setViewportSize({ width, height: 900 })
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)
    expect(overflow, `${where} ở ${width}px tràn ngang ${overflow}px`).toBeLessThanOrEqual(0)
  }
  await page.setViewportSize({ width: 1440, height: 900 })
}

const canvasHash = (page: Page) =>
  page.evaluate(() => {
    const cv = document.querySelector('canvas.editor-canvas') as HTMLCanvasElement
    const d = (cv.getContext('2d') as CanvasRenderingContext2D).getImageData(0, 0, cv.width, cv.height).data
    let h = 0x811c9dc5
    for (let i = 0; i < d.length; i += 7) {
      h ^= d[i]
      h = Math.imul(h, 0x01000193)
    }
    return `${cv.width}x${cv.height}:${h >>> 0}`
  })

const snapshot = (page: Page, name: string) =>
  page.evaluate((n) => {
    const cv = document.querySelector('canvas.editor-canvas') as HTMLCanvasElement
    const d = (cv.getContext('2d') as CanvasRenderingContext2D).getImageData(0, 0, cv.width, cv.height).data
    const w = window as unknown as { __snaps?: Record<string, { w: number; h: number; d: Uint8ClampedArray }> }
    w.__snaps = w.__snaps ?? {}
    w.__snaps[n] = { w: cv.width, h: cv.height, d: new Uint8ClampedArray(d) }
  }, name)

/** Thống kê lớp phủ hiện tại: tổng độ phủ (0..1 theo ô), tỷ lệ ô có alpha thuộc khoảng giữa (biên mềm), kích thước lưới. */
const overlayStats = (page: Page) =>
  page.evaluate((k) => {
    const ov = document.querySelector('canvas.region-overlay') as HTMLCanvasElement | null
    if (!ov) return null
    const d = (ov.getContext('2d') as CanvasRenderingContext2D).getImageData(0, 0, ov.width, ov.height).data
    const full = k * 255
    let sum = 0
    let soft = 0
    const n = ov.width * ov.height
    for (let i = 0; i < n; i++) {
      const a = d[4 * i + 3] / full
      sum += a
      if (a > 0.05 && a < 0.95) soft++
    }
    return { sum: +sum.toFixed(1), softFraction: +(soft / n).toFixed(4), width: ov.width, height: ov.height, n }
  }, OVERLAY_ALPHA)

/** So hai ảnh chụp theo mặt nạ của lớp phủ đang hiện (như d6c3a): tỷ lệ điểm ảnh đổi nằm ngoài vùng, độ sáng đổi trung bình trong vùng. */
const compareByMask = (page: Page, a: string, b: string) =>
  page.evaluate(
    ([na, nb, k]) => {
      const w0 = window as unknown as { __snaps: Record<string, { w: number; h: number; d: Uint8ClampedArray }> }
      const A = w0.__snaps[na as string]
      const B = w0.__snaps[nb as string]
      const ov = document.querySelector('canvas.region-overlay') as HTMLCanvasElement
      if (!ov) return { error: 'không có lớp phủ' }
      if (A.w !== B.w || A.h !== B.h) return { error: `kích thước khác ${A.w}x${A.h} và ${B.w}x${B.h}` }
      const od = (ov.getContext('2d') as CanvasRenderingContext2D).getImageData(0, 0, ov.width, ov.height).data
      const ow = ov.width
      const oh = ov.height
      const mask = (x: number, y: number) => {
        const fx = Math.min(Math.max(((x + 0.5) * ow) / A.w - 0.5, 0), ow - 1)
        const fy = Math.min(Math.max(((y + 0.5) * oh) / A.h - 0.5, 0), oh - 1)
        const x0 = Math.floor(fx)
        const y0 = Math.floor(fy)
        const x1 = Math.min(x0 + 1, ow - 1)
        const y1 = Math.min(y0 + 1, oh - 1)
        const tx = fx - x0
        const ty = fy - y0
        const v = (xx: number, yy: number) => od[(yy * ow + xx) * 4 + 3] / ((k as number) * 255)
        return v(x0, y0) * (1 - tx) * (1 - ty) + v(x1, y0) * tx * (1 - ty) + v(x0, y1) * (1 - tx) * ty + v(x1, y1) * tx * ty
      }
      let changed = 0
      let changedOutside = 0
      let insideN = 0
      let insideDelta = 0
      for (let y = 0; y < A.h; y += 2) {
        for (let x = 0; x < A.w; x += 2) {
          const i = (y * A.w + x) * 4
          const dr = B.d[i] - A.d[i]
          const dg = B.d[i + 1] - A.d[i + 1]
          const db = B.d[i + 2] - A.d[i + 2]
          const m = mask(x, y)
          const big = Math.max(Math.abs(dr), Math.abs(dg), Math.abs(db)) > 3
          if (big) changed++
          if (big && m < 0.05) changedOutside++
          if (m > 0.5) {
            insideN++
            insideDelta += (dr + dg + db) / 3
          }
        }
      }
      return {
        changed,
        outsideFractionOfChanged: changed ? +(changedOutside / changed).toFixed(4) : 0,
        insideMeanDelta: insideN ? +(insideDelta / insideN).toFixed(3) : 0,
        insideFraction: +(insideN / ((A.w / 2) * (A.h / 2))).toFixed(4),
      }
    },
    [a, b, OVERLAY_ALPHA] as const,
  )

/** Đo vẽ khi thao tác `run`: số lần vẽ canvas, thời gian, độ lệch kích thước ảnh. */
async function measure(page: Page, run: () => Promise<void>) {
  await page.evaluate(() => {
    const w = window as unknown as { __m?: { stamps: number[]; orig: typeof CanvasRenderingContext2D.prototype.putImageData; sizes: number[][] } }
    const proto = CanvasRenderingContext2D.prototype
    const m = { stamps: [] as number[], orig: proto.putImageData, sizes: [] as number[][] }
    proto.putImageData = function (this: CanvasRenderingContext2D, ...a: Parameters<typeof m.orig>) {
      m.stamps.push(performance.now())
      const b = (document.querySelector('canvas.editor-canvas') as HTMLElement).getBoundingClientRect()
      m.sizes.push([b.width, b.height])
      return m.orig.apply(this, a)
    }
    w.__m = m
  })
  const t0 = Date.now()
  await run()
  const ms = Date.now() - t0
  return page.evaluate((elapsed) => {
    const w = window as unknown as { __m: { stamps: number[]; orig: typeof CanvasRenderingContext2D.prototype.putImageData; sizes: number[][] } }
    CanvasRenderingContext2D.prototype.putImageData = w.__m.orig
    const ws = w.__m.sizes.map((s) => s[0])
    const hs = w.__m.sizes.map((s) => s[1])
    const gaps = w.__m.stamps.slice(1).map((s, i) => s - w.__m.stamps[i]).sort((a, b) => a - b)
    return {
      ms: elapsed,
      draws: w.__m.stamps.length,
      sizeSpreadPx: +Math.max(Math.max(...ws) - Math.min(...ws), Math.max(...hs) - Math.min(...hs)).toFixed(2),
      medianGapMs: gaps.length ? +gaps[Math.floor(gaps.length / 2)].toFixed(1) : null,
    }
  }, ms)
}

async function dragSlider(page: Page, label: string, to: number, frames: number) {
  return rangeOf(page, label).evaluate(
    async (el, o) => {
      const input = el as HTMLInputElement
      const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!
      const frame = () => new Promise<void>((r) => requestAnimationFrame(() => r()))
      const from = Number(input.value)
      for (let k = 1; k <= o.frames; k++) {
        set.call(input, String(from + ((o.to - from) * k) / o.frames))
        input.dispatchEvent(new Event('input', { bubbles: true }))
        await frame()
      }
      input.dispatchEvent(new PointerEvent('pointerup', { bubbles: true }))
    },
    { to, frames },
  )
}

async function openEditor(page: Page, index: number) {
  await readyUser(page)
  await page.getByTestId('file-input').setInputFiles([rawFiles()[index]])
  await expect(page.locator('.card[data-status="ready"]')).toHaveCount(1, { timeout: 300_000 })
  await page.locator('.card').first().getByRole('link', { name: /^Open / }).click()
  await expect(page).toHaveURL(/\/images\/[^/]+\/theme$/)
  await page.locator('li[data-theme-id="neutral-muse"] input').check()
  await page.getByRole('button', { name: 'Apply theme' }).click()
  await expect(page).toHaveURL(/\/result$/, { timeout: 240_000 })
  await expect(toolbarOf(page)).toBeVisible({ timeout: 120_000 })
  await expect(page.locator('.editor-stage')).toHaveAttribute('data-drawn', 'full', { timeout: 120_000 })
}

const settled = async (page: Page) => {
  await expect(page.locator('.editor-stage')).toHaveAttribute('data-drawn', 'full', { timeout: 60_000 })
  await expect(toolbarOf(page)).toContainText(/Saved · revision \d+/, { timeout: 60_000 })
}

/** Hộp của canvas ảnh trên màn hình (đã phóng thu và dịch chuyển). */
const canvasBox = async (page: Page) => (await page.locator('canvas.editor-canvas').boundingBox())!

/** Vẽ một nét bằng chuột thật theo các điểm tỉ lệ (0..1) của hộp canvas. */
async function strokeOn(page: Page, pts: Array<[number, number]>, steps = 6) {
  const b = await canvasBox(page)
  const at = ([u, v]: [number, number]) => ({ x: b.x + u * b.width, y: b.y + v * b.height })
  const first = at(pts[0])
  await page.mouse.move(first.x, first.y)
  await page.mouse.down()
  for (const p of pts.slice(1)) {
    const q = at(p)
    await page.mouse.move(q.x, q.y, { steps })
  }
  await page.mouse.up()
}

test('Cọ thật (ảnh có người): vùng tự vẽ, nét cọ chỉ đổi trong vùng vẽ, Undo từng nét, Erase trên Da, Feather, Expand, Invert, Space dịch ảnh, tải lại trang, xuất file', async ({ page }) => {
  test.setTimeout(2_400_000)
  await openEditor(page, 0)
  const toolbar = toolbarOf(page)
  const recipe0 = await savedRecipe(page)
  expect(recipe0.layers.map((l: any) => l.id)).toEqual(expect.arrayContaining(['auto-skin', 'auto-background']))

  // ---- vùng tự vẽ: New area chọn vùng, bật Paint, lớp cọ hiện; Recipe có lớp brush rỗng
  await settled(page)
  await page.getByRole('button', { name: 'New area' }).click()
  await expect(scopeRadio(page, 'Area 1')).toBeChecked()
  await expect(page.getByRole('button', { name: 'Paint' })).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-brush-layer]')).toBeVisible()
  await expect(page.locator('.editor-stage')).toHaveClass(/is-drawing/)
  await settled(page)
  const withArea = (await savedRecipe(page)).layers.find((l: any) => l.id === 'area-1')
  expect(withArea).toMatchObject({ id: 'area-1', enabled: true, opacity: 100, mask: { type: 'brush' }, adjust: {} })
  await expectNoSeriousA11y(page, 'Editor với vùng tự vẽ và Paint bật')
  await noHorizontalScroll(page, 'Editor với vùng tự vẽ và Paint bật')

  // ---- vẽ một nét bằng chuột thật ở giữa ảnh; một nét là một bước lưu; đo tốc độ vẽ
  const stroke1 = await measure(page, () => strokeOn(page, [[0.3, 0.4], [0.45, 0.45], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]], 12))
  console.log(`d6c3b stroke ${JSON.stringify(stroke1)}`)
  expect(stroke1.sizeSpreadPx, 'ảnh không được đổi kích thước khi vẽ (px)').toBeLessThan(1)
  await settled(page)
  const strokes = (await savedRecipe(page)).layers.find((l: any) => l.id === 'area-1').mask.strokes
  expect(strokes).toHaveLength(1)
  expect(strokes[0]).toMatchObject({ mode: 'add', radius: 300, hardness: 50 })
  expect(strokes[0].pts.length).toBeGreaterThanOrEqual(4)
  expect(strokes[0].pts.length % 2).toBe(0)
  expect(strokes[0].pts.every((v: number) => Number.isInteger(v) && v >= 0 && v <= 10000)).toBe(true)
  // nét đi qua đúng vùng đã vẽ: điểm đầu gần (0,3; 0,4) của ảnh
  expect(Math.abs(strokes[0].pts[0] - 3000)).toBeLessThan(150)
  expect(Math.abs(strokes[0].pts[1] - 4000)).toBeLessThan(150)

  // ---- lớp phủ vùng tự vẽ (hổ phách) có độ phủ; Exposure +1,5 chỉ đổi trong vùng vẽ
  await page.getByRole('button', { name: 'Paint' }).click() // tắt Paint để chỉnh thanh
  await expect(page.locator('[data-brush-layer]')).toHaveCount(0)
  const ov1 = await overlayStats(page)
  expect(ov1, 'lớp phủ vùng tự vẽ').not.toBeNull()
  expect(ov1!.sum, 'vùng vẽ có độ phủ').toBeGreaterThan(1000)
  expect(ov1!.width).toBe(1024)
  await snapshot(page, 'A')
  await dragSlider(page, 'Exposure', 1.5, 30)
  await settled(page)
  await snapshot(page, 'B')
  const local = await compareByMask(page, 'A', 'B')
  console.log(`d6c3b local ${JSON.stringify(local)}`)
  expect('error' in local ? local.error : '').toBe('')
  const l = local as { changed: number; outsideFractionOfChanged: number; insideMeanDelta: number }
  expect(l.changed, 'có điểm ảnh đổi').toBeGreaterThan(1000)
  expect(l.insideMeanDelta, 'trong vùng vẽ: sáng hơn khi tăng Exposure').toBeGreaterThan(1)
  expect(l.outsideFractionOfChanged, 'tỷ lệ điểm ảnh đổi nằm ngoài vùng vẽ (ngưỡng 10% như d6c3a, đề xuất của trợ lý)').toBeLessThan(0.1)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').adjust.exposure).toBe(1.5)

  // ---- khớp ảnh xem trước của máy chủ (Rust native dựng mặt nạ từ nét) với ảnh WASM: gộp khối 4×4
  await page.waitForTimeout(500)
  const parity = await page.evaluate(async () => {
    const cv = document.querySelector('canvas.editor-canvas') as HTMLCanvasElement
    const id = location.pathname.split('/')[2]
    const serverBlob = await (await fetch(`/v1/images/${id}/preview?size=${cv.width}`)).blob()
    const raw = (cv.getContext('2d') as CanvasRenderingContext2D).getImageData(0, 0, cv.width, cv.height).data
    const bmp = await createImageBitmap(serverBlob, { colorSpaceConversion: 'none' })
    const off = new OffscreenCanvas(bmp.width, bmp.height)
    const octx = off.getContext('2d') as OffscreenCanvasRenderingContext2D
    octx.drawImage(bmp, 0, 0)
    const server = octx.getImageData(0, 0, bmp.width, bmp.height).data
    if (bmp.width !== cv.width || bmp.height !== cv.height) return { error: `kích thước khác: ${bmp.width}x${bmp.height} so với ${cv.width}x${cv.height}` }
    const block = (d: Uint8ClampedArray, w: number, h: number) => {
      const bw = Math.floor(w / 4)
      const bh = Math.floor(h / 4)
      const out = new Uint8ClampedArray(bw * bh * 4)
      for (let y = 0; y < bh; y++) for (let x = 0; x < bw; x++) for (let c = 0; c < 3; c++) {
        let s = 0
        for (let j = 0; j < 4; j++) for (let i = 0; i < 4; i++) s += d[((y * 4 + j) * w + x * 4 + i) * 4 + c]
        out[(y * bw + x) * 4 + c] = Math.round(s / 16)
      }
      return out
    }
    const a = block(server, bmp.width, bmp.height)
    const b = block(raw, cv.width, cv.height)
    const hist = new Uint32Array(256)
    let sum = 0
    let n = 0
    let mx = 0
    for (let i = 0; i < a.length; i += 4) for (let c = 0; c < 3; c++) {
      const d = Math.abs(a[i + c] - b[i + c])
      hist[d]++
      sum += d
      n++
      if (d > mx) mx = d
    }
    let acc = 0
    let p95 = 0
    for (let d = 0; d < 256; d++) {
      acc += hist[d]
      if (acc >= 0.95 * n) {
        p95 = d
        break
      }
    }
    return { mean: +(sum / n).toFixed(3), p95, max: mx }
  })
  console.log(`d6c3b parity ${JSON.stringify(parity)}`)
  expect('error' in parity ? parity.error : '', 'kích thước ảnh server và canvas').toBe('')
  expect((parity as { mean: number }).mean, 'độ lệch trung bình 8-bit (gộp khối 4×4) với vùng tự vẽ').toBeLessThan(4)
  expect((parity as { max: number }).max, 'độ lệch tối đa 8-bit (gộp khối 4×4) với vùng tự vẽ').toBeLessThan(40)

  // ---- Feather làm mềm biên, Expand mở rộng, Invert đảo (đo trên lớp phủ)
  const base = (await overlayStats(page))!
  const t0 = await measure(page, () => dragSlider(page, 'Feather', 60, 20))
  console.log(`d6c3b drag feather ${JSON.stringify(t0)}`)
  expect(t0.sizeSpreadPx).toBeLessThan(1)
  await settled(page)
  const feathered = (await overlayStats(page))!
  expect(feathered.softFraction, 'Feather làm tăng tỷ lệ ô biên mềm').toBeGreaterThan(base.softFraction)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.feather).toBe(60)
  await dragSlider(page, 'Feather', 0, 10)
  await settled(page)
  const t1 = await measure(page, () => dragSlider(page, 'Expand', 40, 20))
  console.log(`d6c3b drag expand ${JSON.stringify(t1)}`)
  expect(t1.sizeSpreadPx).toBeLessThan(1)
  await settled(page)
  const expanded = (await overlayStats(page))!
  expect(expanded.sum, 'Expand dương làm vùng rộng ra').toBeGreaterThan(base.sum * 1.05)
  await dragSlider(page, 'Expand', -40, 20)
  await settled(page)
  const shrunk = (await overlayStats(page))!
  expect(shrunk.sum, 'Expand âm làm vùng hẹp lại').toBeLessThan(base.sum * 0.95)
  await dragSlider(page, 'Expand', 0, 10)
  await settled(page)
  expect((await overlayStats(page))!.sum).toBeCloseTo(base.sum, 0)
  await page.getByRole('button', { name: 'Invert' }).click()
  await settled(page)
  const inv = (await overlayStats(page))!
  // alpha lớp phủ làm tròn 8-bit (115 thay cho 114,75) nên tổng lệch khoảng 0,2%: dung sai tương đối 1%
  expect(Math.abs(inv.sum + base.sum - base.n) / base.n, 'Invert đảo mặt nạ: tổng hai bên bằng cả ảnh').toBeLessThan(0.01)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.invert).toBe(true)
  await page.getByRole('button', { name: 'Invert' }).click()
  await settled(page)

  // ---- Undo từng nét: thêm hai nét rồi Undo hai lần về đúng ảnh trước khi vẽ
  await dragSlider(page, 'Exposure', 0, 10)
  await settled(page)
  await page.getByRole('button', { name: 'Paint' }).click()
  await strokeOn(page, [[0.15, 0.2], [0.25, 0.3]])
  await strokeOn(page, [[0.7, 0.7], [0.8, 0.8]])
  await settled(page)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.strokes).toHaveLength(3)
  await page.getByRole('button', { name: 'Undo' }).click()
  await settled(page)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.strokes).toHaveLength(2)
  await page.getByRole('button', { name: 'Undo' }).click()
  await settled(page)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.strokes).toHaveLength(1)
  await page.getByRole('button', { name: 'Redo' }).click()
  await settled(page)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.strokes).toHaveLength(2)
  await page.getByRole('button', { name: 'Undo' }).click()
  await settled(page)

  // ---- Space dịch ảnh, không vẽ: phóng lên 100% rồi kéo; kéo không Space thì vẽ nét, ảnh đứng yên
  await page.getByRole('button', { name: '100%' }).click()
  await page.waitForTimeout(300)
  const before = await canvasBox(page)
  const sizeBefore = (await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.strokes.length
  await page.keyboard.down('Space')
  const stage = (await page.locator('.editor-stage').boundingBox())!
  await page.mouse.move(stage.x + stage.width / 2, stage.y + stage.height / 2)
  await page.mouse.down()
  await page.mouse.move(stage.x + stage.width / 2 - 120, stage.y + stage.height / 2 - 80, { steps: 8 })
  await page.mouse.up()
  await page.keyboard.up('Space')
  const afterSpace = await canvasBox(page)
  expect(Math.abs(afterSpace.x - before.x) + Math.abs(afterSpace.y - before.y), 'Space + kéo dịch ảnh').toBeGreaterThan(20)
  await page.waitForTimeout(1500)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.strokes.length, 'Space + kéo không vẽ nét').toBe(sizeBefore)
  // nút giữa cũng dịch ảnh
  await page.mouse.move(stage.x + stage.width / 2, stage.y + stage.height / 2)
  await page.mouse.down({ button: 'middle' })
  await page.mouse.move(stage.x + stage.width / 2 + 60, stage.y + stage.height / 2 + 40, { steps: 6 })
  await page.mouse.up({ button: 'middle' })
  const afterMiddle = await canvasBox(page)
  expect(Math.abs(afterMiddle.x - afterSpace.x) + Math.abs(afterMiddle.y - afterSpace.y), 'nút giữa dịch ảnh').toBeGreaterThan(20)
  // kéo chuột trái: vẽ, ảnh đứng yên
  const still = await canvasBox(page)
  await page.mouse.move(stage.x + stage.width / 2, stage.y + stage.height / 2)
  await page.mouse.down()
  await page.mouse.move(stage.x + stage.width / 2 + 40, stage.y + stage.height / 2 + 20, { steps: 6 })
  await page.mouse.up()
  const stillAfter = await canvasBox(page)
  expect(Math.abs(stillAfter.x - still.x) + Math.abs(stillAfter.y - still.y), 'kéo chuột trái khi Paint không dịch ảnh').toBeLessThan(1)
  await settled(page)
  expect((await savedRecipe(page)).layers.find((x: any) => x.id === 'area-1').mask.strokes.length, 'kéo chuột trái vẽ thêm một nét').toBe(sizeBefore + 1)
  await page.getByRole('button', { name: 'Fit' }).click()

  // ---- Erase trên Da: bớt vùng da (độ phủ lớp phủ giảm), lưu đúng chế độ erase
  await scopeRadio(page, /^Skin/).check()
  await expect(page.locator('.region-overlay[data-region="skin"]')).toBeVisible()
  await settled(page)
  const skinBefore = (await overlayStats(page))!
  await page.getByRole('button', { name: 'Paint' }).click()
  await page.getByRole('radio', { name: 'Erase' }).check()
  // một nét xóa lớn ngang giữa ảnh
  await rangeOf(page, 'Size').evaluate((el) => {
    const input = el as HTMLInputElement
    const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!
    set.call(input, '12')
    input.dispatchEvent(new Event('input', { bubbles: true }))
  })
  await strokeOn(page, [[0.1, 0.3], [0.5, 0.35], [0.9, 0.3], [0.9, 0.6], [0.5, 0.65], [0.1, 0.6]], 8)
  await settled(page)
  const skinAfter = (await overlayStats(page))!
  // hai bên khác lưới (mặt nạ AI thô 256×256 so với mặt nạ cuối 1024): so tỷ lệ phủ trung bình
  expect(skinAfter.sum / skinAfter.n, 'Erase bớt vùng da').toBeLessThan((skinBefore.sum / skinBefore.n) * 0.9)
  const skinStrokes = (await savedRecipe(page)).layers.find((x: any) => x.id === 'auto-skin').mask.strokes
  expect(skinStrokes.at(-1)).toMatchObject({ mode: 'erase', radius: 1200 })
  await page.getByRole('button', { name: 'Clear strokes' }).click()
  await settled(page)
  expect('strokes' in (await savedRecipe(page)).layers.find((x: any) => x.id === 'auto-skin').mask).toBe(false)
  expect((await overlayStats(page))!.sum).toBeCloseTo(skinBefore.sum, 0)

  // ---- tải lại trang: vùng, nét còn nguyên; ảnh dựng lại giống hệt (mặt nạ dựng lại từ nét)
  await page.getByRole('button', { name: 'Paint' }).click()
  await scopeRadio(page, 'Whole photo').check()
  await settled(page)
  const hashBeforeReload = await canvasHash(page)
  const recipeBeforeReload = await savedRecipe(page)
  await page.reload()
  await expect(toolbarOf(page)).toBeVisible({ timeout: 120_000 })
  await expect(page.locator('.editor-stage')).toHaveAttribute('data-drawn', 'full', { timeout: 120_000 })
  await expect(scopeRadio(page, 'Area 1')).toBeVisible()
  expect((await savedRecipe(page)).layers).toEqual(recipeBeforeReload.layers)
  expect(await canvasHash(page), 'tải lại trang: ảnh dựng lại giống hệt').toBe(hashBeforeReload)
  await scopeRadio(page, 'Area 1').check()
  await expect(page.locator('.region-overlay[data-region="area"]')).toBeVisible()
  expect((await overlayStats(page))!.sum).toBeGreaterThan(1000)

  // ---- xuất JPEG nguyên độ phân giải có vùng tự vẽ (edp-auto render dựng mặt nạ từ nét bằng Rust native)
  await toolbar.getByRole('link', { name: 'Export' }).click()
  await expect(page.getByText('Photos to export (1)')).toBeVisible()
  await page.getByRole('button', { name: 'Export' }).click()
  await expect(page.getByText('Your export is ready')).toBeVisible({ timeout: 400_000 })
  const href = await page.getByRole('link', { name: 'Download' }).getAttribute('href')
  const dl = await page.request.get(href as string)
  expect(dl.status()).toBe(200)
  expect(dl.headers()['content-type']).toBe('image/jpeg')
})

test('Cọ thật (ảnh không có người): vùng tự vẽ dùng được, không gọi mô hình, chỉnh Exposure đổi đúng vùng vẽ; ba nút vùng AI khóa sau khi thử', async ({ page }) => {
  test.setTimeout(1_200_000)
  const maskRequests: string[] = []
  page.on('request', (r) => {
    if (r.url().includes('/masks')) maskRequests.push(new URL(r.url()).pathname + new URL(r.url()).search)
  })
  await openEditor(page, 2)
  expect((await savedRecipe(page)).layers ?? [], 'ảnh không có người thì chủ đề không sinh lớp vùng').toEqual([])
  expect(maskRequests).toEqual([])

  // vùng tự vẽ: không cần mặt nạ AI, không gọi /masks
  await settled(page)
  await page.getByRole('button', { name: 'New area' }).click()
  await expect(scopeRadio(page, 'Area 1')).toBeChecked()
  await strokeOn(page, [[0.35, 0.35], [0.65, 0.4], [0.6, 0.65], [0.4, 0.6]], 10)
  await settled(page)
  expect(maskRequests, 'vùng tự vẽ không được gọi mặt nạ AI').toEqual([])
  const area = (await savedRecipe(page)).layers[0]
  expect(area).toMatchObject({ id: 'area-1', mask: { type: 'brush' } })
  expect(area.mask.strokes).toHaveLength(1)
  await page.getByRole('button', { name: 'Paint' }).click()
  await snapshot(page, 'A')
  await dragSlider(page, 'Exposure', 1.5, 25)
  await settled(page)
  await snapshot(page, 'B')
  const local = await compareByMask(page, 'A', 'B')
  console.log(`d6c3b local-noperson ${JSON.stringify(local)}`)
  expect('error' in local ? local.error : '').toBe('')
  expect((local as { insideMeanDelta: number }).insideMeanDelta).toBeGreaterThan(1)
  expect((local as { outsideFractionOfChanged: number }).outsideFractionOfChanged).toBeLessThan(0.1)
  expect(maskRequests).toEqual([])
  // chọn vùng AI vẫn tải mặt nạ, thấy không có người, khóa ba nút; vùng tự vẽ vẫn dùng được
  await scopeRadio(page, /^Skin/).check()
  await expect(page.getByText(/No person found in this photo, so Skin, Background and Person are off/)).toBeVisible({ timeout: 120_000 })
  expect(maskRequests).toEqual(['/v1/images/' + imageId(page) + '/masks?force=1'])
  for (const n of [/^Skin/, /^Background/, /^Person/]) await expect(scopeRadio(page, n)).toBeDisabled()
  await expect(scopeRadio(page, 'Area 1')).toBeEnabled()
  await scopeRadio(page, 'Area 1').check()
  await expect(page.locator('.region-overlay[data-region="area"]')).toBeVisible()
  await expectNoSeriousA11y(page, 'Editor ảnh không có người với vùng tự vẽ')
})
