// Do ti le tuong phan WCAG cua cac cap mau chu/nen trong web/src/styles/tokens.css (GD1d6a, tieu chi 9). Chay: node tools/web/check_contrast.cjs
// Chu thuong can >= 4,5:1; thanh phan giao dien va chu lon >= 3:1. Thoat 1 neu co cap khong dat.
const fs = require('fs')
const path = require('path')
const css = fs.readFileSync(path.join(__dirname, '..', '..', 'web', 'src', 'styles', 'tokens.css'), 'utf8')
const v = {}
for (const m of css.matchAll(/--([a-z0-9-]+):\s*(#[0-9a-fA-F]{6})\s*;/g)) v[m[1]] = m[2]
const lin = (c) => ((c /= 255) <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
const lum = (hex) => {
  const n = parseInt(hex.slice(1), 16)
  return 0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255)
}
const ratio = (a, b) => {
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x)
  return (hi + 0.05) / (lo + 0.05)
}
// [chu, nen, nguong, ghi chu]
const pairs = [
  ['text', 'bg', 4.5], ['text', 'surface', 4.5], ['text', 'surface-2', 4.5],
  ['text-muted', 'bg', 4.5], ['text-muted', 'surface', 4.5], ['text-muted', 'surface-2', 4.5],
  ['accent', 'bg', 4.5], ['accent', 'surface', 4.5],
  ['on-accent', 'accent', 4.5], ['on-danger', 'danger', 4.5],
  ['danger', 'bg', 4.5], ['danger', 'surface', 4.5], ['success', 'surface', 4.5], ['warning', 'surface', 4.5],
  ['border-strong', 'bg', 3], ['border-strong', 'surface', 3],
]
let bad = 0
for (const [fg, bgName, min] of pairs) {
  if (!v[fg] || !v[bgName]) { console.log(`THIEU bien: ${fg} hoac ${bgName}`); bad++; continue }
  const r = ratio(v[fg], v[bgName])
  const ok = r >= min
  if (!ok) bad++
  console.log(`${ok ? 'DAT ' : 'HONG'} ${fg} tren ${bgName}: ${r.toFixed(2)}:1 (can >= ${min})`)
}
console.log(bad ? `${bad} cap khong dat` : 'tat ca cap dat')
process.exit(bad ? 1 : 0)
