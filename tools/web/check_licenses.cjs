// Kiem giay phep goi npm da cai cua web/ (GD1d6a). Chay: node tools/web/check_licenses.cjs  (tu goc du an, sau `npm ci` trong web/).
// In so goi runtime (--omit=dev) va dev theo giay phep; thoat 1 neu goi RUNTIME co giay phep ngoai nhom thoang. Goi dev khac nhom thoang chi duoc liet ke.
const { execSync } = require('child_process')
const fs = require('fs')
const path = require('path')
const web = path.join(__dirname, '..', '..', 'web')
const OK = /^(MIT|ISC|Apache-2\.0|BSD-2-Clause|BSD-3-Clause|OFL-1\.1|0BSD|BlueOak-1\.0\.0|CC0-1\.0|Python-2\.0)$/
function collect(omit) {
  const tree = JSON.parse(execSync(`npm ls --all --json ${omit}`, { cwd: web, maxBuffer: 1e9, stdio: ['ignore', 'pipe', 'ignore'] }).toString())
  const found = new Map()
  ;(function walk(deps) {
    for (const [name, v] of Object.entries(deps || {})) {
      const file = path.join(web, 'node_modules', name, 'package.json')
      if (fs.existsSync(file)) {
        const j = JSON.parse(fs.readFileSync(file, 'utf8'))
        found.set(`${name}@${j.version}`, typeof j.license === 'string' ? j.license : JSON.stringify(j.license ?? j.licenses ?? '?'))
      }
      walk(v.dependencies)
    }
  })(tree.dependencies)
  return found
}
const count = (m) => Object.entries([...m.values()].reduce((c, l) => ((c[l] = (c[l] || 0) + 1), c), {}))
const prod = collect('--omit=dev')
const all = collect('')
console.log(`runtime: ${prod.size} goi`, JSON.stringify(Object.fromEntries(count(prod))))
console.log(`tat ca (gom dev): ${all.size} goi`, JSON.stringify(Object.fromEntries(count(all))))
const badProd = [...prod].filter(([, l]) => !OK.test(l))
const devOnly = [...all].filter(([k, l]) => !OK.test(l) && !prod.has(k))
console.log('runtime ngoai nhom thoang:', badProd.length ? badProd.map((x) => x.join(' ')).join('; ') : 'khong co')
console.log('dev ngoai nhom thoang (chi liet ke):', devOnly.length ? devOnly.map((x) => x.join(' ')).join('; ') : 'khong co')
process.exit(badProd.length ? 1 : 0)
