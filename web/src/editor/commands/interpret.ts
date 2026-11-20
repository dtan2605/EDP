/**
 * Bộ diễn giải lệnh câu chữ (spec GĐ1d6c4 mục 2): câu tiếng Anh hoặc tiếng Việt → danh sách thay đổi đề xuất. Thuần, chạy trong trình duyệt, không mạng (DEC-016, NFR-011).
 * Không đoán: câu hoặc mệnh đề không khớp bộ từ khóa thì không cho ra thay đổi nào. Không đổi Recipe (việc áp do giao diện làm sau khi người dùng xác nhận, BR-008).
 */
import type { HslBand, SliderSpec } from '../recipeEdit'
import { clampControl } from '../recipeEdit'
import { COLORS, COLOR_AFTER, COLOR_BEFORE, CONJ, LARGE, LEVEL_FACTOR, PROPS, REGIONS, SMALL, STEP, type CmdProp, type CmdRegion } from './lexicon'

export type CmdScope = 'whole' | 'skin' | 'background' | 'subject'

/** Một thay đổi đề xuất. `key` là khóa điều khiển: `RegionKey` khi `scope` là vùng, `ControlId` khi `scope` là `whole`. */
export interface Proposal {
  id: string
  scope: CmdScope
  key: string
  prop: CmdProp | 'hsl'
  band?: HslBand
  from: number
  to: number
  /** Thanh chưa chỉnh được theo vùng (contrast, highlights, shadows cho một vùng): không áp được. */
  unsupported?: boolean
  /** Đã ở biên của thanh nên không đổi được nữa. */
  atLimit?: boolean
}

export interface Interpretation {
  proposals: Proposal[]
  /** Mệnh đề không hiểu (nguyên văn người dùng gõ). */
  unrecognized: string[]
}

/** Giá trị hiện tại và khoảng của một thanh, do giao diện cung cấp (để chỉ phần bộ diễn giải thuần). */
export interface Ctx {
  value: (scope: CmdScope, key: string) => number
  spec: (scope: CmdScope, key: string) => SliderSpec
}

/** Chuẩn hóa: chữ thường, bỏ dấu tiếng Việt (`đ` thành `d`), bỏ dấu câu, gộp khoảng trắng. */
export function normalize(text: string): string {
  return text
    .toLowerCase()
    .replace(/đ/g, 'd')
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/[^a-z0-9]+/g, ' ')
    .trim()
}

/** Tách mệnh đề ở dấu phẩy, chấm phẩy, chấm và các từ nối (và, and, rồi, then, nhưng, but, ...), giữ nguyên văn mỗi mệnh đề. */
export function splitClauses(text: string): string[] {
  const conj = [...CONJ, 'và', 'rồi', 'nhưng', 'đồng thời'].map((w) => w.replace(/ /g, '\\s+')).join('|')
  const re = new RegExp(`(?:[,;.]+|(?:^|\\s)(?:${conj})(?=\\s|$))`, 'giu')
  return text
    .split(re)
    .map((c) => c.trim())
    .filter((c) => normalize(c) !== '')
}

type Ev =
  | { type: 'region'; region: CmdRegion; weak: boolean }
  | { type: 'prop'; prop: CmdProp; sign: 1 | -1 }
  | { type: 'color'; bands: HslBand[] }
  | { type: 'level'; level: 'small' | 'large' }
  | { type: 'before'; sign: 1 | -1 }
  | { type: 'after'; sign: 1 | -1 }

interface Phrase {
  words: string[]
  ev: Ev
}

/** Mọi cụm từ của bộ từ khóa, dài trước (cụm dài thắng cụm ngắn: "tang do sang" trước "tang" và "do"). */
const PHRASES: Phrase[] = (() => {
  const out: Phrase[] = []
  const add = (p: string, ev: Ev) => out.push({ words: p.split(' '), ev })
  for (const r of REGIONS) for (const p of r.phrases) add(p, { type: 'region', region: r.region, weak: r.weak === true })
  for (const e of PROPS) for (const p of e.phrases) add(p, { type: 'prop', prop: e.prop, sign: e.sign })
  for (const c of COLORS) for (const p of c.phrases) add(p, { type: 'color', bands: c.bands })
  for (const p of SMALL) add(p, { type: 'level', level: 'small' })
  for (const p of LARGE) add(p, { type: 'level', level: 'large' })
  for (const [p, sign] of Object.entries(COLOR_BEFORE)) add(p, { type: 'before', sign })
  for (const [p, sign] of Object.entries(COLOR_AFTER)) add(p, { type: 'after', sign })
  return out.sort((a, b) => b.words.length - a.words.length)
})()

function tokenize(clause: string): Ev[] {
  const toks = normalize(clause).split(' ').filter(Boolean)
  const evs: Ev[] = []
  let i = 0
  while (i < toks.length) {
    const hit = PHRASES.find((p) => p.words.every((w, k) => toks[i + k] === w))
    if (hit) {
      evs.push(hit.ev)
      i += hit.words.length
    } else i++
  }
  return evs
}

interface Change {
  scope: CmdScope
  prop: CmdProp | 'hsl'
  band?: HslBand
  delta: number
}

const stepOf = (scope: CmdScope, prop: CmdProp): number => (prop === 'temp' && scope === 'whole' ? STEP.kelvin : STEP[prop])

/** Khóa điều khiển của một thay đổi: vùng dùng `RegionKey`, toàn ảnh dùng `ControlId` (Warmth toàn ảnh là Kelvin). */
function keyOf(scope: CmdScope, prop: CmdProp | 'hsl', band?: HslBand): string {
  if (prop === 'hsl') return `hsl-${band}-sat`
  if (prop === 'temp' && scope === 'whole') return 'kelvin'
  return prop
}

const REGION_ONLY_UNSUPPORTED: CmdProp[] = ['contrast', 'highlights', 'shadows']

/** Diễn giải một câu. `ctx` cho giá trị hiện tại và khoảng của thanh. */
export function interpret(text: string, ctx: Ctx): Interpretation {
  const unrecognized: string[] = []
  const changes: Change[] = []
  let inherited: CmdScope | null = null
  for (const clause of splitClauses(text)) {
    const evs = tokenize(clause)
    const strong = evs.find((e): e is Extract<Ev, { type: 'region' }> => e.type === 'region' && !e.weak)
    const weak = evs.find((e): e is Extract<Ev, { type: 'region' }> => e.type === 'region' && e.weak)
    const scope: CmdScope = strong ? strong.region : inherited ?? (weak ? weak.region : 'whole')
    if (strong) inherited = strong.region
    const small = evs.some((e) => e.type === 'level' && e.level === 'small')
    const large = evs.some((e) => e.type === 'level' && e.level === 'large')
    const factor = LEVEL_FACTOR[small ? 'small' : large ? 'large' : 'normal']
    const found: Change[] = []
    for (const e of evs) if (e.type === 'prop') found.push({ scope, prop: e.prop, delta: e.sign * stepOf(scope, e.prop) * factor })
    // màu: "đỏ quá" / "đỏ hơn" (từ sau màu), "bớt đỏ" / "less red" / "too red" / "more red" (từ trước màu)
    evs.forEach((e, k) => {
      if (e.type !== 'color') return
      const after = evs[k + 1]
      const before = evs[k - 1]
      const sign = after?.type === 'after' ? after.sign : before?.type === 'before' ? before.sign : 0
      if (sign === 0) return
      for (const band of e.bands) found.push({ scope, prop: 'hsl', band, delta: sign * STEP.hslSat * factor })
    })
    if (found.length === 0) unrecognized.push(clause)
    changes.push(...found)
  }
  // gộp thay đổi trùng thanh (cộng dồn), rồi kẹp vào khoảng
  const merged = new Map<string, Change>()
  for (const c of changes) {
    const id = `${c.scope}:${keyOf(c.scope, c.prop, c.band)}`
    const cur = merged.get(id)
    if (cur) cur.delta += c.delta
    else merged.set(id, { ...c })
  }
  const proposals: Proposal[] = []
  for (const [id, c] of merged) {
    const key = keyOf(c.scope, c.prop, c.band)
    if (c.scope !== 'whole' && c.prop !== 'hsl' && REGION_ONLY_UNSUPPORTED.includes(c.prop)) {
      proposals.push({ id, scope: c.scope, key, prop: c.prop, from: 0, to: 0, unsupported: true })
      continue
    }
    const from = ctx.value(c.scope, key)
    const spec = ctx.spec(c.scope, key)
    const to = clampControl(spec, from + c.delta)
    proposals.push({ id, scope: c.scope, key, prop: c.prop, band: c.band, from, to, atLimit: to === from })
  }
  return { proposals, unrecognized }
}
