import AxeBuilder from '@axe-core/playwright'
import { expect, request, test as base, type Page } from '@playwright/test'
import { mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

export const TEMP_PW = 'mat-khau-tam-12345'
export const NEW_PW = 'mat-khau-moi-67890'

const baseURL = () => process.env.BASE_URL ?? 'http://127.0.0.1:18090'

/** Tạo người dùng mới qua API quản trị (mật khẩu tạm: phải đổi ở lần đăng nhập đầu). */
export async function newUser(): Promise<{ email: string; password: string }> {
  const ctx = await request.newContext({ baseURL: baseURL() })
  const login = await ctx.post('/v1/auth/login', { data: { email: process.env.ADMIN_EMAIL, password: process.env.ADMIN_PASSWORD }, headers: { 'X-EDP-Request': '1' } })
  expect(login.status(), 'quản trị đăng nhập được').toBe(200)
  const email = `web${Math.random().toString(16).slice(2, 10)}@example.com`
  const created = await ctx.post('/v1/admin/users', { data: { email, temp_password: TEMP_PW }, headers: { 'X-EDP-Request': '1' } })
  expect(created.status()).toBe(201)
  await ctx.dispose()
  return { email, password: TEMP_PW }
}

export async function signIn(page: Page, email: string, password: string) {
  await page.getByLabel('Email').fill(email)
  await page.getByLabel('Password').fill(password)
  await page.getByRole('button', { name: 'Sign in' }).click()
}

/** Người dùng mới đã đổi xong mật khẩu tạm và đang ở Thư viện. */
export async function readyUser(page: Page): Promise<{ email: string; password: string }> {
  const u = await newUser()
  await page.goto('/')
  await signIn(page, u.email, u.password)
  await expect(page).toHaveURL(/\/change-password$/)
  await page.getByLabel('Current password').fill(u.password)
  await page.getByLabel('New password', { exact: true }).fill(NEW_PW)
  await page.getByLabel('Repeat the new password').fill(NEW_PW)
  await page.getByRole('button', { name: 'Save password' }).click()
  await expect(page.getByRole('heading', { name: 'Library' })).toBeVisible()
  return { email: u.email, password: NEW_PW }
}

/** Quét khả năng tiếp cận (WCAG 2.x A và AA, gồm tương phản): không được có vi phạm mức serious hoặc critical (spec tiêu chí 9). */
export async function expectNoSeriousA11y(page: Page, where: string) {
  const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa']).analyze()
  const bad = r.violations.filter((v) => v.impact === 'serious' || v.impact === 'critical')
  expect(bad.map((v) => `${v.id}: ${v.help} (${v.nodes.length} nút, ví dụ ${v.nodes[0]?.target.join(' ')})`), `axe ở ${where}`).toEqual([])
}

/** Tệp thử: không phải RAW (văn bản) và RAW cụt (đầu tệp TIFF hợp lệ nhưng không giải mã được). */
export function fixtures(): { notRaw: string; truncated: string } {
  const dir = mkdtempSync(join(tmpdir(), 'edp-web-e2e-'))
  const notRaw = join(dir, 'ghi-chu.txt')
  writeFileSync(notRaw, 'day khong phai tep RAW '.repeat(50))
  const truncated = join(dir, 'cut.nef')
  writeFileSync(truncated, Buffer.concat([Buffer.from([0x49, 0x49, 0x2a, 0x00, 0x08, 0x00, 0x00, 0x00]), Buffer.alloc(2048, 7)]))
  return { notRaw, truncated }
}

export function rawFiles(): string[] {
  const v = process.env.EDP_E2E_FILES
  if (!v) throw new Error('đặt EDP_E2E_FILES (mảng JSON các đường dẫn RAW)')
  return JSON.parse(v) as string[]
}

/**
 * `test` mở rộng: mỗi trang tự kiểm (1) không yêu cầu nào tới nguồn gốc khác (NFR-011), (2) không vi phạm CSP, (3) không lỗi JavaScript chưa bắt.
 */
export const test = base.extend<{ guard: void }>({
  guard: [
    async ({ page }, use) => {
      const problems: string[] = []
      const origin = new URL(baseURL()).origin
      page.on('request', (r) => {
        const u = r.url()
        if (!u.startsWith(origin) && !u.startsWith('data:') && !u.startsWith('blob:')) problems.push(`yêu cầu ra ngoài: ${u}`)
      })
      page.on('console', (m) => {
        if (/content security policy|refused to/i.test(m.text())) problems.push(`CSP: ${m.text()}`)
      })
      page.on('pageerror', (e) => problems.push(`lỗi JavaScript: ${e.message}`))
      await use()
      expect(problems, 'mạng ra ngoài, CSP và lỗi JavaScript').toEqual([])
    },
    { auto: true },
  ],
})

export { expect }
